// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use super::{transfer::Operation, wide};
use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
use windows_sys::Win32::{
    Foundation::*,
    System::{DataExchange::*, Memory::*},
    UI::{Controls::Dialogs::*, WindowsAndMessaging::*},
};
pub const SEND: usize = 5101;
pub const GET: usize = 5102;
pub const TEXT_SEND: usize = 5103;
pub const TEXT_GET: usize = 5104;
pub const CANCEL: usize = 5105;
pub const MOVE_SEND: usize = 5106;
pub const MOVE_GET: usize = 5107;
pub const WORKBENCH_ACTIONS: &[(usize, &str)] = &[
    (5201, "Add or change host"),
    (5208, "Discover local host"),
    (5202, "Pair host"),
    (5209, "Cancel pairing"),
    (5203, "Select application"),
    (5204, "Connect"),
    (5205, "Disconnect"),
    (5217, "Workspace status"),
    (5218, "Open private browser"),
    (5219, "Return browser pane to stream"),
    (TEXT_SEND, "Send plain text to selected pane"),
    (TEXT_GET, "Receive plain text from selected pane"),
    (SEND, "Copy file to selected pane"),
    (GET, "Copy granted file from selected pane"),
    (MOVE_SEND, "Move file to selected pane with durable grant"),
    (MOVE_GET, "Move granted file from selected pane"),
    (CANCEL, "Cancel current transfer"),
];
unsafe fn menu_group(bar: HMENU, submenu: HMENU, title: &str) {
    unsafe {
        let title = wide(super::ui_language::label(title));
        if super::ui_language::rtl() {
            InsertMenuW(
                bar,
                0,
                MF_BYPOSITION | MF_POPUP | MFT_RIGHTORDER,
                submenu as usize,
                title.as_ptr(),
            );
        } else {
            AppendMenuW(bar, MF_POPUP, submenu as usize, title.as_ptr());
        }
    }
}
pub fn menu(h: HWND, mixed: bool) {
    unsafe {
        let bar = CreateMenu();
        let host = CreatePopupMenu();
        for (id, label) in [
            (5269, "Host and application library"),
            (5220, "Connection &workbench…"),
            (5222, "Register host…"),
            (5229, "Search local network"),
            (5250, "Refresh registered host status"),
            (5230, "Discovered hosts…"),
            (5221, "Assign registered host…"),
            (5251, "Connect to registered host…"),
            (5223, "Rename registered host…"),
            (5224, "Toggle host favorite"),
            (5225, "Unregister host…"),
            (5241, "Wake registered host"),
            (5242, "Set Wake-on-LAN address…"),
            (5243, "Remove saved pairing…"),
            (5201, "&Add or change host…"),
            (5208, "Discover &local host"),
            (5202, "&Pair selected host    F5"),
            (5209, "Cancel pairing request"),
            (5203, "Select &application…"),
            (5268, "View cached applications…"),
            (5244, "Test connection and view host details…"),
            (5245, "Quit selected running application…"),
            (5266, "Send next key combination to selected pane…"),
            (5204, "&Connect    F8"),
            (5205, "&Disconnect    F7"),
            (5215, "Connect all visible stream panes"),
            (5216, "Disconnect all stream panes"),
            (5217, "Workspace status…"),
            (5206, "Create &four-pane grid"),
            (5207, "Workspace &shortcuts…"),
        ] {
            AppendMenuW(
                host,
                MF_STRING,
                id,
                wide(super::ui_language::command(id, label)).as_ptr(),
            );
        }
        menu_group(bar, host, "&Host");
        let layouts = CreatePopupMenu();
        for (id, label) in [
            (5212, "&Single pane"),
            (5213, "&Two side by side"),
            (5214, "&Main and two secondary panes"),
            (5206, "&Four-pane grid"),
            (5231, "Independent row widths"),
            (5232, "Independent column heights"),
            (5233, "Balance dividers"),
            (5253, "Set selected divider ratio…"),
            (5234, "Restore hidden pane…"),
            (5240, "Save workspace"),
            (5256, "Export workspace copy…"),
            (5257, "Import workspace or Qt host list…"),
            (5258, "Change workspace save location…"),
            (5259, "Remove all hidden panes…"),
            (5239, "Resolve workspace edits…"),
        ] {
            AppendMenuW(
                layouts,
                MF_STRING,
                id,
                wide(super::ui_language::command(id, label)).as_ptr(),
            );
        }
        menu_group(bar, layouts, "&Layout");
        let preferences = CreatePopupMenu();
        for (id, label) in [
            (5226, "Common stream defaults…"),
            (5227, "Selected pane settings…"),
            (5267, "Save and apply changed stream settings"),
            (5228, "Workspace behavior…"),
            (5246, "Color theme…"),
            (5247, "Interface font…"),
            (5248, "Text size…"),
            (5249, "Toggle inspector"),
            (5260, "Toggle screen-only view"),
            (5261, "Pin or unpin management panels"),
            (5263, "Management menu shortcut…"),
            (5264, "Fullscreen shortcut…"),
            (5262, "About Moonlight…"),
        ] {
            AppendMenuW(
                preferences,
                MF_STRING,
                id,
                wide(super::ui_language::command(id, label)).as_ptr(),
            );
        }
        menu_group(bar, preferences, "&Settings");
        let presets = CreatePopupMenu();
        for (id, label) in [
            (5210, "&Save named preset…"),
            (5211, "&Load named preset…"),
            (5235, "Rename preset…"),
            (5236, "Delete preset…"),
            (5237, "Assign shortcut…"),
            (5238, "Update preset from workspace…"),
        ] {
            AppendMenuW(
                presets,
                MF_STRING,
                id,
                wide(super::ui_language::command(id, label)).as_ptr(),
            );
        }
        menu_group(bar, presets, "&Presets");
        if mixed {
            let browser = CreatePopupMenu();
            for (id, label) in [
                (5218, "&Open private browser in selected pane…"),
                (5219, "&Return pane to stream"),
            ] {
                AppendMenuW(
                    browser,
                    MF_STRING,
                    id,
                    wide(super::ui_language::command(id, label)).as_ptr(),
                );
            }
            menu_group(bar, browser, "&Browser");
        }
        let actions = CreatePopupMenu();
        for (id, label) in [
            (SEND, "&Copy file from this PC to selected pane…"),
            (GET, "Copy &granted file from selected pane to this PC…"),
            (TEXT_SEND, "Send plain &text to selected pane…"),
            (TEXT_GET, "&Receive plain text from selected pane…"),
            (
                MOVE_SEND,
                "Move file from this PC to selected pane (requires durable grant)…",
            ),
            (MOVE_GET, "Move granted file from selected pane to this PC…"),
            (CANCEL, "C&ancel current transfer"),
        ] {
            AppendMenuW(
                actions,
                MF_STRING,
                id,
                wide(super::ui_language::command(id, label)).as_ptr(),
            );
        }
        menu_group(bar, actions, "&Transfer");
        if super::ui_language::rtl() {
            let mut first: MENUITEMINFOW = std::mem::zeroed();
            first.cbSize = std::mem::size_of_val(&first) as u32;
            first.fMask = MIIM_FTYPE;
            if GetMenuItemInfoW(bar, 0, 1, &mut first) != 0 {
                first.fType |= MFT_RIGHTJUSTIFY;
                SetMenuItemInfoW(bar, 0, 1, &first);
            }
        }
        SetMenu(h, bar);
    }
}
struct Clipboard;
#[cfg(test)]
#[path = "transfer_clipboard_tests.rs"]
mod clipboard_tests;
impl Clipboard {
    fn open(h: HWND) -> Result<Self, String> {
        if unsafe { OpenClipboard(h) } == 0 {
            Err("Clipboard busy".into())
        } else {
            Ok(Self)
        }
    }
}
impl Drop for Clipboard {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}
fn plain() -> Result<(), String> {
    unsafe {
        let mut format = 0;
        loop {
            SetLastError(0);
            format = EnumClipboardFormats(format);
            if format == 0 {
                return if GetLastError() == 0 {
                    Ok(())
                } else {
                    Err("Clipboard format check failed".into())
                };
            }
            if !matches!(format, 1 | 7 | 13 | 16) {
                return Err("Clipboard contains formats other than plain text".into());
            }
        }
    }
}
fn read_text(h: HWND) -> Result<String, String> {
    unsafe {
        let _guard = Clipboard::open(h)?;
        plain()?;
        let mem = GetClipboardData(13);
        if mem.is_null() {
            return Err("No plain Unicode text".into());
        }
        let size = GlobalSize(mem);
        if !(2..=131074).contains(&size) {
            return Err("Text size out of range".into());
        }
        let p = GlobalLock(mem) as *const u16;
        if p.is_null() {
            return Err("Clipboard data unavailable".into());
        }
        let units = std::slice::from_raw_parts(p, size / 2);
        let result = units
            .iter()
            .position(|v| *v == 0)
            .and_then(|end| String::from_utf16(&units[..end]).ok());
        GlobalUnlock(mem);
        result
            .filter(|v| v.len() <= 65536)
            .ok_or_else(|| "Invalid or oversized text".into())
    }
}
pub fn publish(h: HWND, seq: u32, text: &str) -> Result<(), String> {
    unsafe {
        let _guard = Clipboard::open(h)?;
        plain()?;
        if GetClipboardSequenceNumber() != seq {
            return Err("Local clipboard changed. Received text discarded.".into());
        }
        let units = wide(text);
        let mem = GlobalAlloc(GMEM_MOVEABLE, units.len() * 2);
        if mem.is_null() {
            return Err("Allocation failed".into());
        }
        let p = GlobalLock(mem) as *mut u16;
        if p.is_null() {
            GlobalFree(mem);
            return Err("Allocation unavailable".into());
        }
        std::ptr::copy_nonoverlapping(units.as_ptr(), p, units.len());
        GlobalUnlock(mem);
        if EmptyClipboard() == 0 || SetClipboardData(13, mem).is_null() {
            GlobalFree(mem);
            return Err("Clipboard write failed".into());
        }
        Ok(())
    }
}
pub fn choose(h: HWND, id: usize, target: &str) -> Result<Option<Operation>, String> {
    unsafe {
        let to_host = matches!(id, SEND | TEXT_SEND | MOVE_SEND);
        let title = if to_host {
            format!("This PC → {target}")
        } else {
            format!("{target} → this PC")
        };
        if matches!(id, TEXT_SEND | TEXT_GET) {
            if MessageBoxW(h,wide(super::ui_language::label("Copy plain text between these clipboards now? Panes using the same remote OS login share that clipboard.")).as_ptr(),wide(&title).as_ptr(),super::ui_language::message_style(MB_OKCANCEL|MB_DEFBUTTON2))!=IDOK{return Ok(None);}
            return if to_host {
                Ok(Some(Operation::SendText(read_text(h)?)))
            } else {
                let _guard = Clipboard::open(h)?;
                plain()?;
                Ok(Some(Operation::ReceiveText(GetClipboardSequenceNumber())))
            };
        }
        let mode = if matches!(id, MOVE_GET | MOVE_SEND) {
            "Move"
        } else {
            "Copy"
        };
        let remote = if to_host {
            String::new()
        } else {
            let Some(name) = super::dialog::prompt(
                h,
                &format!("{mode} · {title}"),
                "Host-granted source filename",
                "",
            )?
            else {
                return Ok(None);
            };
            super::transfer::validate_remote(&name)?;
            name
        };
        let title = wide(&if to_host {
            format!("{mode} · {title} — choose file for host-granted destination")
        } else {
            format!("{mode} · {title} — save {remote} as a new local file")
        });
        let Some(path) = pick_path(h, &title, to_host)? else {
            return Ok(None);
        };
        if matches!(id, MOVE_SEND | MOVE_GET) {
            let consent = format!(
                "Move {} {}? Delete the source only after the destination has been durably verified.",
                path.display(),
                if to_host {
                    format!("to {target}")
                } else {
                    format!("as the local destination for {remote} from {target}")
                }
            );
            if MessageBoxW(
                h,
                wide(&consent).as_ptr(),
                wide("Confirm source deletion").as_ptr(),
                MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION,
            ) != IDYES
            {
                return Ok(None);
            }
            return Ok(Some(if to_host {
                Operation::MoveToHost(path, None)
            } else {
                Operation::MoveFromHost(path, remote)
            }));
        }
        Ok(Some(if to_host {
            Operation::Send(path, None)
        } else {
            Operation::Receive(path, remote)
        }))
    }
}

pub fn pick_path(h: HWND, title: &[u16], open: bool) -> Result<Option<PathBuf>, String> {
    unsafe {
        let mut path = vec![0; 32768];
        let mut ofn: OPENFILENAMEW = std::mem::zeroed();
        ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = h;
        ofn.lpstrTitle = title.as_ptr();
        ofn.lpstrFile = path.as_mut_ptr();
        ofn.nMaxFile = path.len() as u32;
        ofn.Flags =
            OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | OFN_DONTADDTORECENT | OFN_NODEREFERENCELINKS;
        let ok = if open {
            ofn.Flags |= OFN_FILEMUSTEXIST;
            GetOpenFileNameW(&mut ofn)
        } else {
            GetSaveFileNameW(&mut ofn)
        };
        if ok == 0 {
            let code = CommDlgExtendedError();
            return if code == 0 {
                Ok(None)
            } else {
                Err(format!("File picker failed ({code})"))
            };
        }
        let end = path
            .iter()
            .position(|v| *v == 0)
            .ok_or("Incomplete selection")?;
        Ok(Some(PathBuf::from(OsString::from_wide(&path[..end]))))
    }
}
