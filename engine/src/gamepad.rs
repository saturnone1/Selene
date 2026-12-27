// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Gamepad messages and routing. Pads reach only the selected connected pane, and only that host can
//! answer with rumble, motion requests or lights. `pads` reads the hardware.
use crate::{input::Input, playback::Surface};
use std::{
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};

/// `activeGamepadMask` has 16 bits.
pub const SLOTS: usize = 16;
pub const XBOX: u8 = 1;
pub const PLAYSTATION: u8 = 2;
pub const NINTENDO: u8 = 3;
pub const STEAM: u8 = 4;
/// Capabilities in the controller arrival message.
pub const ANALOG_TRIGGERS: u16 = 0x01;
pub const RUMBLE: u16 = 0x02;
pub const TRIGGER_RUMBLE: u16 = 0x04;
pub const TOUCHPAD: u16 = 0x08;
pub const ACCEL: u16 = 0x10;
pub const GYRO: u16 = 0x20;
pub const BATTERY: u16 = 0x40;
pub const RGB_LED: u16 = 0x80;
pub const DUAL_TOUCHPAD: u16 = 0x100;
/// Host feature flag for controller touch and motion messages.
const HOST_CONTROLLER_TOUCH: u32 = 0x02;
const START: u32 = 0x10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub buttons: u32,
    pub triggers: [u8; 2],
    pub sticks: [i16; 4],
}
impl State {
    pub fn wire(self, slot: u8, mask: u16) -> Vec<u8> {
        let mut packet = Vec::with_capacity(26);
        for word in [0x1a, u16::from(slot), mask, 0x14, self.buttons as u16] {
            packet.extend(word.to_le_bytes());
        }
        packet.extend(self.triggers);
        for axis in self.sticks {
            packet.extend(axis.to_le_bytes());
        }
        // The second word holds the paddles, touchpad click and share button.
        for word in [0x9cu16, (self.buttons >> 16) as u16, 0x55] {
            packet.extend(word.to_le_bytes());
        }
        packet
    }
    fn mapped(mut self, swap: bool) -> Self {
        if swap {
            let f = self.buttons & 0xf000;
            self.buttons = (self.buttons & !0xf000) | ((f & 0x5000) << 1) | ((f & 0xa000) >> 1);
        }
        self
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Info {
    pub kind: u8,
    pub capabilities: u16,
    pub buttons: u32,
}
/// One poll of one opened pad.
#[derive(Clone, Debug, Default)]
pub struct Reading {
    pub id: u32,
    pub info: Info,
    pub state: State,
    /// Protocol battery state and percentage.
    pub battery: Option<(u8, u8)>,
    /// Two touchpads with two fingers each: x, y, pressure.
    pub touches: [[Option<[f32; 3]>; 2]; 2],
    /// Acceleration in m/s² and rotation in degrees per second.
    pub motion: [Option<[f32; 3]>; 2],
}
/// Extra controller messages of Sunshine and its relatives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extra {
    Arrival(Info),
    Touch { event: u8, pad: u8, finger: u8, at: [f32; 3] },
    Motion { kind: u8, value: [f32; 3] },
    Battery { state: u8, percent: u8 },
}
pub const TOUCH_DOWN: u8 = 1;
pub const TOUCH_UP: u8 = 2;
pub const TOUCH_MOVE: u8 = 3;
const TOUCH_CANCEL_ALL: u8 = 7;
impl Extra {
    /// Message number, channel, body, and whether a lost packet must be repeated.
    pub fn wire(self, slot: u8) -> (u32, u8, Vec<u8>, bool) {
        let floats = |body: &mut Vec<u8>, v: [f32; 3]| v.iter().for_each(|v| body.extend(v.to_le_bytes()));
        let mut body = vec![slot];
        match self {
            Self::Arrival(info) => {
                body.push(info.kind);
                body.extend(info.capabilities.to_le_bytes());
                body.extend(info.buttons.to_le_bytes());
                (0x55000004, 16 + slot, body, true)
            }
            Self::Touch { event, pad, finger, at } => {
                body.extend([event, 0, pad, finger, 0, 0, 0]);
                floats(&mut body, at);
                (0x55000005, 16 + slot, body, event != TOUCH_MOVE)
            }
            Self::Motion { kind, value } => {
                body.extend([kind, 0, 0]);
                floats(&mut body, value);
                (0x55000006, 32 + slot, body, false)
            }
            Self::Battery { state, percent } => {
                body.extend([state, percent, 0]);
                (0x55000007, 16 + slot, body, true)
            }
        }
    }
}
/// What a host asks of one pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feedback {
    Rumble(u16, u16),
    Triggers(u16, u16),
    /// Sensor (1 acceleration, 2 rotation) and reports per second.
    Motion(u8, u16),
    Led([u8; 3]),
    /// DualSense trigger effect: flags, then type and parameters of the left and right trigger.
    Adaptive(u8, [u8; 11], [u8; 11]),
}
impl Feedback {
    /// Read a host control message. The first value is the controller number.
    pub fn parse(ty: u16, body: &[u8]) -> Option<(u16, Self)> {
        let word = |i: usize| Some(u16::from_le_bytes([*body.get(i)?, *body.get(i + 1)?]));
        Some(match ty {
            0x010b => (word(4)?, Self::Rumble(word(6)?, word(8)?)),
            0x5500 => (word(0)?, Self::Triggers(word(2)?, word(4)?)),
            0x5501 => (word(0)?, Self::Motion(*body.get(4)?, word(2)?)),
            0x5502 => (word(0)?, Self::Led(body.get(2..5)?.try_into().ok()?)),
            0x5503 => {
                let effect = |ty: usize, at: usize| -> Option<[u8; 11]> {
                    let mut e = [0; 11];
                    e[0] = *body.get(ty)?;
                    e[1..].copy_from_slice(body.get(at..at + 10)?);
                    Some(e)
                };
                (word(0)?, Self::Adaptive(*body.get(2)?, effect(3, 5)?, effect(4, 15)?))
            }
            _ => return None,
        })
    }
    /// A newer request for the same thing replaces an unread one.
    fn replaces(&self, old: &Self) -> bool {
        match (self, old) {
            (Self::Motion(a, _), Self::Motion(b, _)) => a == b,
            (Self::Adaptive(a, ..), Self::Adaptive(b, ..)) => a & b == *b,
            _ => std::mem::discriminant(self) == std::mem::discriminant(old),
        }
    }
}
/// Keep a host's requests until the pad thread reads them.
pub fn store(queue: &mut Vec<(u16, Feedback)>, slot: u16, feedback: Feedback) {
    if usize::from(slot) >= SLOTS {
        return;
    }
    queue.retain(|(s, old)| *s != slot || !feedback.replaces(old));
    queue.push((slot, feedback));
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Keep exactly one controller connected, with or without a pad.
    pub force: bool,
    pub swap: bool,
    pub mouse: bool,
}
#[derive(Clone, Copy, Default)]
struct Sent {
    /// Zero stands for the controller that stays connected without a pad.
    id: u32,
    state: State,
    battery: Option<(u8, u8)>,
    touches: [[Option<[f32; 3]>; 2]; 2],
    motion: [Option<[f32; 3]>; 2],
    reported: [Option<Instant>; 2],
    period: [Option<Duration>; 2],
}
#[derive(Default)]
pub struct Router {
    target: Option<Arc<Surface>>,
    options: Options,
    /// Which pad owns a number. It survives a change of the pane, so pads keep their numbers.
    seats: [u32; SLOTS],
    sent: [Option<Sent>; SLOTS],
    mask: u16,
    start: Option<(usize, Instant)>,
    toggled: bool,
    mouse: Option<usize>,
    buttons: u32,
    pos: (i32, i32),
    moved: Option<Instant>,
    /// Pads that must be calmed: the pane they answered to is gone.
    quiet: Vec<u32>,
    /// Sensor requests to repeat for a pad that took over a kept controller.
    again: Vec<(u32, Feedback)>,
}
impl Router {
    pub fn target(&self) -> Option<&Arc<Surface>> {
        self.target.as_ref()
    }
    pub fn seat(&self, id: u32) -> Option<usize> {
        self.seats.iter().position(|s| *s == id && id != 0)
    }
    /// Choose the pane. The previous one gets all buttons up and its controllers removed before this returns.
    pub fn aim(&mut self, target: Option<&Arc<Surface>>, options: Options) {
        let same = match (&self.target, target) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if same && (options.force == self.options.force || target.is_none()) {
            self.options = options;
            return;
        }
        self.release();
        self.options = options;
        self.target = target.cloned();
        if let Some(surface) = &self.target {
            surface.feedback.lock().unwrap().clear();
        }
    }
    fn release(&mut self) {
        let old = std::mem::take(self);
        self.seats = old.seats;
        self.quiet = old.quiet;
        self.quiet.extend(old.sent.iter().flatten().map(|s| s.id).filter(|id| *id != 0));
        self.pos = (640, 360);
        if let Some(surface) = old.target {
            let mut queue = surface.input.lock().unwrap();
            for (slot, sent) in old.sent.iter().enumerate() {
                if let Some(sent) = sent {
                    if sent.touches.iter().flatten().any(Option::is_some) {
                        queue.push_back(cancel(slot));
                    }
                    queue.push_back(Input::Gamepad(slot as u8, 0, State::default()));
                }
            }
            for (bit, button) in [(0x1000, 1), (0x2000, 3)] {
                if old.buttons & bit != 0 {
                    queue.push_back(Input::Button(button, false));
                }
            }
        }
    }
    /// Requests of the current host for the pads, plus the pads that must fall silent.
    pub fn requests(&mut self) -> (Vec<u32>, Vec<(u32, Feedback)>) {
        let quiet = std::mem::take(&mut self.quiet);
        let Some(surface) = &self.target else {
            return (quiet, vec![]);
        };
        let mut asked = std::mem::take(&mut self.again);
        surface.feedback.lock().unwrap().retain(|(slot, feedback)| {
            // Hosts can answer before the first report of a new pad is out. Keep such requests.
            let Some(sent) = &mut self.sent[usize::from(*slot)] else {
                return true;
            };
            if let Feedback::Motion(kind @ (1 | 2), rate) = *feedback {
                let period = (rate > 0).then(|| Duration::from_secs(1) / u32::from(rate));
                sent.period[usize::from(kind) - 1] = period;
            }
            if sent.id != 0 {
                asked.push((sent.id, *feedback));
            }
            false
        });
        (quiet, asked)
    }
    /// Send what changed since the last poll.
    pub fn route(&mut self, pads: &[Reading], now: Instant) {
        let Some(surface) = self.target.clone() else {
            return;
        };
        let mut queue = surface.input.lock().unwrap();
        if queue.len() > 480 {
            return;
        }
        // A pad that left frees its number. The others keep theirs.
        for seat in &mut self.seats {
            if !pads.iter().any(|p| p.id == *seat) {
                *seat = 0;
            }
        }
        for pad in pads {
            if self.seat(pad.id).is_none()
                && let Some(free) = self.seats.iter_mut().find(|s| **s == 0)
            {
                *free = pad.id;
            }
        }
        let mut now_in: [Option<&Reading>; SLOTS] =
            self.seats.map(|id| pads.iter().find(|p| p.id == id && id != 0));
        let placeholder = Reading::default();
        if self.options.force {
            let first = now_in.iter().flatten().next().copied();
            now_in = [None; SLOTS];
            now_in[0] = Some(first.unwrap_or(&placeholder));
        }
        let stays = |sent: &Option<Sent>, pad: &Option<&Reading>, force: bool| {
            matches!((sent, pad), (Some(s), Some(p)) if s.id == p.id || force)
        };
        let force = self.options.force;
        let old_mask = self.mask;
        for slot in 0..SLOTS {
            if self.sent[slot].is_some() && !stays(&self.sent[slot], &now_in[slot], force) {
                let sent = self.sent[slot].take().unwrap();
                self.mask &= !(1 << slot);
                if self.mouse == Some(slot) {
                    self.mouse = None;
                }
                if sent.touches.iter().flatten().any(Option::is_some) {
                    queue.push_back(cancel(slot));
                }
                queue.push_back(Input::Gamepad(slot as u8, self.mask, State::default()));
            }
        }
        for slot in 0..SLOTS {
            if let (None, Some(pad)) = (&self.sent[slot], now_in[slot]) {
                self.mask |= 1 << slot;
                if pad.id != 0 {
                    queue.push_back(Input::Extra(slot as u8, Extra::Arrival(pad.info)));
                }
            }
        }
        let states = now_in.map(|p| p.map(|p| p.state.mapped(self.options.swap)));
        self.mouse_mode(&states, now, &mut queue);
        let features = surface.host_features.load(Ordering::Acquire);
        for slot in 0..SLOTS {
            let (Some(pad), Some(mut state)) = (now_in[slot], states[slot]) else {
                continue;
            };
            if self.mouse == Some(slot) {
                state = State::default();
            }
            let new = self.sent[slot].is_none();
            let sent = self.sent[slot].get_or_insert_default();
            if sent.id != pad.id {
                self.quiet.extend((sent.id != 0).then_some(sent.id));
                for (kind, period) in (1..).zip(sent.period) {
                    if let Some(period) = period {
                        let rate = (1.0 / period.as_secs_f32()).round() as u16;
                        self.again.push((pad.id, Feedback::Motion(kind, rate)));
                    }
                }
                sent.id = pad.id;
            }
            if new || state != sent.state || self.mask != old_mask {
                queue.push_back(Input::Gamepad(slot as u8, self.mask, state));
                sent.state = state;
            }
            if pad.battery != sent.battery
                && let Some((state, percent)) = pad.battery
            {
                queue.push_back(Input::Extra(slot as u8, Extra::Battery { state, percent }));
                sent.battery = pad.battery;
            }
            if features & HOST_CONTROLLER_TOUCH == 0 {
                continue;
            }
            for (at, (touch, old)) in pad.touches.iter().flatten().zip(sent.touches.iter_mut().flatten()).enumerate() {
                let event = match (&old, touch) {
                    (None, Some(_)) => TOUCH_DOWN,
                    (Some(_), None) => TOUCH_UP,
                    (Some(a), Some(b)) if a != b => TOUCH_MOVE,
                    _ => continue,
                };
                let at_point = touch.or(*old).unwrap_or_default();
                let (pad, finger) = ((at / 2) as u8, (at % 2) as u8);
                queue.push_back(Input::Extra(slot as u8, Extra::Touch { event, pad, finger, at: at_point }));
                *old = *touch;
            }
            for (i, value) in pad.motion.iter().enumerate() {
                let (Some(value), Some(period)) = (*value, sent.period[i]) else {
                    continue;
                };
                // Half a poll early is closer to the asked rate than a whole poll late.
                let due = sent.reported[i].is_none_or(|t| now + Duration::from_millis(2) >= t + period);
                if due && sent.motion[i] != Some(value) && queue.len() < 64 {
                    queue.push_back(Input::Extra(slot as u8, Extra::Motion { kind: i as u8 + 1, value }));
                    sent.motion[i] = Some(value);
                    sent.reported[i] = Some(now);
                }
            }
        }
    }
    /// Holding Start on a pad turns it into a mouse and back.
    fn mouse_mode(&mut self, states: &[Option<State>; SLOTS], now: Instant, queue: &mut std::collections::VecDeque<Input>) {
        let held = |slot: usize| states[slot].is_some_and(|s| s.buttons & START != 0);
        if !self.options.mouse {
            self.mouse = None;
        }
        match self.start {
            Some((slot, since)) if held(slot) && self.options.mouse => {
                if !self.toggled && now.duration_since(since) >= Duration::from_millis(750) {
                    self.mouse = if self.mouse == Some(slot) { None } else { Some(slot) };
                    self.toggled = true;
                }
            }
            _ => {
                self.toggled = false;
                self.start = (0..SLOTS).find(|slot| self.options.mouse && held(*slot)).map(|slot| (slot, now));
            }
        }
        let state = self.mouse.and_then(|slot| states[slot]).unwrap_or_default();
        let buttons = state.buttons & 0x3000;
        for (bit, button) in [(0x1000, 1), (0x2000, 3)] {
            if (self.buttons ^ buttons) & bit != 0 {
                queue.push_back(Input::Button(button, buttons & bit != 0));
            }
        }
        self.buttons = buttons;
        if self.mouse.is_none() || self.moved.is_some_and(|t| now.duration_since(t) < Duration::from_millis(8)) {
            return;
        }
        self.moved = Some(now);
        let axis = |v: i16| if v.unsigned_abs() < 8000 { 0 } else { i32::from(v) / 2048 };
        let delta = (axis(state.sticks[0]), -axis(state.sticks[1]));
        if delta != (0, 0) {
            self.pos = ((self.pos.0 + delta.0).clamp(0, 1279), (self.pos.1 + delta.1).clamp(0, 719));
            queue.push_back(Input::Position(self.pos.0 as i16, self.pos.1 as i16));
        }
    }
}
fn cancel(slot: usize) -> Input {
    Input::Extra(slot as u8, Extra::Touch { event: TOUCH_CANCEL_ALL, pad: 0, finger: 0, at: [0.0; 3] })
}
#[cfg(test)]
#[path = "gamepad_tests.rs"]
mod tests;
