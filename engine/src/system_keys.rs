// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Forward only Win keys and Alt+Tab while the operator's captured workspace has foreground focus.
use super::*;
use std::cell::Cell;
pub const FORWARD: u32 = WM_APP + 120;
thread_local! {static WINDOW: Cell<HWND>=const {Cell::new(null_mut())}; static EPOCH: Cell<usize>=const {Cell::new(0)};static TAB_DOWN:Cell<bool>=const{Cell::new(false)};}

fn reserved(key: u16, alt: bool, tab_down: bool) -> bool {
    matches!(key, VK_LWIN | VK_RWIN) || (key == VK_TAB && (alt || tab_down))
}
unsafe extern "system" fn callback(code: i32, message: usize, data: isize) -> isize {
    unsafe {
        let h = WINDOW.get();
        if code == HC_ACTION as i32 && !h.is_null() && GetForegroundWindow() == h && GetFocus() == h
        {
            let event = &*(data as *const KBDLLHOOKSTRUCT);
            let key = event.vkCode as u16;
            if reserved(key, event.flags & LLKHF_ALTDOWN != 0, TAB_DOWN.get()) {
                let up = event.flags & LLKHF_UP != 0;
                if key == VK_TAB {
                    TAB_DOWN.set(!up);
                }
                let event = key as usize | (usize::from(up) << 16);
                if PostMessageW(h, FORWARD, event, EPOCH.get() as isize) != 0 {
                    return 1;
                }
            }
        }
        CallNextHookEx(null_mut(), code, message, data)
    }
}
pub struct Capture(HHOOK);
impl Capture {
    pub fn install(h: HWND) -> Result<Self, String> {
        let hook = unsafe {
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(callback), GetModuleHandleW(null()), 0)
        };
        if hook.is_null() {
            return Err(format!(
                "Windows system shortcut capture failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        EPOCH.set(EPOCH.get().wrapping_add(1));
        WINDOW.set(h);
        TAB_DOWN.set(false);
        Ok(Self(hook))
    }
    pub fn current(epoch: isize) -> bool {
        !WINDOW.get().is_null() && EPOCH.get() == epoch as usize
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        WINDOW.set(null_mut());
        TAB_DOWN.set(false);
        unsafe {
            UnhookWindowsHookEx(self.0);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_windows_keys_and_alt_tab_are_reserved() {
        assert!(reserved(VK_LWIN, false, false));
        assert!(reserved(VK_RWIN, false, false));
        assert!(reserved(VK_TAB, true, false));
        assert!(reserved(VK_TAB, false, true));
        for key in [VK_TAB, VK_CONTROL, VK_MENU, 67, 88, 86, 65] {
            assert!(!reserved(key, false, false));
        }
    }
}
