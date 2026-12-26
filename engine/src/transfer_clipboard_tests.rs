// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use super::*;
use std::{
    os::windows::process::CommandExt,
    process::Command,
    ptr::{null, null_mut},
};

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateWindowStationW(
        name: *const u16,
        flags: u32,
        access: u32,
        security: *const std::ffi::c_void,
    ) -> HANDLE;
    fn SetProcessWindowStation(station: HANDLE) -> i32;
    fn GetProcessWindowStation() -> HANDLE;
    fn CreateDesktopW(
        name: *const u16,
        device: *const u16,
        mode: *const std::ffi::c_void,
        flags: u32,
        access: u32,
        security: *const std::ffi::c_void,
    ) -> HANDLE;
    fn SetThreadDesktop(desktop: HANDLE) -> i32;
}

// Each subprocess owns an invisible station and desktop for the lifetime of the test.
#[test]
#[ignore = "requires permission to create a new private Win32 window station"]
fn private_station_clipboard() {
    if std::env::var_os("MOONLIGHT_PRIVATE_CLIPBOARD_TEST").is_none() {
        let test = std::thread::current().name().unwrap().to_owned();
        assert!(
            Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", &test, "--nocapture"])
                .env("MOONLIGHT_PRIVATE_CLIPBOARD_TEST", "1")
                .creation_flags(0x08000000)
                .status()
                .unwrap()
                .success()
        );
        return;
    }
    unsafe {
        // CWF_CREATE_ONLY fails if the generated station already exists.
        let mut nonce = [0; 16];
        openssl::rand::rand_bytes(&mut nonce).unwrap();
        let unique = wide(&format!("MoonlightTest-{}", hex::encode(nonce)));
        let station = CreateWindowStationW(unique.as_ptr(), 1, 0x003c, null());
        assert!(!station.is_null(), "{}", std::io::Error::last_os_error());
        assert_ne!(SetProcessWindowStation(station), 0);
        assert_eq!(GetProcessWindowStation(), station);
        let desk = CreateDesktopW(
            wide("private").as_ptr(),
            null(),
            null(),
            0,
            0x000f01ff,
            null(),
        );
        assert!(!desk.is_null());
        assert_ne!(SetThreadDesktop(desk), 0);
        let window = || {
            CreateWindowExW(
                0,
                wide("STATIC").as_ptr(),
                null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                null_mut(),
                null(),
            )
        };
        let a = window();
        let d = window();
        assert!(!a.is_null() && !d.is_null());
        publish(a, GetClipboardSequenceNumber(), "A-selected").unwrap();
        assert_eq!(read_text(d).unwrap(), "A-selected");
        assert_eq!(GetClipboardOwner(), a);
        let stale = GetClipboardSequenceNumber();
        publish(d, stale, "D-selected").unwrap();
        assert_eq!(read_text(a).unwrap(), "D-selected");
        assert!(publish(a, stale, "stale").is_err());
        {
            let _guard = Clipboard::open(d).unwrap();
            let fmt = RegisterClipboardFormatW(wide("FileGroupDescriptorW").as_ptr());
            assert_ne!(fmt, 0);
            let mem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, 596);
            assert!(!mem.is_null());
            assert!(!SetClipboardData(fmt, mem).is_null());
        }
        let seq = GetClipboardSequenceNumber();
        assert!(read_text(a).is_err());
        assert!(publish(a, seq, "plain replacement").is_err());
        assert_eq!(GetClipboardSequenceNumber(), seq);
        assert_eq!(GetClipboardOwner(), d);
        DestroyWindow(a);
        DestroyWindow(d);
    }
}
