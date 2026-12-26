// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Foreground-only Win and Alt+Tab routing using the shipped system_keys policy.
//! The owner is a single foreground Qt HWND and one authenticated Player generation.
//! Releasing the capture drops the only strong reference to the route.
use moonlight_workspace::{input::Input, playback::Surface};
use std::{
    cell::{Cell, RefCell},
    ptr::{null, null_mut},
    sync::{Arc, Weak},
};
use windows_sys::Win32::{
    Foundation::HWND,
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Input::KeyboardAndMouse::{GetFocus, VK_LWIN, VK_RWIN, VK_TAB},
        WindowsAndMessaging::*,
    },
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentThreadId() -> u32;
}

struct Route {
    hwnd: usize,
    surface: Weak<Surface>,
}
thread_local! {
    static ROUTE:RefCell<Weak<Route>>=const {RefCell::new(Weak::new())};
    static TAB_DOWN: Cell<bool>=const {Cell::new(false)};
}
fn permitted(policy: &str, fullscreen: bool) -> bool {
    policy == "remote" || (policy == "fullscreen" && fullscreen)
}
fn reserved(key: u16, alt: bool, tab_down: bool) -> bool {
    matches!(key, VK_LWIN | VK_RWIN) || (key == VK_TAB && (alt || tab_down))
}
pub(super) fn focused(hwnd: HWND) -> bool {
    let mut process = 0;
    unsafe {
        !hwnd.is_null()
            && GetForegroundWindow() == hwnd
            && GetFocus() == hwnd
            && GetWindowThreadProcessId(hwnd, &mut process) == GetCurrentThreadId()
            && process == std::process::id()
    }
}
unsafe extern "system" fn callback(code: i32, message: usize, data: isize) -> isize {
    if code == HC_ACTION as i32
        && data != 0
        && let Some(route) = ROUTE.with_borrow(Weak::upgrade)
        && focused(route.hwnd as HWND)
        && let Some(surface) = route.surface.upgrade()
        && surface.interactive()
    {
        let event = unsafe { &*(data as *const KBDLLHOOKSTRUCT) };
        let key = event.vkCode as u16;
        if reserved(key, event.flags & LLKHF_ALTDOWN != 0, TAB_DOWN.get()) {
            let down = event.flags & LLKHF_UP == 0;
            if let Ok(mut q) = surface.input.lock() {
                if q.len() >= 512 {
                    q.clear();
                    q.push_back(Input::Release);
                    TAB_DOWN.set(false);
                } else {
                    if key == VK_TAB {
                        TAB_DOWN.set(down)
                    }
                    q.push_back(Input::Key(key, down));
                }
                return 1;
            }
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, message, data) }
}

pub struct Capture {
    hook: usize,
    _route: Arc<Route>,
}
impl Capture {
    pub fn start(
        hwnd: usize,
        policy: &str,
        fullscreen: bool,
        surface: &Arc<Surface>,
    ) -> Result<Option<Self>, String> {
        if !permitted(policy, fullscreen) {
            return Ok(None);
        }
        if !focused(hwnd as HWND) || !surface.interactive() {
            return Err("System keys require the focused Qt window on its owner thread".into());
        }
        let route = Arc::new(Route {
            hwnd,
            surface: Arc::downgrade(surface),
        });
        let hook = unsafe {
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(callback), GetModuleHandleW(null()), 0)
        };
        if hook.is_null() {
            return Err(format!(
                "System shortcut routing failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        ROUTE.replace(Arc::downgrade(&route));
        TAB_DOWN.set(false);
        Ok(Some(Self {
            hook: hook as usize,
            _route: route,
        }))
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        unsafe {
            UnhookWindowsHookEx(self.hook as HHOOK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn policy_and_key_scope() {
        for fs in [true, false] {
            assert!(!permitted("local", fs));
            assert!(permitted("remote", fs));
            assert_eq!(permitted("fullscreen", fs), fs);
            assert!(!permitted("unknown", fs));
        }
        assert!(reserved(VK_LWIN, false, false) && reserved(VK_RWIN, false, false));
        assert!(reserved(VK_TAB, true, false) && reserved(VK_TAB, false, true));
        for key in [VK_TAB, 0x11, 0x12, 65, 67, 88, 86] {
            assert!(!reserved(key, false, false))
        }
        let f = Arc::new(Surface::default());
        assert!(Capture::start(0, "remote", true, &f).is_err());
        assert!(
            Capture::start(0, "fullscreen", false, &f)
                .unwrap()
                .is_none()
        );
    }
}
