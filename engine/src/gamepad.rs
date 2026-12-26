// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! XInput polling is limited to the selected connected pane and its operator-selected focus policy.
use crate::{input::Input, playback::Surface};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub buttons: u16,
    pub triggers: [u8; 2],
    pub sticks: [i16; 4],
}
impl State {
    pub fn wire(self, slot: u8, mask: u16) -> Vec<u8> {
        let mut packet = Vec::with_capacity(26);
        for word in [0x1a, u16::from(slot), mask, 0x14, self.buttons] {
            packet.extend(word.to_le_bytes());
        }
        packet.extend(self.triggers);
        for axis in self.sticks {
            packet.extend(axis.to_le_bytes());
        }
        for word in [0x9cu16, 0, 0x55] {
            packet.extend(word.to_le_bytes());
        }
        packet
    }
    fn mapped(mut self, swap: bool) -> Self {
        if swap {
            let f = self.buttons & 0xf000;
            self.buttons = (self.buttons & 0x0fff) | ((f & 0x5000) << 1) | ((f & 0xa000) >> 1);
        }
        self
    }
}
fn read(slot: u8) -> Option<State> {
    let mut state: XINPUT_STATE = Default::default();
    if unsafe { XInputGetState(u32::from(slot), &mut state) } != 0 {
        return None;
    }
    let p = state.Gamepad;
    Some(State {
        buttons: p.wButtons,
        triggers: [p.bLeftTrigger, p.bRightTrigger],
        sticks: [p.sThumbLX, p.sThumbLY, p.sThumbRX, p.sThumbRY],
    })
}
pub fn connected_mask() -> u16 {
    (0..4u8).fold(0, |mask, slot| {
        mask | (u16::from(read(slot).is_some()) << slot)
    })
}
#[derive(Default)]
pub struct Router {
    target: Option<Arc<Surface>>,
    previous: [Option<State>; 4],
    mask: u16,
    start: Option<Instant>,
    toggled: bool,
    mouse: bool,
    buttons: u16,
    pos: (i32, i32),
}
impl Router {
    fn release(&mut self) {
        if let Some(surface) = self.target.take() {
            let mut queue = surface.input.lock().unwrap();
            for slot in 0..4 {
                if self.mask & (1 << slot) != 0 {
                    queue.push_back(Input::Gamepad(slot, 0, State::default()));
                }
            }
            for (bit, button) in [(0x1000, 1), (0x2000, 3)] {
                if self.buttons & bit != 0 {
                    queue.push_back(Input::Button(button, false));
                }
            }
        }
        *self = Self::default();
    }
    pub fn poll(
        &mut self,
        target: Option<&Arc<Surface>>,
        force: bool,
        swap: bool,
        mouse_allowed: bool,
    ) {
        if self.target.is_none() && target.is_none() {
            return;
        }
        if !self
            .target
            .as_ref()
            .zip(target)
            .is_some_and(|(a, b)| Arc::ptr_eq(a, b))
        {
            self.release();
            self.target = target.cloned();
            self.pos = (640, 360);
        }
        let Some(surface) = &self.target else {
            return;
        };
        let mut states = std::array::from_fn::<_, 4, _>(|i| read(i as u8).map(|v| v.mapped(swap)));
        if force {
            states[1..].fill(None);
        }
        if force && states[0].is_none() {
            states[0] = Some(State::default());
        }
        let mask = states
            .iter()
            .enumerate()
            .fold(0, |m, (i, s)| m | (u16::from(s.is_some()) << i));
        let mut queue = surface.input.lock().unwrap();
        if queue.len() > 480 {
            return;
        }
        let first = states[0].unwrap_or_default();
        if mouse_allowed && first.buttons & 0x10 != 0 {
            let start = self.start.get_or_insert_with(Instant::now);
            if !self.toggled && start.elapsed() >= Duration::from_millis(750) {
                self.mouse = !self.mouse;
                self.toggled = true;
            }
        } else {
            self.start = None;
            self.toggled = false;
            if !mouse_allowed || states[0].is_none() {
                self.mouse = false;
            }
        }
        let buttons = if self.mouse {
            first.buttons & 0x3000
        } else {
            0
        };
        for (bit, button) in [(0x1000, 1), (0x2000, 3)] {
            if (self.buttons ^ buttons) & bit != 0 {
                queue.push_back(Input::Button(button, buttons & bit != 0));
            }
        }
        self.buttons = buttons;
        if self.mouse {
            let axis = |v: i16| {
                if v.unsigned_abs() < 8000 {
                    0
                } else {
                    i32::from(v) / 2048
                }
            };
            let delta = (axis(first.sticks[0]), -axis(first.sticks[1]));
            if delta != (0, 0) {
                self.pos = (
                    (self.pos.0 + delta.0).clamp(0, 1279),
                    (self.pos.1 + delta.1).clamp(0, 719),
                );
                queue.push_back(Input::Position(self.pos.0 as i16, self.pos.1 as i16));
            }
            states[0] = Some(State::default());
        }
        for (i, state) in states.iter().enumerate() {
            if *state != self.previous[i] || (mask != self.mask && state.is_some()) {
                queue.push_back(Input::Gamepad(i as u8, mask, state.unwrap_or_default()));
            }
        }
        self.previous = states;
        self.mask = mask;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xinput_state_preserves_axes_and_maps_buttons_in_gen5_packet() {
        let state = State {
            buttons: 0x5011,
            triggers: [11, 21],
            sticks: [-17000, 0, 10, 32767],
        }
        .mapped(true);
        let p = state.wire(2, 5);
        assert_eq!(p.len(), 26);
        assert_eq!(&p[0..12], &[26, 0, 2, 0, 5, 0, 20, 0, 17, 160, 11, 21]);
        assert_eq!(&p[12..14], &(-17000i16).to_le_bytes());
        assert_eq!(&p[20..], &[156, 0, 0, 0, 85, 0]);
    }
}
