// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Linux platform services: hardware decoders, evdev controllers, and idle inhibition.
use super::Hardware;
pub use super::unix::{
    AUDIO_REQUIRED, FFMPEG, IDENTITY_FILE, animations_enabled, discord, files, display_hdr, flush_compositor,
    notify_window, protect, pump_pad_messages, quiet, rumble_gamepad,
};
use std::{
    ffi::{c_int, c_ulong},
    fs::File,
    io::Write,
    os::fd::AsRawFd,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::Mutex,
    time::{Duration, Instant},
};

/// Hardware decoders tried in order before falling back to software decoding.
pub const HARDWARE: &[Hardware] = &[
    Hardware {
        name: "vaapi",
        args: &["-hwaccel", "vaapi", "-hwaccel_output_format", "vaapi"],
    },
    Hardware {
        name: "cuda",
        args: &["-hwaccel", "cuda", "-hwaccel_output_format", "cuda"],
    },
    Hardware {
        name: "vulkan",
        args: &["-hwaccel", "vulkan", "-hwaccel_output_format", "vulkan"],
    },
];

/// Inhibit desktop idle/screensaver on Wayland and X11 via systemd-inhibit when present.
#[derive(Default)]
pub struct KeepAwake(Option<Child>);
impl KeepAwake {
    pub fn set(&mut self, awake: bool) {
        if awake == self.0.is_some() {
            return;
        }
        if awake {
            let child = Command::new("systemd-inhibit")
                .args([
                    "--what=idle",
                    "--who=Selene",
                    "--why=Streaming session",
                    "--mode=block",
                    "cat",
                ])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok();
            self.0 = child;
        } else {
            self.stop();
        }
    }
    fn stop(&mut self) {
        if let Some(mut child) = self.0.take() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.flush();
            }
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
impl Drop for KeepAwake {
    fn drop(&mut self) {
        self.stop();
    }
}

// Linux asm-generic/ioctl.h encoding (shared by x86_64 and aarch64).
const fn ior(ty: u8, nr: u8, size: usize) -> c_ulong {
    ((2u32 << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | (nr as u32)) as c_ulong
}
const EV_KEY: u8 = 0x01;
const EV_ABS: u8 = 0x03;
const KEY_BYTES: usize = 96; // covers keycodes 0..768 (BTN_DPAD_* = 0x220..0x223)
const ABS_BYTES: usize = 8; // covers abs codes 0..64

const BTN_SOUTH: usize = 0x130;
const BTN_EAST: usize = 0x131;
const BTN_NORTH: usize = 0x133;
const BTN_WEST: usize = 0x134;
const BTN_TL: usize = 0x136;
const BTN_TR: usize = 0x137;
const BTN_SELECT: usize = 0x13a;
const BTN_START: usize = 0x13b;
const BTN_MODE: usize = 0x13c;
const BTN_THUMBL: usize = 0x13d;
const BTN_THUMBR: usize = 0x13e;
const BTN_DPAD_UP: usize = 0x220;
const BTN_DPAD_DOWN: usize = 0x221;
const BTN_DPAD_LEFT: usize = 0x222;
const BTN_DPAD_RIGHT: usize = 0x223;

const ABS_X: u8 = 0x00;
const ABS_Y: u8 = 0x01;
const ABS_Z: u8 = 0x02;
const ABS_RX: u8 = 0x03;
const ABS_RY: u8 = 0x04;
const ABS_RZ: u8 = 0x05;
const ABS_HAT0X: u8 = 0x10;
const ABS_HAT0Y: u8 = 0x11;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct AbsInfo {
    value: i32,
    minimum: i32,
    maximum: i32,
    fuzz: i32,
    flat: i32,
    resolution: i32,
}

unsafe extern "C" {
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
}

fn bit(bits: &[u8], code: usize) -> bool {
    bits.get(code / 8).is_some_and(|b| b & (1 << (code % 8)) != 0)
}

fn scale_axis(info: AbsInfo, invert: bool) -> i16 {
    let span = i64::from(info.maximum) - i64::from(info.minimum);
    if span <= 0 {
        return 0;
    }
    let clamped = i64::from(info.value).clamp(i64::from(info.minimum), i64::from(info.maximum));
    // Map [minimum, maximum] linearly to [-32767, 32767].
    let scaled = ((clamped - i64::from(info.minimum)) * 65534 + span / 2) / span - 32767;
    let value = if invert { -scaled } else { scaled };
    value.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16
}

fn scale_trigger(info: AbsInfo) -> u8 {
    let span = i64::from(info.maximum) - i64::from(info.minimum);
    if span <= 0 {
        return 0;
    }
    let clamped = i64::from(info.value).clamp(i64::from(info.minimum), i64::from(info.maximum));
    (((clamped - i64::from(info.minimum)) * 255 + span / 2) / span).clamp(0, 255) as u8
}

struct Device {
    path: PathBuf,
    file: File,
    abs_bits: [u8; ABS_BYTES],
}

impl Device {
    fn open(path: PathBuf) -> Option<Self> {
        let file = File::open(&path).ok()?;
        let fd = file.as_raw_fd();
        let mut key_bits = [0u8; KEY_BYTES];
        let mut abs_bits = [0u8; ABS_BYTES];
        if unsafe { ioctl(fd, ior(b'E', 0x20 + EV_KEY, KEY_BYTES), key_bits.as_mut_ptr()) } < 0 {
            return None;
        }
        // Require a standard gamepad face button so mice, keyboards and accelerometers are skipped.
        if !bit(&key_bits, BTN_SOUTH) && !bit(&key_bits, BTN_EAST) {
            return None;
        }
        let _ = unsafe { ioctl(fd, ior(b'E', 0x20 + EV_ABS, ABS_BYTES), abs_bits.as_mut_ptr()) };
        Some(Self {
            path,
            file,
            abs_bits,
        })
    }

    fn read_abs(&self, code: u8) -> Option<AbsInfo> {
        if !bit(&self.abs_bits, usize::from(code)) {
            return None;
        }
        let mut info = AbsInfo::default();
        let ok = unsafe {
            ioctl(
                self.file.as_raw_fd(),
                ior(b'E', 0x40 + code, size_of::<AbsInfo>()),
                &mut info as *mut AbsInfo,
            )
        };
        (ok >= 0).then_some(info)
    }

    fn poll(&self) -> Option<crate::gamepad::State> {
        let mut keys = [0u8; KEY_BYTES];
        if unsafe { ioctl(self.file.as_raw_fd(), ior(b'E', 0x18, KEY_BYTES), keys.as_mut_ptr()) }
            < 0
        {
            return None;
        }
        let mut buttons = map_buttons(&keys);
        if let Some(hat_x) = self.read_abs(ABS_HAT0X) {
            if hat_x.value < 0 {
                buttons |= 0x0004;
            } else if hat_x.value > 0 {
                buttons |= 0x0008;
            }
        }
        if let Some(hat_y) = self.read_abs(ABS_HAT0Y) {
            if hat_y.value < 0 {
                buttons |= 0x0001;
            } else if hat_y.value > 0 {
                buttons |= 0x0002;
            }
        }
        let triggers = [
            self.read_abs(ABS_Z).map_or(0, scale_trigger),
            self.read_abs(ABS_RZ).map_or(0, scale_trigger),
        ];
        // Linux evdev reports stick Y negative-up; XInput expects positive-up.
        let sticks = [
            self.read_abs(ABS_X).map_or(0, |a| scale_axis(a, false)),
            self.read_abs(ABS_Y).map_or(0, |a| scale_axis(a, true)),
            self.read_abs(ABS_RX).map_or(0, |a| scale_axis(a, false)),
            self.read_abs(ABS_RY).map_or(0, |a| scale_axis(a, true)),
        ];
        Some(crate::gamepad::State {
            buttons: u32::from(buttons),
            triggers,
            sticks,
        })
    }
}

fn map_buttons(keys: &[u8]) -> u16 {
    let mut buttons = 0u16;
    for (evdev, xinput) in [
        (BTN_DPAD_UP, 0x0001),
        (BTN_DPAD_DOWN, 0x0002),
        (BTN_DPAD_LEFT, 0x0004),
        (BTN_DPAD_RIGHT, 0x0008),
        (BTN_START, 0x0010),
        (BTN_SELECT, 0x0020),
        (BTN_THUMBL, 0x0040),
        (BTN_THUMBR, 0x0080),
        (BTN_TL, 0x0100),
        (BTN_TR, 0x0200),
        (BTN_MODE, 0x0400),
        (BTN_SOUTH, 0x1000),
        (BTN_EAST, 0x2000),
        (BTN_WEST, 0x4000),
        (BTN_NORTH, 0x8000),
    ] {
        if bit(keys, evdev) {
            buttons |= xinput;
        }
    }
    buttons
}

struct Registry {
    slots: [Option<Device>; 4],
    last_scan: Option<Instant>,
}

impl Registry {
    fn refresh(&mut self) {
        let now = Instant::now();
        if self
            .last_scan
            .is_some_and(|t| now.duration_since(t) < Duration::from_secs(1))
        {
            return;
        }
        self.last_scan = Some(now);
        if self.slots.iter().all(Option::is_some) {
            return;
        }
        let Ok(entries) = std::fs::read_dir("/dev/input") else {
            return;
        };
        let mut paths: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("event"))
            })
            .collect();
        paths.sort();
        for path in paths {
            if self
                .slots
                .iter()
                .any(|d| d.as_ref().is_some_and(|dev| dev.path == path))
            {
                continue;
            }
            let Some(empty) = self.slots.iter_mut().find(|d| d.is_none()) else {
                break;
            };
            if let Some(dev) = Device::open(path) {
                *empty = Some(dev);
            }
        }
    }
}

static GAMEPADS: Mutex<Registry> = Mutex::new(Registry {
    slots: [None, None, None, None],
    last_scan: None,
});

pub fn read_gamepad(slot: u8) -> Option<crate::gamepad::State> {
    if slot >= 4 {
        return None;
    }
    let mut reg = GAMEPADS.lock().ok()?;
    if reg.slots[usize::from(slot)].is_none() {
        reg.refresh();
    }
    let state = reg.slots[usize::from(slot)].as_ref()?.poll();
    if state.is_none() {
        reg.slots[usize::from(slot)] = None;
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evdev_axes_and_buttons_map_to_xinput_layout() {
        let mut keys = [0u8; KEY_BYTES];
        for code in [BTN_SOUTH, BTN_START, BTN_TL, BTN_DPAD_UP] {
            keys[code / 8] |= 1 << (code % 8);
        }
        assert_eq!(map_buttons(&keys), 0x1000 | 0x0010 | 0x0100 | 0x0001);
        let stick = AbsInfo {
            value: -32768,
            minimum: -32768,
            maximum: 32767,
            ..Default::default()
        };
        assert_eq!(scale_axis(stick, false), -32767);
        assert_eq!(scale_axis(stick, true), 32767);
        let trigger = AbsInfo {
            value: 512,
            minimum: 0,
            maximum: 1023,
            ..Default::default()
        };
        assert!((127..=128).contains(&scale_trigger(trigger)));
    }
}
