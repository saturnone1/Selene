// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Foreground relative input is acquired only for an explicitly captured stream.
use std::{io, mem::size_of, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::{
        Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture},
        Input::*,
    },
};
fn mouse_registration() -> io::Result<Option<RAWINPUTDEVICE>> {
    let size = size_of::<RAWINPUTDEVICE>() as u32;
    let mut n = 0;
    unsafe {
        if GetRegisteredRawInputDevices(null_mut(), &mut n, size) == u32::MAX {
            return Err(io::Error::last_os_error());
        }
        if n == 0 {
            return Ok(None);
        }
        let mut devices = vec![RAWINPUTDEVICE::default(); n as usize];
        let count = GetRegisteredRawInputDevices(devices.as_mut_ptr(), &mut n, size);
        if count == u32::MAX {
            return Err(io::Error::last_os_error());
        }
        Ok(devices
            .into_iter()
            .take(count as usize)
            .find(|d| d.usUsagePage == 1 && d.usUsage == 2))
    }
}
pub struct Capture(HWND);
impl Capture {
    pub fn acquire(h: HWND) -> Result<Self, String> {
        if mouse_registration().map_err(|e| e.to_string())?.is_some() {
            return Err("Another component is already using raw mouse input.".into());
        }
        let device = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2,
            dwFlags: 0,
            hwndTarget: h,
        };
        unsafe {
            if RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32) == 0 {
                return Err(io::Error::last_os_error().to_string());
            }
            let capture = Self(h);
            SetCapture(h);
            if GetCapture() != h {
                return Err("Unable to capture the pointer for this pane.".into());
            }
            Ok(capture)
        }
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        unsafe {
            if mouse_registration()
                .ok()
                .flatten()
                .is_some_and(|d| d.hwndTarget == self.0 && d.dwFlags == 0)
            {
                let remove = RAWINPUTDEVICE {
                    usUsagePage: 1,
                    usUsage: 2,
                    dwFlags: RIDEV_REMOVE,
                    hwndTarget: null_mut(),
                };
                RegisterRawInputDevices(&remove, 1, size_of::<RAWINPUTDEVICE>() as u32);
            }
            if GetCapture() == self.0 {
                ReleaseCapture();
            }
        }
    }
}
pub fn delta(handle: isize) -> Option<(i16, i16)> {
    let mut raw = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    unsafe {
        if GetRawInputData(
            handle as _,
            RID_INPUT,
            (&mut raw as *mut RAWINPUT).cast(),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        ) != size_of::<RAWINPUT>() as u32
            || raw.header.dwType != RIM_TYPEMOUSE
        {
            return None;
        }
        motion(raw.data.mouse)
    }
}
fn motion(m: RAWMOUSE) -> Option<(i16, i16)> {
    if m.usFlags & MOUSE_MOVE_ABSOLUTE != 0 || (m.lLastX == 0 && m.lLastY == 0) {
        return None;
    }
    Some((
        m.lLastX.clamp(-32768, 32767) as i16,
        m.lLastY.clamp(-32768, 32767) as i16,
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relative_counts_exclude_absolute_devices_and_saturate_signed_wire_values() {
        let mut m = RAWMOUSE::default();
        assert_eq!(motion(m), None);
        m.lLastX = -725;
        m.lLastY = 42;
        assert_eq!(motion(m), Some((-725, 42)));
        m.lLastX = i32::MIN;
        m.lLastY = i32::MAX;
        assert_eq!(motion(m), Some((i16::MIN, i16::MAX)));
        m.usFlags = MOUSE_MOVE_ABSOLUTE;
        assert_eq!(motion(m), None);
    }
}
