// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
// Foreground only. The Qt window keeps normal click routing and owns all grabs.
use moonlight_workspace::{input::Input, playback::Surface};
use std::{cell::RefCell, sync::{Arc, Weak, atomic::{AtomicBool, AtomicU64, Ordering::*}}};
use windows_sys::Win32::{Foundation::HWND, UI::{Shell::{SetWindowSubclass,RemoveWindowSubclass,DefSubclassProc},WindowsAndMessaging::*}};
#[link(name="kernel32")]
unsafe extern "system" { fn GetTickCount() -> u32; }

struct Route {
    hwnd: usize,
    surface: Weak<Surface>,
    since: u32,
    live: AtomicBool,
    count: AtomicU64,
}
thread_local! {
    static ROUTE: RefCell<Weak<Route>> = const {RefCell::new(Weak::new())};
}
fn fresh(since: u32, at: u32) -> bool {
    (at.wrapping_sub(since) as i32) > 0
}
impl Route {
    fn push(&self, hwnd: usize, time: u32, delta: (i16,i16)) {
        if !self.live.load(Acquire) || self.hwnd != hwnd || !fresh(self.since,time) { return; }
        let Some(surface) = self.surface.upgrade() else {return};
        if !surface.interactive() {return}
        if let Ok(mut q)=surface.input.lock() {
            if !self.live.load(Acquire) || !surface.interactive() {return}
            if q.len()>=512 {
                self.live.store(false,Release);
                q.clear();
                q.push_back(Input::Release);
            } else {
                q.push_back(Input::Relative(delta.0,delta.1));
                self.count.fetch_add(1,Relaxed);
            }
        }
    }
}
unsafe extern "system" fn callback(h: HWND, msg:u32, w:usize, l:isize, id:usize, _:usize) -> isize {
    if let Some(route)=ROUTE.with_borrow(Weak::upgrade)
        && route.hwnd==h as usize && Arc::as_ptr(&route) as usize==id {
        if matches!(msg, WM_KILLFOCUS | WM_NCDESTROY) || (msg==WM_ACTIVATEAPP && w==0) {
            route.live.store(false, Release);
        } else if msg==WM_INPUT && w==0 && route.live.load(Acquire) {
            if !super::qt_system_keys::focused(h) {
                route.live.store(false,Release);
            } else if let Some(delta)=super::raw_mouse::delta(l) {
                route.push(h as usize,unsafe { GetMessageTime() } as u32,delta);
            }
        }
    }
    if msg==WM_NCDESTROY {unsafe {RemoveWindowSubclass(h,Some(callback),id);}}
    unsafe {DefSubclassProc(h,msg,w,l)}
}

pub struct Capture {
    route: Arc<Route>,
    _registration: super::raw_mouse::Capture,
}
impl Capture {
    pub fn start(hwnd:usize, surface:&Arc<Surface>) -> Result<Self,String> {
        if !super::qt_system_keys::focused(hwnd as HWND) || !surface.interactive() {
            return Err("Relative mouse requires the focused Qt window on its owner thread".into());
        }
        let registration=super::raw_mouse::Capture::acquire(hwnd as HWND)?;
        let route=Arc::new(Route {hwnd,surface:Arc::downgrade(surface),since:unsafe{GetTickCount()},
            live:AtomicBool::new(true),count:AtomicU64::new(0)});
        if unsafe {SetWindowSubclass(hwnd as HWND,Some(callback),Arc::as_ptr(&route) as usize,0)}==0 {
            return Err("Qt mouse routing unavailable".into());
        }
        ROUTE.replace(Arc::downgrade(&route));
        Ok(Self {route,_registration:registration})
    }
    pub fn valid(&self) -> bool {
        self.route.live.load(Acquire) && super::qt_system_keys::focused(self.route.hwnd as HWND)
    }
    pub fn count(&self) -> u64 {self.route.count.load(Relaxed)}
}
impl Drop for Capture {
    fn drop(&mut self) {
        self.route.live.store(false,Release);
        unsafe { RemoveWindowSubclass(self.route.hwnd as HWND,Some(callback),Arc::as_ptr(&self.route) as usize); }
    }
}
#[test]
fn stale_message_barrier() {
    assert!(!fresh(100,99));
    assert!(!fresh(100,100));
    assert!(fresh(100,101));
    assert!(fresh(u32::MAX,1));
    assert!(!fresh(1,u32::MAX));
}
