// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! The pad thread. SDL3 reads every pad, including XInput ones, so no pad is ever seen twice. Without
//! SDL3.dll the thread reads XInput itself. Pads are opened only while a pane receives them.
use crate::{
    gamepad::*,
    playback::Surface,
    sdl::{Api, Gamepad},
};
use std::{
    collections::BTreeMap,
    ffi::{CStr, c_int},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::{
    Input::XboxController::{XINPUT_STATE, XINPUT_VIBRATION, XInputGetState, XInputSetState},
    WindowsAndMessaging::{DispatchMessageW, PeekMessageW},
};

/// Mappings for pads SDL does not know by itself. See `scripts/update-gamepad-mappings.py`.
static MAPPINGS: &[u8] = include_bytes!("../assets/gamecontrollerdb.txt");
/// Pads present at launch: a bit mask, or one of these.
static PRESENT: AtomicU32 = AtomicU32::new(NOT_RUNNING);
const NOT_RUNNING: u32 = u32::MAX;
const SEARCHING: u32 = u32::MAX - 1;

/// Controllers to announce in a launch request.
pub fn connected_mask() -> u16 {
    let deadline = Instant::now() + Duration::from_millis(1500);
    while PRESENT.load(Ordering::Acquire) == SEARCHING && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    match PRESENT.load(Ordering::Acquire) {
        NOT_RUNNING => (0..4).filter(|i| xinput(*i).is_some()).fold(0, |m, i| m | 1 << i),
        SEARCHING => 0,
        mask => mask as u16,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listed {
    pub id: u32,
    pub name: String,
    pub kind: u8,
    pub battery: Option<u8>,
    /// Controller number on the host while the pad is in use.
    pub slot: Option<usize>,
}
#[derive(Default)]
struct Shared {
    router: Mutex<Router>,
    list: Mutex<Vec<Listed>>,
    stop: AtomicBool,
}
pub struct Hub {
    shared: Arc<Shared>,
    thread: Option<thread::JoinHandle<()>>,
}
impl Hub {
    pub fn start() -> Self {
        PRESENT.store(SEARCHING, Ordering::Release);
        let shared = Arc::new(Shared::default());
        let state = shared.clone();
        let thread = thread::spawn(move || {
            // SDL has one global state, so a second hub waits until the first has quit.
            static ONE: Mutex<()> = Mutex::new(());
            let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
            match Sdl::open() {
                Some(mut sdl) => run(&state, &mut sdl),
                None => run(&state, &mut XInput::default()),
            }
            PRESENT.store(NOT_RUNNING, Ordering::Release);
        });
        Self { shared, thread: Some(thread) }
    }
    /// Choose the pane that gets the pads. The previous one is released before this returns.
    pub fn aim(&self, target: Option<&Arc<Surface>>, options: Options) {
        self.shared.router.lock().unwrap().aim(target, options);
        if let Some(thread) = &self.thread {
            thread.thread().unpark();
        }
    }
    pub fn list(&self) -> Vec<Listed> {
        self.shared.list.lock().unwrap().clone()
    }
}
impl Drop for Hub {
    fn drop(&mut self) {
        self.shared.router.lock().unwrap().aim(None, Options::default());
        self.shared.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}
trait Backend {
    /// Connected pads. With `open`, also their state.
    fn poll(&mut self, open: bool) -> (Vec<Listed>, Vec<Reading>);
    fn apply(&mut self, id: u32, feedback: Feedback);
    /// Stop everything the host asked for.
    fn calm(&mut self, id: u32);
    fn set_player_index(&mut self, _id: u32, _slot: Option<usize>) {}
}
fn run(shared: &Shared, backend: &mut dyn Backend) {
    while !shared.stop.load(Ordering::Acquire) {
        let wanted = shared.router.lock().unwrap().target().cloned();
        let (mut list, pads) = backend.poll(wanted.is_some());
        PRESENT.store((1u32 << list.len().min(SLOTS)) - 1, Ordering::Release);
        let (quiet, asked) = {
            let mut router = shared.router.lock().unwrap();
            // The pane can change while the pads were read. Such a reading belongs to nobody.
            if let (Some(a), Some(b)) = (&wanted, router.target())
                && Arc::ptr_eq(a, b)
            {
                router.route(&pads, Instant::now());
            }
            for pad in &mut list {
                pad.slot = router.target().and_then(|_| router.seat(pad.id));
            }
            router.requests()
        };
        for pad in &list {
            backend.set_player_index(pad.id, pad.slot);
        }
        *shared.list.lock().unwrap() = list;
        quiet.into_iter().for_each(|id| backend.calm(id));
        asked.into_iter().for_each(|(id, feedback)| backend.apply(id, feedback));
        if wanted.is_some() {
            thread::sleep(Duration::from_millis(4));
        } else {
            thread::park_timeout(Duration::from_millis(100));
        }
    }
    let quiet = shared.router.lock().unwrap().requests().0;
    quiet.into_iter().for_each(|id| backend.calm(id));
}

/// The host is told to repeat long effects, so an unanswered one ends by itself, as in the old client.
const EFFECT_MS: u32 = 30000;
const SENSORS: [c_int; 2] = [1, 2];
/// Order of `SDL_GamepadButton`: south, east, west, north, back, guide, start, sticks, shoulders,
/// directions, misc, four paddles, touchpad.
const BUTTONS: [u32; 21] = [
    0x1000, 0x2000, 0x4000, 0x8000, 0x20, 0x400, 0x10, 0x40, 0x80, 0x100, 0x200, 1, 2, 4, 8, 0x200000,
    0x10000, 0x20000, 0x40000, 0x80000, 0x100000,
];
struct Opened {
    pad: *mut Gamepad,
    info: Info,
    touchpads: [c_int; 2],
    motion: [bool; 2],
    adaptive: bool,
    clickpad_emulation: bool,
    player_index: Option<c_int>,
    battery: Option<(u8, u8)>,
    checked: Instant,
}
struct Sdl {
    api: Api,
    opened: BTreeMap<u32, Opened>,
}
impl Sdl {
    fn open() -> Option<Self> {
        let api = Api::load()?;
        unsafe {
            for (name, value) in [
                (c"SDL_NO_SIGNAL_HANDLERS", c"1"),
                // Selene decides by itself which window state may send input.
                (c"SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", c"1"),
                // Do not switch a pad to its extended mode, which other programs cannot read, before a host needs it.
                (c"SDL_JOYSTICK_ENHANCED_REPORTS", c"auto"),
            ] {
                (api.SDL_SetHint)(name.as_ptr(), value.as_ptr());
            }
            const GAMEPAD: u32 = 0x2000;
            if !(api.SDL_InitSubSystem)(GAMEPAD) {
                (api.SDL_Quit)();
                return None;
            }
            let data = (api.SDL_IOFromConstMem)(MAPPINGS.as_ptr().cast(), MAPPINGS.len());
            (api.SDL_AddGamepadMappingsFromIO)(data, true);
            (api.SDL_SetGamepadEventsEnabled)(false);
            (api.SDL_SetJoystickEventsEnabled)(false);
        }
        Some(Self { api, opened: BTreeMap::new() })
    }
    fn ids(&self) -> Vec<u32> {
        unsafe {
            let mut count = 0;
            let list = (self.api.SDL_GetGamepads)(&mut count);
            if list.is_null() {
                return vec![];
            }
            let ids = std::slice::from_raw_parts(list, count.max(0) as usize).to_vec();
            (self.api.SDL_free)(list.cast());
            ids
        }
    }
    fn start(&self, id: u32) -> Option<Opened> {
        let a = &self.api;
        unsafe {
            let pad = (a.SDL_OpenGamepad)(id);
            if pad.is_null() {
                return None;
            }
            let properties = (a.SDL_GetGamepadProperties)(pad);
            let has = |name: &CStr| (a.SDL_GetBooleanProperty)(properties, name.as_ptr(), false);
            let pads = (a.SDL_GetNumGamepadTouchpads)(pad);
            let touchpads = [0, 1].map(|i| if i < pads { (a.SDL_GetNumGamepadTouchpadFingers)(pad, i).clamp(0, 2) } else { 0 });
            let battery = self.battery(pad);
            let mut capabilities = 0;
            for (bit, present) in [
                (ANALOG_TRIGGERS, self.analog_triggers(pad)),
                (RUMBLE, has(c"SDL.joystick.cap.rumble")),
                (TRIGGER_RUMBLE, has(c"SDL.joystick.cap.trigger_rumble")),
                (TOUCHPAD, touchpads[0] > 0),
                (DUAL_TOUCHPAD, touchpads[1] > 0),
                (ACCEL, (a.SDL_GamepadHasSensor)(pad, SENSORS[0])),
                (GYRO, (a.SDL_GamepadHasSensor)(pad, SENSORS[1])),
                (BATTERY, battery.is_some()),
                (RGB_LED, has(c"SDL.joystick.cap.rgb_led")),
            ] {
                capabilities |= if present { bit } else { 0 };
            }
            let buttons = (0..).zip(BUTTONS).filter(|(i, _)| (a.SDL_GamepadHasButton)(pad, *i)).fold(0, |all, (_, bit)| all | bit);
            let pad_kind = kind((a.SDL_GetGamepadTypeForID)(id));
            let clickpad_emulation = pad_kind == PLAYSTATION && (buttons & 0x100000) == 0;
            let info = Info { kind: pad_kind, capabilities, buttons };
            Some(Opened {
                pad,
                info,
                touchpads,
                motion: [false; 2],
                adaptive: false,
                clickpad_emulation,
                player_index: None,
                battery,
                checked: Instant::now(),
            })
        }
    }
    fn analog_triggers(&self, pad: *mut Gamepad) -> bool {
        const AXIS: c_int = 2;
        const LEFT_TRIGGER: c_int = 4;
        const RIGHT_TRIGGER: c_int = 5;
        unsafe {
            let mut count = 0;
            let list = (self.api.SDL_GetGamepadBindings)(pad, &mut count);
            if list.is_null() {
                return false;
            }
            let found = std::slice::from_raw_parts(list, count.max(0) as usize)
                .iter()
                .any(|b| (**b).output_type == AXIS && matches!((**b).output[0], LEFT_TRIGGER | RIGHT_TRIGGER) && (**b).input_type == AXIS);
            (self.api.SDL_free)(list.cast());
            found
        }
    }
    fn battery(&self, pad: *mut Gamepad) -> Option<(u8, u8)> {
        let mut percent = -1;
        // On battery, charging, charged. Everything else is unknown or has no battery.
        let state = match unsafe { (self.api.SDL_GetGamepadPowerInfo)(pad, &mut percent) } {
            1 => 2,
            3 => 3,
            4 => 5,
            _ => return None,
        };
        Some((state, u8::try_from(percent).ok().filter(|p| *p <= 100).unwrap_or(0xff)))
    }
    fn read(&self, id: u32, o: &Opened) -> Reading {
        let a = &self.api;
        let mut reading = Reading { id, info: o.info, battery: o.battery, ..Default::default() };
        unsafe {
            let axis = |i| (a.SDL_GetGamepadAxis)(o.pad, i);
            let up = |v: i16| -v.max(-32767);
            let mut buttons = (0..).zip(BUTTONS).filter(|(i, _)| (a.SDL_GamepadHasButton)(o.pad, *i) && (a.SDL_GetGamepadButton)(o.pad, *i)).fold(0, |all, (_, bit)| all | bit);
            if o.clickpad_emulation && buttons == (0x20 | 0x400) {
                buttons = 0x100000;
            }
            reading.state = State {
                buttons,
                triggers: [4, 5].map(|i| (i32::from(axis(i).max(0)) * 255 / 32767) as u8),
                sticks: [axis(0), up(axis(1)), axis(2), up(axis(3))],
            };
            for (pad, fingers) in o.touchpads.iter().enumerate() {
                for finger in 0..*fingers {
                    let (mut down, mut at) = (false, [0f32; 3]);
                    let [x, y, pressure] = &mut at;
                    if (a.SDL_GetGamepadTouchpadFinger)(o.pad, pad as c_int, finger, &mut down, x, y, pressure) && down {
                        reading.touches[pad][finger as usize] = Some(at);
                    }
                }
            }
            for (i, sensor) in SENSORS.into_iter().enumerate() {
                let mut value = [0f32; 3];
                if o.motion[i]
                    && (a.SDL_GamepadSensorEnabled)(o.pad, sensor)
                    && (a.SDL_GetGamepadSensorData)(o.pad, sensor, value.as_mut_ptr(), 3)
                {
                    // SDL reports radians per second, the protocol wants degrees.
                    reading.motion[i] = Some(if i == 1 { value.map(f32::to_degrees) } else { value });
                }
            }
        }
        reading
    }
    fn close(&mut self, id: u32) {
        self.calm(id);
        if let Some(o) = self.opened.remove(&id) {
            unsafe { (self.api.SDL_CloseGamepad)(o.pad) }
        }
    }
}
fn kind(sdl: c_int) -> u8 {
    match sdl {
        2 | 3 => XBOX,
        4..=6 => PLAYSTATION,
        7..=11 => NINTENDO,
        12 => STEAM,
        _ => 0,
    }
}
impl Backend for Sdl {
    fn poll(&mut self, open: bool) -> (Vec<Listed>, Vec<Reading>) {
        unsafe {
            // Windows tells SDL about new devices through messages to this thread.
            let mut message = std::mem::zeroed();
            while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, 1) != 0 {
                DispatchMessageW(&message);
            }
            (self.api.SDL_UpdateGamepads)();
            // Nobody reads SDL's own event queue.
            (self.api.SDL_FlushEvents)(0, 0xffff);
        }
        let ids = self.ids();
        for id in self.opened.keys().copied().collect::<Vec<_>>() {
            let gone = !ids.contains(&id) || !unsafe { (self.api.SDL_GamepadConnected)(self.opened[&id].pad) };
            if !open || gone {
                self.close(id);
            }
        }
        if open {
            for id in &ids {
                if self.opened.len() < SLOTS
                    && !self.opened.contains_key(id)
                    && let Some(o) = self.start(*id)
                {
                    self.opened.insert(*id, o);
                }
            }
        }
        for id in self.opened.keys().copied().collect::<Vec<_>>() {
            let o = &self.opened[&id];
            if o.checked.elapsed() > Duration::from_secs(2) {
                let battery = self.battery(o.pad);
                let o = self.opened.get_mut(&id).unwrap();
                (o.battery, o.checked) = (battery, Instant::now());
            }
        }
        let list = ids.iter().map(|id| unsafe {
            let name = (self.api.SDL_GetGamepadNameForID)(*id);
            Listed {
                id: *id,
                name: if name.is_null() { String::new() } else { CStr::from_ptr(name).to_string_lossy().into_owned() },
                kind: kind((self.api.SDL_GetGamepadTypeForID)(*id)),
                battery: self.opened.get(id).and_then(|o| o.battery).map(|b| b.1).filter(|p| *p <= 100),
                slot: None,
            }
        });
        (list.collect(), self.opened.iter().map(|(id, o)| self.read(*id, o)).collect())
    }
    fn apply(&mut self, id: u32, feedback: Feedback) {
        let a = &self.api;
        let Some(o) = self.opened.get_mut(&id) else {
            return;
        };
        unsafe {
            match feedback {
                Feedback::Rumble(low, high) => {
                    (a.SDL_RumbleGamepad)(o.pad, low, high, EFFECT_MS);
                }
                Feedback::Triggers(left, right) => {
                    (a.SDL_RumbleGamepadTriggers)(o.pad, left, right, EFFECT_MS);
                }
                Feedback::Motion(sensor, rate) => {
                    if let Some(slot) = sensor.checked_sub(1).and_then(|i| o.motion.get_mut(usize::from(i))) {
                        *slot = rate > 0;
                    }
                    if (a.SDL_GamepadHasSensor)(o.pad, sensor.into()) {
                        (a.SDL_SetGamepadSensorEnabled)(o.pad, sensor.into(), rate > 0);
                    }
                }
                Feedback::Led([r, g, b]) => {
                    (a.SDL_SetGamepadLED)(o.pad, r, g, b);
                }
                Feedback::Adaptive(flags, left, right) => {
                    const PS5: c_int = 6;
                    if (a.SDL_GetGamepadTypeForID)(id) == PS5 {
                        o.adaptive = true;
                        let report = trigger_report(flags, left, right);
                        (a.SDL_SendGamepadEffect)(o.pad, report.as_ptr().cast(), report.len() as c_int);
                    }
                }
            }
        }
    }
    fn calm(&mut self, id: u32) {
        let Some(o) = self.opened.get_mut(&id) else {
            return;
        };
        let (motion, adaptive) = (std::mem::take(&mut o.motion), std::mem::take(&mut o.adaptive));
        self.apply(id, Feedback::Rumble(0, 0));
        self.apply(id, Feedback::Triggers(0, 0));
        if motion[0] {
            self.apply(id, Feedback::Motion(1, 0));
        }
        if motion[1] {
            self.apply(id, Feedback::Motion(2, 0));
        }
        if adaptive {
            // Effect 5 returns a trigger to its normal resistance.
            let mut off = [0; 11];
            off[0] = 5;
            self.apply(id, Feedback::Adaptive(0x0c, off, off));
            self.opened.get_mut(&id).unwrap().adaptive = false;
        }
    }
    fn set_player_index(&mut self, id: u32, slot: Option<usize>) {
        let Some(o) = self.opened.get_mut(&id) else {
            return;
        };
        let index = slot.map_or(-1, |s| s as c_int);
        if o.player_index != Some(index) {
            unsafe { (self.api.SDL_SetGamepadPlayerIndex)(o.pad, index) };
            o.player_index = Some(index);
        }
    }
}
impl Drop for Sdl {
    fn drop(&mut self) {
        for id in self.opened.keys().copied().collect::<Vec<_>>() {
            self.close(id);
        }
        unsafe { (self.api.SDL_Quit)() }
    }
}
/// DualSense output report with only the trigger effects set.
fn trigger_report(flags: u8, left: [u8; 11], right: [u8; 11]) -> [u8; 47] {
    let mut report = [0; 47];
    report[0] = flags & 0x0c;
    report[10..21].copy_from_slice(&right);
    report[21..32].copy_from_slice(&left);
    report
}

fn xinput(slot: u32) -> Option<State> {
    let mut state: XINPUT_STATE = Default::default();
    if unsafe { XInputGetState(slot, &mut state) } != 0 {
        return None;
    }
    let p = state.Gamepad;
    Some(State {
        buttons: p.wButtons.into(),
        triggers: [p.bLeftTrigger, p.bRightTrigger],
        sticks: [p.sThumbLX, p.sThumbLY, p.sThumbRX, p.sThumbRY],
    })
}
#[derive(Default)]
struct XInput {
    /// Asking for a missing pad is slow, so look for new ones only now and then.
    found: [bool; 4],
    searched: Option<Instant>,
}
impl Backend for XInput {
    fn poll(&mut self, open: bool) -> (Vec<Listed>, Vec<Reading>) {
        let search = self.searched.is_none_or(|t| t.elapsed() > Duration::from_secs(1));
        if search {
            self.searched = Some(Instant::now());
        }
        let (mut list, mut pads) = (vec![], vec![]);
        for slot in 0..4 {
            let found = &mut self.found[slot as usize];
            let state = if *found || search { xinput(slot) } else { None };
            *found = state.is_some();
            let Some(state) = state else { continue };
            let id = slot + 1;
            list.push(Listed { id, name: format!("Xbox {id}"), kind: XBOX, ..Default::default() });
            if open {
                let info = Info { kind: XBOX, capabilities: ANALOG_TRIGGERS | RUMBLE, buttons: 0xf3ff };
                pads.push(Reading { id, info, state, ..Default::default() });
            }
        }
        (list, pads)
    }
    fn apply(&mut self, id: u32, feedback: Feedback) {
        if let Feedback::Rumble(low, high) = feedback {
            let effect = XINPUT_VIBRATION { wLeftMotorSpeed: low, wRightMotorSpeed: high };
            unsafe { XInputSetState(id - 1, &effect) };
        }
    }
    fn calm(&mut self, id: u32) {
        self.apply(id, Feedback::Rumble(0, 0));
    }
}
#[cfg(test)]
#[path = "pads_tests.rs"]
mod tests;
