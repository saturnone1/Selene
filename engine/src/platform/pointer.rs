// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Relative pointer capture outside Windows. Same contract as `qt_mouse.rs`.
//! On Linux X11, dynamically loads libX11 and libXi to grab the pointer and read
//! unaccelerated XI_RawMotion deltas without any build-time X11 dependency.
use moonlight_workspace::playback::Surface;
use std::sync::Arc;

#[cfg(not(target_os = "linux"))]
pub struct Capture;
#[cfg(not(target_os = "linux"))]
impl Capture {
    pub fn start(_window: usize, _surface: &Arc<Surface>) -> Result<Self, String> {
        Err("Relative mouse is not available on this system".into())
    }
    pub fn valid(&self) -> bool {
        false
    }
    pub fn count(&self) -> u64 {
        0
    }
}

#[cfg(target_os = "linux")]
mod x11 {
    use moonlight_workspace::{input::Input, playback::Surface};
    use std::{
        ffi::{CStr, c_char, c_int, c_long, c_uint, c_ulong, c_void},
        ptr::{null, null_mut},
        sync::{
            Arc,
            atomic::{AtomicBool, AtomicU64, Ordering},
        },
        thread,
        time::Duration,
    };

    const RTLD_LAZY: c_int = 1;
    const GENERIC_EVENT: c_int = 35;
    const XI_ALL_MASTER_DEVICES: c_int = 1;
    const XI_RAW_MOTION: c_int = 17;
    const GRAB_MODE_ASYNC: c_int = 1;
    const POINTER_MOTION_MASK: c_uint = 1 << 6;
    const GRAB_SUCCESS: c_int = 0;

    unsafe extern "C" {
        fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> c_int;
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct XColor {
        pixel: c_ulong,
        red: u16,
        green: u16,
        blue: u16,
        flags: i8,
        pad: i8,
    }

    #[repr(C)]
    struct XGenericEventCookie {
        type_: c_int,
        serial: c_ulong,
        send_event: c_int,
        display: *mut c_void,
        extension: c_int,
        evtype: c_int,
        cookie: c_uint,
        data: *mut c_void,
    }

    #[repr(C)]
    struct XIValuatorState {
        mask_len: c_int,
        mask: *mut u8,
        values: *mut f64,
    }

    #[repr(C)]
    struct XIRawEvent {
        type_: c_int,
        serial: c_ulong,
        send_event: c_int,
        display: *mut c_void,
        extension: c_int,
        evtype: c_int,
        time: c_ulong,
        deviceid: c_int,
        sourceid: c_int,
        detail: c_int,
        flags: c_int,
        valuators: XIValuatorState,
        raw_values: *mut f64,
    }

    #[repr(C)]
    struct XIEventMask {
        deviceid: c_int,
        mask_len: c_int,
        mask: *mut u8,
    }

    #[repr(C)]
    union XEvent {
        type_: c_int,
        xcookie: std::mem::ManuallyDrop<XGenericEventCookie>,
        pad: [c_long; 24],
    }

    struct Libs {
        x11: *mut c_void,
        xi: *mut c_void,
        open_display: unsafe extern "C" fn(*const c_char) -> *mut c_void,
        close_display: unsafe extern "C" fn(*mut c_void) -> c_int,
        default_root: unsafe extern "C" fn(*mut c_void) -> c_ulong,
        query_ext: unsafe extern "C" fn(
            *mut c_void,
            *const c_char,
            *mut c_int,
            *mut c_int,
            *mut c_int,
        ) -> c_int,
        get_focus: unsafe extern "C" fn(*mut c_void, *mut c_ulong, *mut c_int) -> c_int,
        create_pixmap: unsafe extern "C" fn(*mut c_void, c_ulong, c_uint, c_uint, c_uint) -> c_ulong,
        free_pixmap: unsafe extern "C" fn(*mut c_void, c_ulong) -> c_int,
        create_cursor: unsafe extern "C" fn(
            *mut c_void,
            c_ulong,
            c_ulong,
            *mut XColor,
            *mut XColor,
            c_uint,
            c_uint,
        ) -> c_ulong,
        free_cursor: unsafe extern "C" fn(*mut c_void, c_ulong) -> c_int,
        grab_pointer: unsafe extern "C" fn(
            *mut c_void,
            c_ulong,
            c_int,
            c_uint,
            c_int,
            c_int,
            c_ulong,
            c_ulong,
            c_ulong,
        ) -> c_int,
        ungrab_pointer: unsafe extern "C" fn(*mut c_void, c_ulong) -> c_int,
        pending: unsafe extern "C" fn(*mut c_void) -> c_int,
        next_event: unsafe extern "C" fn(*mut c_void, *mut XEvent) -> c_int,
        get_event_data: unsafe extern "C" fn(*mut c_void, *mut XGenericEventCookie) -> c_int,
        free_event_data: unsafe extern "C" fn(*mut c_void, *mut XGenericEventCookie),
        flush: unsafe extern "C" fn(*mut c_void) -> c_int,
        xi_select: unsafe extern "C" fn(*mut c_void, c_ulong, *mut XIEventMask, c_int) -> c_int,
    }
    unsafe impl Send for Libs {}

    impl Drop for Libs {
        fn drop(&mut self) {
            unsafe {
                if !self.xi.is_null() {
                    dlclose(self.xi);
                }
                if !self.x11.is_null() {
                    dlclose(self.x11);
                }
            }
        }
    }

    unsafe fn sym<T>(lib: *mut c_void, name: &CStr) -> Result<T, String> {
        let ptr = unsafe { dlsym(lib, name.as_ptr()) };
        if ptr.is_null() {
            return Err(format!("Missing X11 symbol {}", name.to_string_lossy()));
        }
        Ok(unsafe { std::mem::transmute_copy(&ptr) })
    }

    impl Libs {
        fn load() -> Result<Self, String> {
            unsafe {
                let x11 = dlopen(c"libX11.so.6".as_ptr(), RTLD_LAZY);
                if x11.is_null() {
                    return Err("Relative mouse requires X11 (libX11.so.6 not available)".into());
                }
                let xi = dlopen(c"libXi.so.6".as_ptr(), RTLD_LAZY);
                if xi.is_null() {
                    dlclose(x11);
                    return Err("Relative mouse requires XInput2 (libXi.so.6 not available)".into());
                }
                let loaded = (|| -> Result<Self, String> {
                    Ok(Self {
                        x11,
                        xi,
                        open_display: sym(x11, c"XOpenDisplay")?,
                        close_display: sym(x11, c"XCloseDisplay")?,
                        default_root: sym(x11, c"XDefaultRootWindow")?,
                        query_ext: sym(x11, c"XQueryExtension")?,
                        get_focus: sym(x11, c"XGetInputFocus")?,
                        create_pixmap: sym(x11, c"XCreatePixmap")?,
                        free_pixmap: sym(x11, c"XFreePixmap")?,
                        create_cursor: sym(x11, c"XCreatePixmapCursor")?,
                        free_cursor: sym(x11, c"XFreeCursor")?,
                        grab_pointer: sym(x11, c"XGrabPointer")?,
                        ungrab_pointer: sym(x11, c"XUngrabPointer")?,
                        pending: sym(x11, c"XPending")?,
                        next_event: sym(x11, c"XNextEvent")?,
                        get_event_data: sym(x11, c"XGetEventData")?,
                        free_event_data: sym(x11, c"XFreeEventData")?,
                        flush: sym(x11, c"XFlush")?,
                        xi_select: sym(xi, c"XISelectEvents")?,
                    })
                })();
                if loaded.is_err() {
                    dlclose(xi);
                    dlclose(x11);
                }
                loaded
            }
        }
    }

    fn push_delta(surface: &Arc<Surface>, count: &AtomicU64, dx: i16, dy: i16) {
        if dx == 0 && dy == 0 {
            return;
        }
        let mut q = surface.input.lock().unwrap();
        if q.len() < 512 {
            q.push_back(Input::Relative(dx, dy));
            count.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub struct Capture {
        stop: Arc<AtomicBool>,
        active: Arc<AtomicBool>,
        events: Arc<AtomicU64>,
        worker: Option<thread::JoinHandle<()>>,
    }

    impl Capture {
        pub fn start(window: usize, surface: &Arc<Surface>) -> Result<Self, String> {
            let libs = Libs::load()?;
            let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);
            let stop = Arc::new(AtomicBool::new(false));
            let active = Arc::new(AtomicBool::new(true));
            let events = Arc::new(AtomicU64::new(0));
            let stop_w = stop.clone();
            let active_w = active.clone();
            let events_w = events.clone();
            let surface = surface.clone();
            let win = window as c_ulong;

            let worker = thread::spawn(move || unsafe {
                let dpy = (libs.open_display)(null());
                if dpy.is_null() {
                    let _ = tx.send(Err("Relative mouse requires an active X11 display".into()));
                    active_w.store(false, Ordering::Release);
                    return;
                }
                let mut opcode = 0;
                let mut first_ev = 0;
                let mut first_err = 0;
                if (libs.query_ext)(
                    dpy,
                    c"XInputExtension".as_ptr(),
                    &mut opcode,
                    &mut first_ev,
                    &mut first_err,
                ) == 0
                {
                    (libs.close_display)(dpy);
                    let _ = tx.send(Err("XInput2 extension is unavailable".into()));
                    active_w.store(false, Ordering::Release);
                    return;
                }
                let root = (libs.default_root)(dpy);
                let pixmap = (libs.create_pixmap)(dpy, win, 1, 1, 1);
                let mut black = XColor::default();
                let cursor = if pixmap != 0 {
                    (libs.create_cursor)(dpy, pixmap, pixmap, &mut black, &mut black, 0, 0)
                } else {
                    0
                };
                if (libs.grab_pointer)(
                    dpy,
                    win,
                    1,
                    POINTER_MOTION_MASK,
                    GRAB_MODE_ASYNC,
                    GRAB_MODE_ASYNC,
                    win,
                    cursor,
                    0,
                ) != GRAB_SUCCESS
                {
                    if cursor != 0 {
                        (libs.free_cursor)(dpy, cursor);
                    }
                    if pixmap != 0 {
                        (libs.free_pixmap)(dpy, pixmap);
                    }
                    (libs.close_display)(dpy);
                    let _ = tx.send(Err("Could not grab the X11 pointer".into()));
                    active_w.store(false, Ordering::Release);
                    return;
                }
                let mut mask = [0u8; 4];
                mask[(XI_RAW_MOTION as usize) >> 3] |= 1 << ((XI_RAW_MOTION as usize) & 7);
                let mut em = XIEventMask {
                    deviceid: XI_ALL_MASTER_DEVICES,
                    mask_len: mask.len() as c_int,
                    mask: mask.as_mut_ptr(),
                };
                (libs.xi_select)(dpy, root, &mut em, 1);
                (libs.flush)(dpy);
                let _ = tx.send(Ok(()));

                let mut rx_rem = 0.0f64;
                let mut ry_rem = 0.0f64;
                let mut idle_ticks = 0u32;
                while !stop_w.load(Ordering::Acquire) {
                    if (libs.pending)(dpy) > 0 {
                        let mut ev = XEvent { pad: [0; 24] };
                        (libs.next_event)(dpy, &mut ev);
                        if ev.type_ == GENERIC_EVENT
                            && ev.xcookie.extension == opcode
                            && ev.xcookie.evtype == XI_RAW_MOTION
                            && (libs.get_event_data)(dpy, &mut *ev.xcookie) != 0
                        {
                            let raw = ev.xcookie.data as *const XIRawEvent;
                            if !raw.is_null() && !(*raw).raw_values.is_null() {
                                let mlen = (*raw).valuators.mask_len.max(0) as usize;
                                let mbits = if mlen > 0 && !(*raw).valuators.mask.is_null() {
                                    std::slice::from_raw_parts((*raw).valuators.mask, mlen)
                                } else {
                                    &[]
                                };
                                let mut idx = 0isize;
                                if mbits.first().is_some_and(|b| b & 1 != 0) {
                                    rx_rem += *(*raw).raw_values.offset(idx);
                                    idx += 1;
                                }
                                if mbits.first().is_some_and(|b| b & 2 != 0) {
                                    ry_rem += *(*raw).raw_values.offset(idx);
                                }
                                let dx = rx_rem.trunc();
                                let dy = ry_rem.trunc();
                                rx_rem -= dx;
                                ry_rem -= dy;
                                push_delta(
                                    &surface,
                                    &events_w,
                                    dx.clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16,
                                    dy.clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16,
                                );
                            }
                            (libs.free_event_data)(dpy, &mut *ev.xcookie);
                        }
                        idle_ticks = 0;
                    } else {
                        idle_ticks = idle_ticks.saturating_add(1);
                        if idle_ticks % 50 == 0 {
                            let mut focused: c_ulong = 0;
                            let mut revert = 0;
                            (libs.get_focus)(dpy, &mut focused, &mut revert);
                            if focused == 0 {
                                active_w.store(false, Ordering::Release);
                                break;
                            }
                        }
                        thread::sleep(Duration::from_millis(2));
                    }
                }
                (libs.ungrab_pointer)(dpy, 0);
                if cursor != 0 {
                    (libs.free_cursor)(dpy, cursor);
                }
                if pixmap != 0 {
                    (libs.free_pixmap)(dpy, pixmap);
                }
                (libs.flush)(dpy);
                (libs.close_display)(dpy);
                active_w.store(false, Ordering::Release);
            });

            match rx.recv() {
                Ok(Ok(())) => Ok(Self {
                    stop,
                    active,
                    events,
                    worker: Some(worker),
                }),
                Ok(Err(err)) => {
                    let _ = worker.join();
                    Err(err)
                }
                Err(_) => {
                    let _ = worker.join();
                    Err("Relative mouse worker exited".into())
                }
            }
        }

        pub fn valid(&self) -> bool {
            self.active.load(Ordering::Acquire)
        }

        pub fn count(&self) -> u64 {
            self.events.load(Ordering::Relaxed)
        }
    }

    impl Drop for Capture {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Release);
            if let Some(worker) = self.worker.take() {
                let _ = worker.join();
            }
        }
    }
}

#[cfg(target_os = "linux")]
pub use x11::Capture;
