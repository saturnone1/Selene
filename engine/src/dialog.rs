// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use super::{wide, *};

// Standard dialog units let the dialog manager scale and tab through these controls.
pub fn prompt(
    owner: HWND,
    title: &str,
    label: &str,
    initial: &str,
) -> Result<Option<String>, String> {
    let template = template(
        title,
        238,
        88,
        &[
            (0x82, 101, 8, 7, 222, 24, 0, label),
            (
                0x81,
                102,
                8,
                33,
                222,
                15,
                WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32,
                initial,
            ),
            (
                0x80,
                1,
                124,
                63,
                50,
                17,
                WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
                "OK",
            ),
            (0x80, 2, 180, 63, 50, 17, WS_TABSTOP, "Cancel"),
        ],
    );
    let mut answer = String::new();
    let result = unsafe {
        DialogBoxIndirectParamW(
            GetModuleHandleW(null()),
            template.as_ptr().cast(),
            owner,
            Some(dialog),
            (&mut answer as *mut String) as isize,
        )
    };
    match result {
        1 => Ok(Some(answer)),
        -1 => Err(std::io::Error::last_os_error().to_string()),
        _ => Ok(None),
    }
}

unsafe extern "system" fn dialog(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    unsafe {
        match msg {
            WM_INITDIALOG => {
                SetWindowLongPtrW(h, GWLP_USERDATA, l);
                1
            }
            WM_COMMAND if w as u16 == IDOK as u16 => {
                let mut text = [0u16; 1024];
                let n = GetDlgItemTextW(h, 102, text.as_mut_ptr(), text.len() as i32);
                let answer = GetWindowLongPtrW(h, GWLP_USERDATA) as *mut String;
                *answer = String::from_utf16_lossy(&text[..n as usize]);
                EndDialog(h, 1);
                1
            }
            WM_CLOSE | WM_COMMAND if msg == WM_CLOSE || w as u16 == IDCANCEL as u16 => {
                EndDialog(h, 0);
                1
            }
            _ => 0,
        }
    }
}

pub(super) fn template(
    title: &str,
    width: u16,
    height: u16,
    controls: &[dialog_template::DialogControl<'_>],
) -> Vec<u32> {
    dialog_template::template(
        title,
        width,
        height,
        controls,
        ui_language::rtl(),
        ui_language::label,
    )
}

pub struct Workbench {
    pub panes: Vec<String>,
    pub selected: usize,
    pub browser: bool,
    action: usize,
}

impl Workbench {
    pub fn choose(
        owner: HWND,
        panes: Vec<String>,
        selected: usize,
        browser: bool,
    ) -> Result<Option<(usize, usize)>, String> {
        let combo = WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32;
        let template = template(
            "Connection workbench",
            228,
            112,
            &[
                (0x82, 101, 8, 8, 212, 10, 0, "&Pane"),
                (0x85, 102, 8, 20, 212, 90, combo, ""),
                (0x82, 103, 8, 43, 212, 10, 0, "&Action"),
                (0x85, 104, 8, 55, 212, 145, combo, ""),
                (
                    0x80,
                    1,
                    112,
                    88,
                    52,
                    17,
                    WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
                    "Open",
                ),
                (0x80, 2, 168, 88, 52, 17, WS_TABSTOP, "Cancel"),
            ],
        );
        let mut data = Self {
            panes,
            selected,
            browser,
            action: 0,
        };
        let result = unsafe {
            DialogBoxIndirectParamW(
                GetModuleHandleW(null()),
                template.as_ptr().cast(),
                owner,
                Some(workbench_dialog),
                (&mut data as *mut Self) as isize,
            )
        };
        match result {
            1 => Ok(Some((data.selected, data.action))),
            -1 => Err(std::io::Error::last_os_error().to_string()),
            _ => Ok(None),
        }
    }
}

unsafe extern "system" fn workbench_dialog(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    unsafe {
        match msg {
            WM_INITDIALOG => {
                SetWindowLongPtrW(h, GWLP_USERDATA, l);
                let data = &*(l as *const Workbench);
                for pane in &data.panes {
                    SendDlgItemMessageW(h, 102, CB_ADDSTRING, 0, wide(pane).as_ptr() as isize);
                }
                SendDlgItemMessageW(h, 102, CB_SETCURSEL, data.selected, 0);
                for &(id, label) in super::transfer_ui::WORKBENCH_ACTIONS {
                    if !data.browser && matches!(id, 5218 | 5219) {
                        continue;
                    }
                    let index = SendDlgItemMessageW(
                        h,
                        104,
                        CB_ADDSTRING,
                        0,
                        wide(super::ui_language::command(id, label)).as_ptr() as isize,
                    );
                    if index >= 0 {
                        SendDlgItemMessageW(h, 104, CB_SETITEMDATA, index as usize, id as isize);
                    }
                }
                SendDlgItemMessageW(h, 104, CB_SETCURSEL, 0, 0);
                1
            }
            WM_COMMAND if w as u16 == IDOK as u16 => {
                let selected = SendDlgItemMessageW(h, 102, CB_GETCURSEL, 0, 0);
                let action = SendDlgItemMessageW(h, 104, CB_GETCURSEL, 0, 0);
                if selected >= 0 && action >= 0 {
                    let data = &mut *(GetWindowLongPtrW(h, GWLP_USERDATA) as *mut Workbench);
                    data.selected = selected as usize;
                    data.action =
                        SendDlgItemMessageW(h, 104, CB_GETITEMDATA, action as usize, 0) as usize;
                    EndDialog(h, 1);
                }
                1
            }
            WM_CLOSE | WM_COMMAND if msg == WM_CLOSE || w as u16 == IDCANCEL as u16 => {
                EndDialog(h, 0);
                1
            }
            _ => 0,
        }
    }
}
// The dialog retains bitmap handles until its child windows have been destroyed.
pub(super) struct Covers {
    requests: std::sync::mpsc::Sender<Vec<u32>>,
    results: std::sync::mpsc::Receiver<(u32, PathBuf)>,
    loaded: std::collections::BTreeMap<u32, HBITMAP>,
    page: Vec<u32>,
    displayed: [HBITMAP; 6],
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    token: usize,
}
impl Covers {
    pub(super) fn new(address: std::net::SocketAddr, dir: PathBuf, offline: bool) -> Self {
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
            mpsc,
        };
        use windows_sys::Win32::Graphics::GdiPlus::{GdiplusStartup, GdiplusStartupInput};
        let (requests, rx) = mpsc::channel::<Vec<u32>>();
        let (tx, results) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        std::thread::spawn(move || {
            let mut attempted = std::collections::BTreeSet::new();
            while let Ok(mut ids) = rx.recv() {
                if let Some(newest) = rx.try_iter().last() {
                    ids = newest;
                }
                for id in ids {
                    if stopping.load(Ordering::Acquire) {
                        return;
                    }
                    if attempted.insert(id)
                        && let Ok(path) = control::application_cover(address, &dir, id, offline)
                        && tx.send((id, path)).is_err()
                    {
                        return;
                    }
                }
            }
        });
        let mut token = 0;
        let init = GdiplusStartupInput {
            GdiplusVersion: 1,
            SuppressExternalCodecs: 1,
            ..Default::default()
        };
        unsafe {
            GdiplusStartup(&mut token, &init, null_mut());
        }
        Self {
            requests,
            results,
            loaded: Default::default(),
            page: vec![],
            displayed: [null_mut(); 6],
            stop,
            token,
        }
    }
    fn show(&mut self, h: HWND, ids: Vec<u32>) {
        if ids != self.page {
            let _ = self.requests.send(ids.clone());
            self.page = ids;
        }
        self.paint(h);
    }
    pub(super) fn request(&self, ids: Vec<u32>) {
        let _ = self.requests.send(ids);
    }
    pub(super) fn bitmap(&self, id: u32) -> Option<HBITMAP> {
        self.loaded.get(&id).copied()
    }
    fn paint(&mut self, h: HWND) {
        for cell in 0..6 {
            let image = self
                .page
                .get(cell)
                .and_then(|id| self.loaded.get(id))
                .copied()
                .unwrap_or(null_mut());
            if self.displayed[cell] != image {
                unsafe {
                    let old = SendDlgItemMessageW(
                        h,
                        130 + cell as i32,
                        STM_SETIMAGE,
                        IMAGE_BITMAP as usize,
                        image as isize,
                    ) as HBITMAP;
                    if !old.is_null() && old != self.displayed[cell] {
                        DeleteObject(old);
                    }
                }
                self.displayed[cell] = image;
            }
        }
    }
    pub(super) fn poll(&mut self, h: HWND) -> bool {
        if self.token == 0 {
            return false;
        }
        use windows_sys::Win32::Graphics::GdiPlus::*;
        let mut changed = false;
        for (id, path) in self.results.try_iter() {
            unsafe {
                let mut img = null_mut();
                if GdipLoadImageFromFile(wide(&path.to_string_lossy()).as_ptr(), &mut img) != 0 {
                    continue;
                }
                let (mut w, mut height) = (0, 0);
                GdipGetImageWidth(img, &mut w);
                GdipGetImageHeight(img, &mut height);
                // Fit the image inside the static control without cropping or stretching.
                let ctl = GetDlgItem(h, 130);
                let mut rect = RECT::default();
                if ctl.is_null() {
                    rect.right = 128;
                    rect.bottom = 164;
                } else {
                    GetClientRect(ctl, &mut rect);
                }
                let scale = (rect.right.max(1) as f64 / w.max(1) as f64)
                    .min(rect.bottom.max(1) as f64 / height.max(1) as f64);
                let mut thumb = null_mut();
                if GdipGetImageThumbnail(
                    img,
                    (scale * w as f64).round().max(1.) as u32,
                    (scale * height as f64).round().max(1.) as u32,
                    &mut thumb,
                    0,
                    null_mut(),
                ) == 0
                {
                    let mut bitmap = null_mut();
                    if GdipCreateHBITMAPFromBitmap(thumb.cast(), &mut bitmap, 0xfff0f0f0) == 0 {
                        self.loaded.insert(id, bitmap);
                        changed = true;
                    }
                    GdipDisposeImage(thumb);
                }
                GdipDisposeImage(img);
            }
        }
        if changed {
            self.paint(h);
        }
        changed
    }
}
impl Drop for Covers {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Release);
        unsafe {
            for &bitmap in self.loaded.values() {
                DeleteObject(bitmap);
            }
            if self.token != 0 {
                windows_sys::Win32::Graphics::GdiPlus::GdiplusShutdown(self.token);
            }
        }
    }
}
struct AppGrid<'a> {
    apps: &'a [(u32, String)],
    covers: Covers,
    visible: Vec<usize>,
    hidden: std::collections::BTreeSet<u32>,
    direct: Option<u32>,
    show_hidden: bool,
    page: usize,
    selected: Option<usize>,
}

impl AppGrid<'_> {
    unsafe fn refresh(&mut self, h: HWND) {
        unsafe {
            self.visible = self
                .apps
                .iter()
                .enumerate()
                .filter(|(_, a)| self.show_hidden || !self.hidden.contains(&a.0))
                .map(|(i, _)| i)
                .collect();
            self.page = self.page.min(self.visible.len().saturating_sub(1) / 6);
            let start = self.page * 6;
            if !self
                .visible
                .iter()
                .skip(start)
                .take(6)
                .any(|i| Some(*i) == self.selected)
            {
                self.selected = self.visible.get(start).copied();
            }
            for cell in 0..6 {
                let ctl = GetDlgItem(h, 110 + cell as i32);
                if let Some(&idx) = self.visible.get(start + cell) {
                    let (id, name) = &self.apps[idx];
                    let mut label = name.replace("&", "&&");
                    if self.direct == Some(*id) {
                        label.push_str(ui_language::label(" (default)"));
                    }
                    if self.hidden.contains(id) {
                        label.push_str(ui_language::label(" (hidden)"));
                    }
                    SetWindowTextW(ctl, wide(&label).as_ptr());
                    SendMessageW(ctl, BM_SETCHECK, usize::from(self.selected == Some(idx)), 0);
                    ShowWindow(ctl, SW_SHOW);
                } else {
                    ShowWindow(ctl, SW_HIDE);
                }
            }
            self.covers.show(
                h,
                self.visible
                    .iter()
                    .skip(start)
                    .take(6)
                    .map(|&i| self.apps[i].0)
                    .collect(),
            );
            EnableWindow(GetDlgItem(h, 120), i32::from(start > 0));
            EnableWindow(
                GetDlgItem(h, 121),
                i32::from(start + 6 < self.visible.len()),
            );
            SetWindowTextW(
                GetDlgItem(h, 122),
                wide(ui_language::label(if self.show_hidden {
                    "Exclude hidden"
                } else {
                    "Show hidden"
                }))
                .as_ptr(),
            );
            for id in [1, 123, 124] {
                EnableWindow(GetDlgItem(h, id), i32::from(self.selected.is_some()));
            }
            if let Some(i) = self.selected {
                let id = self.apps[i].0;
                SetWindowTextW(
                    GetDlgItem(h, 123),
                    wide(ui_language::label(if self.hidden.contains(&id) {
                        "Unhide"
                    } else {
                        "Hide"
                    }))
                    .as_ptr(),
                );
                SetWindowTextW(
                    GetDlgItem(h, 124),
                    wide(ui_language::label(if self.direct == Some(id) {
                        "Clear default"
                    } else {
                        "Set default"
                    }))
                    .as_ptr(),
                );
            }
            let count = self.visible.len();
            SetWindowTextW(
                GetDlgItem(h, 101),
                wide(&format!(
                    "{} {} · {} {} / {}",
                    count,
                    ui_language::label("applications"),
                    ui_language::label("page"),
                    self.page + 1,
                    count.div_ceil(6).max(1)
                ))
                .as_ptr(),
            );
        }
    }
}

pub fn applications(
    h: HWND,
    apps: &[(u32, String)],
    prefs: &Value,
    address: std::net::SocketAddr,
    identity: PathBuf,
    offline: bool,
) -> Result<Option<(Option<usize>, Value)>, String> {
    let mut data = AppGrid {
        apps,
        covers: Covers::new(address, identity, offline),
        visible: vec![],
        hidden: prefs["hidden"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| u32::try_from(v.as_u64()?).ok())
            .collect(),
        direct: prefs["direct"].as_u64().and_then(|v| v.try_into().ok()),
        show_hidden: false,
        page: 0,
        selected: None,
    };
    let mut controls = vec![(0x82, 101, 8, 6, 216, 12, 0, "")];
    for i in 0..6 {
        controls.push((
            0x82,
            130 + i,
            8 + 108 * (i % 2),
            23 + 27 * (i / 2),
            23,
            24,
            windows_sys::Win32::System::SystemServices::SS_BITMAP
                | windows_sys::Win32::System::SystemServices::SS_CENTERIMAGE,
            "",
        ));
        controls.push((
            0x80,
            110 + i,
            32 + 108 * (i % 2),
            23 + 27 * (i / 2),
            80,
            24,
            WS_TABSTOP | BS_RADIOBUTTON as u32 | BS_PUSHLIKE as u32 | BS_MULTILINE as u32,
            "",
        ));
    }
    for (id, x, y, w, label) in [
        (120, 8, 107, 52, "Previous"),
        (121, 64, 107, 48, "Next"),
        (122, 116, 107, 104, "Show hidden"),
        (123, 8, 129, 52, "Hide"),
        (124, 64, 129, 72, "Set default"),
        (125, 8, 155, 52, "Apply"),
        (1, 116, 155, 50, "Select"),
        (2, 170, 155, 50, "Cancel"),
    ] {
        controls.push((
            0x80,
            id,
            x,
            y,
            w,
            18,
            WS_TABSTOP | if id == 1 { BS_DEFPUSHBUTTON as u32 } else { 0 },
            label,
        ));
    }
    // Keep both columns and keyboard order on compact workspaces. Coordinates use
    // dialog units while the owner's client width is measured in physical pixels.
    let mut bounds = RECT::default();
    let compact = unsafe {
        GetClientRect(h, &mut bounds) != 0
            && i64::from(bounds.right) * 96 <= 440 * i64::from(GetDpiForWindow(h).max(96))
    };
    let width = if compact {
        for (_, _, x, _, w, _, _, _) in &mut controls {
            let right = (*x + *w) * 202 / 228;
            *x = *x * 202 / 228;
            *w = right - *x;
        }
        202
    } else {
        228
    };
    let tmpl = template("Applications", width, 180, &controls);
    let result = unsafe {
        DialogBoxIndirectParamW(
            GetModuleHandleW(null()),
            tmpl.as_ptr().cast(),
            h,
            Some(app_grid_dialog),
            (&mut data as *mut AppGrid) as isize,
        )
    };
    match result {
        1 | 125 => Ok(Some((
            if result == 1 { data.selected } else { None },
            serde_json::json!({"hidden":data.hidden,"direct":data.direct}),
        ))),
        -1 => Err(std::io::Error::last_os_error().to_string()),
        _ => Ok(None),
    }
}
unsafe extern "system" fn app_grid_dialog(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    unsafe {
        if msg == WM_INITDIALOG {
            SetWindowLongPtrW(h, GWLP_USERDATA, l);
            (&mut *(l as *mut AppGrid)).refresh(h);
            SetTimer(h, 751, 100, None);
            return 1;
        }
        if msg == WM_TIMER && w == 751 {
            (&mut *(GetWindowLongPtrW(h, GWLP_USERDATA) as *mut AppGrid))
                .covers
                .poll(h);
            return 1;
        }
        if msg == WM_DESTROY {
            let data = GetWindowLongPtrW(h, GWLP_USERDATA) as *mut AppGrid;
            if !data.is_null() {
                (*data).covers.page.clear();
                (*data).covers.paint(h);
            }
            return 0;
        }
        if msg == WM_CLOSE {
            EndDialog(h, 0);
            return 1;
        }
        if msg != WM_COMMAND || w >> 16 != 0 {
            return 0;
        }
        let data = &mut *(GetWindowLongPtrW(h, GWLP_USERDATA) as *mut AppGrid);
        match w as u16 {
            110..=115 => data.selected = data.visible.get(data.page * 6 + w - 110).copied(),
            120 => data.page = data.page.saturating_sub(1),
            121 => data.page += 1,
            122 => data.show_hidden = !data.show_hidden,
            123 => {
                if let Some(idx) = data.selected {
                    let id = data.apps[idx].0;
                    if !data.hidden.remove(&id) {
                        data.hidden.insert(id);
                    }
                }
            }
            124 => {
                if let Some(idx) = data.selected {
                    let id = data.apps[idx].0;
                    data.direct = if data.direct == Some(id) {
                        None
                    } else {
                        Some(id)
                    };
                }
            }
            1 | 2 | 125 => {
                EndDialog(h, w as isize);
                return 1;
            }
            _ => return 0,
        }
        data.refresh(h);
        1
    }
}
