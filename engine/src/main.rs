// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#![windows_subsystem = "windows"]
#[path = "appearance.rs"]
mod appearance;
#[path = "dialog.rs"]
mod dialog;
#[path = "iced_surface.rs"]
mod iced_surface;
#[path = "library.rs"]
mod library;
#[path = "studio.rs"]
mod studio;
#[path = "presence.rs"]
mod presence;
#[path = "raw_mouse.rs"]
mod raw_mouse;
#[path = "settings_ui.rs"]
mod settings_ui;
#[path = "sidebar.rs"]
mod sidebar;
#[path = "system_keys.rs"]
mod system_keys;
#[path = "transfer.rs"]
mod transfer;
#[path = "transfer_ui.rs"]
mod transfer_ui;
#[path = "ui_language.rs"]
mod ui_language;
use moonlight_workspace::{session::Supervisor, *};
use serde_json::Value;
use std::{
    cell::RefCell,
    mem::zeroed,
    path::PathBuf,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BrowserApi {
    open: unsafe extern "C" fn(
        HWND,
        *const std::ffi::c_char,
        *const std::ffi::c_char,
        i32,
        i32,
        i32,
        i32,
    ) -> *mut std::ffi::c_void,
    resize: unsafe extern "C" fn(*mut std::ffi::c_void, i32, i32, i32, i32),
    focus: unsafe extern "C" fn(*mut std::ffi::c_void, i32),
    close: unsafe extern "C" fn(*mut std::ffi::c_void),
    pump: unsafe extern "C" fn(),
}
pub type OpenProfile = unsafe extern "C" fn(
    HWND,
    *const std::ffi::c_char,
    *const std::ffi::c_char,
    i32,
    i32,
    i32,
    i32,
    *const std::ffi::c_char,
    *const std::ffi::c_char,
) -> *mut std::ffi::c_void;
#[repr(C)]
pub struct BrowserApiV2 {
    pub size: u32,
    pub version: u32,
    pub v1: BrowserApi,
    pub open_profile: OpenProfile,
}
struct BrowserPane {
    api: BrowserApi,
    handle: *mut std::ffi::c_void,
    target: Value,
    rect: (i32, i32, i32, i32),
    focus: bool,
}
impl Drop for BrowserPane {
    fn drop(&mut self) {
        unsafe { (self.api.close)(self.handle) }
    }
}
struct App {
    studio: studio::Studio,
    embedded: bool,
    transfer: Option<transfer::Job>,
    last_browser_focus: Option<String>,
    lookup: Option<std::sync::mpsc::Receiver<Lookup>>,
    lan_lookup:
        Option<std::sync::mpsc::Receiver<Result<Vec<(String, std::net::SocketAddr)>, String>>>,
    found_hosts: Vec<(String, std::net::SocketAddr)>,
    panels: [bool;2],
    view: workspace_view::Motion,
    hidden_menu: Option<HMENU>,
    keep_awake: bool,
    menu_requests: u64,
    content_presses: u64,
    checking_hosts: std::collections::HashSet<std::net::SocketAddr>,
    host_states: std::collections::HashMap<std::net::SocketAddr, bool>,
    host_names: std::collections::HashMap<std::net::SocketAddr, (String, String)>,
    running_apps: std::collections::HashMap<std::net::SocketAddr, u32>,
    status_updates:
        Option<std::sync::mpsc::Receiver<(std::net::SocketAddr, Option<(String, String, u32)>)>>,
    last_scan: Option<std::time::Instant>,
    background_discovery: bool,
    decoder_probe: Option<playback::HardwareProbe>,
    decoder_status: String,
    decoder_probe_state: &'static str,
    host_report: Option<std::sync::mpsc::Receiver<(String, Result<String, String>)>>,
    pending_pair: Option<control::PairJob>,
    relative_mouse: Option<raw_mouse::Capture>,
    system_capture: Option<system_keys::Capture>,
    controllers: gamepad::Router,
    presence: presence::Presence,
    touchpad: touchpad::Pad,
    captured_keys: std::collections::BTreeSet<u16>,
    one_chord: bool,
    hover_target: Option<String>,
    capture_input: Option<(String, std::sync::Arc<playback::Surface>)>,
    fullscreen: Option<(isize, RECT)>,
    browsers: std::collections::HashMap<String, BrowserPane>,
    browser_api: Option<BrowserApi>,
    web_version: bool,
    trusted_profile: bool,
    open_profile: Option<OpenProfile>,
    doc: Value,
    saved: Value,
    active: String,
    path: PathBuf,
    msg: String,
    sessions: Supervisor,
    apply_after_stop: std::collections::BTreeSet<String>,
    retry_at: std::collections::HashMap<String, std::time::Instant>,
    retiring: Vec<playback::Player>,
    streams: std::collections::HashMap<String, playback::Player>,
    identity: PathBuf,
    live_keys: std::collections::HashMap<String, Value>,
    presenter: presentation::Presenter,
    drag: Option<(usize, i32, Scene)>,
    pane_drag: Option<(String, i32, i32)>,
    ime: bool,
}
thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
fn geometry(h: HWND, a: &App) -> Scene { grid_geometry(h,a,true) }
fn grid_geometry(h: HWND, a: &App, inset:bool) -> Scene {
    if a.studio.enabled {return studio::grid(h,a,inset)}
    unsafe {
        let mut r = zeroed();
        GetClientRect(h, &mut r);
        let dpi = GetDpiForWindow(h).max(96) as i32;
        let top = (if a.hidden_menu.is_some() {
            0
        } else if r.right < 640 * dpi / 96 {
            110
        } else {
            60
        }) * dpi
            / 96;
        let (left,right) = sidebar::visible_margins(r.right,r.bottom,dpi,
            a.fullscreen.is_some() || a.hidden_menu.is_some(),a.panels);
        let gutter = if a.hidden_menu.is_none() && a.fullscreen.is_none() {
            8 * dpi / 96
        } else {
            0
        };
        let mut grid = a.view.scene(
            &a.doc,
            Rect {
                x: (if ui_language::rtl() { right } else { left }) + gutter,
                y: top,
                w: (r.right - left - right - 2 * gutter).max(0),
                h: (r.bottom - top - if gutter > 0 { (if a.msg.is_empty() || matches!(a.msg.as_str(),"PC를 선택하거나 추가하세요."|"Select or add a PC.") {8}else{33}) * dpi / 96 } else { 0 }).max(0),
            },
            (36 * dpi / 96).max(1),
        );
        if inset && (gutter > 0 || (a.embedded && a.view.moving())) {
            for (_,r) in &mut grid.panes {
                r.x += 3;
                r.w = (r.w-6).max(0);
                r.h = (r.h-3).max(0);
            }
        }
        grid
    }
}
// The control stays inside the existing title strip and outside the video transform.
fn input_control(h: HWND, r: Rect) -> Rect {
    let scale = |n: i32| n * unsafe { GetDpiForWindow(h) } as i32 / 96;
    let w = scale(if r.w >= scale(380) { 116 } else { 82 }).min((r.w - scale(18)).max(0));
    Rect { x: r.x + r.w - w - scale(5), y: r.y + scale(6), w,
           h: scale(26).min((r.h - scale(9)).max(0)) }
}
fn content_rect(h: HWND, r: Rect) -> Rect {
    let inset = (36 * unsafe { GetDpiForWindow(h) } as i32 / 96).min(r.h.max(0));
    Rect {
        y: r.y + inset,
        h: r.h - inset,
        ..r
    }
}
fn browser_focus(h: HWND, a: &App) -> Option<String> {
    unsafe {
        let focus = GetFocus();
        if IsChild(h, focus) == 0 {
            return None;
        }
        let mut rect = zeroed();
        if GetWindowRect(focus, &mut rect) == 0 {
            return None;
        }
        let mut point = POINT {
            x: (rect.left + rect.right) / 2,
            y: (rect.top + rect.bottom) / 2,
        };
        ScreenToClient(h, &mut point);
        a.browsers
            .iter()
            .find(|(_, b)| {
                let (x, y, w, height) = b.rect;
                Rect { x, y, w, h: height }.contains(point.x, point.y)
            })
            .map(|(id, _)| id.clone())
    }
}
fn picture_rect(slot: Rect, surface: &playback::Surface) -> Rect {
    let s = &surface.settings;
    video_fit(slot, s.width, s.height, &s.fit)
}
/// The part of the picture that is on screen and accepts the pointer.
fn visible_rect(slot: Rect, surface: &playback::Surface) -> Rect {
    let area = video_area(slot);
    let full = picture_rect(slot, surface);
    let (x0, y0) = (full.x.max(area.x), full.y.max(area.y));
    let (x1, y1) = ((full.x + full.w).min(area.x + area.w), (full.y + full.h).min(area.y + area.h));
    Rect { x: x0, y: y0, w: (x1 - x0).max(0), h: (y1 - y0).max(0) }
}
unsafe fn draw_stream(dc: HDC, r: Rect, rect: &mut RECT, player: &playback::Player, warn: bool, window_paint: bool) {
    unsafe {
        if !player.surface.disconnected()
            && let Some((image, sequence)) = {
                let picture = player.surface.picture.lock().unwrap();
                picture.as_ref().map(|p| (p.clone(), player.surface.presented.load(std::sync::atomic::Ordering::Relaxed)))
            }
        {
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = player.surface.settings.width;
            info.bmiHeader.biHeight = -player.surface.settings.height;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let dst = picture_rect(r, &player.surface);
            if dst.w == 0 || dst.h == 0 { return; }
            let save = SaveDC(dc);
            let area = video_area(r);
            IntersectClipRect(dc, area.x, area.y, area.x + area.w, area.y + area.h);
            let brush = GetStockObject(BLACK_BRUSH) as HBRUSH;
            for band in [
                RECT {left:r.x, top:r.y, right:r.x+r.w, bottom:dst.y},
                RECT {left:r.x, top:dst.y+dst.h, right:r.x+r.w, bottom:r.y+r.h},
                RECT {left:r.x, top:dst.y, right:dst.x, bottom:dst.y+dst.h},
                RECT {left:dst.x+dst.w, top:dst.y, right:r.x+r.w, bottom:dst.y+dst.h},
            ] {
                if band.right > band.left && band.bottom > band.top { FillRect(dc, &band, brush); }
            }
            // HALFTONE averages when shrinking but costs 8-16 ms per 1080p frame on this
            // thread; nearest-neighbour is ~0.4 ms. Average only
            // when the picture is really shrunk, so 1:1 and upscaled frames stay cheap.
            let settings = &player.surface.settings;
            let shrink = settings.width * 100 > dst.w * 115 || settings.height * 100 > dst.h * 115;
            SetStretchBltMode(dc, if shrink { HALFTONE } else { COLORONCOLOR } as i32);
            SetBrushOrgEx(dc, 0, 0, std::ptr::null_mut());
            let lines = StretchDIBits(
                dc,
                dst.x, dst.y, dst.w, dst.h,
                0,
                0,
                player.surface.settings.width,
                player.surface.settings.height,
                image.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            RestoreDC(dc, save);
            if lines > 0 {
                if window_paint {
                    player.surface.window_painted.store(true, std::sync::atomic::Ordering::Release);
                }
                player.surface.mark(if window_paint { 4 } else { 5 });
                if let Some((start, trace)) = &player.surface.frame_trace {
                    let mut rows = trace.lock().unwrap();
                    if rows.len() < 65536 {
                        rows.push((start.elapsed().as_micros() as u64, sequence));
                    }
                }
                player
                    .surface
                    .paints
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
        if player.surface.settings.overlay {
            let text = wide(&format!(
                "{}×{} · {} FPS requested · {} frames decoded",
                player.surface.settings.width,
                player.surface.settings.height,
                player.surface.settings.fps,
                player
                    .surface
                    .presented
                    .load(std::sync::atomic::Ordering::Relaxed)
            ));
            DrawTextW(
                dc,
                text.as_ptr(),
                -1,
                rect,
                DT_TOP | DT_LEFT | DT_NOPREFIX | DT_SINGLELINE,
            );
        }
        let recoveries = player
            .surface
            .recovery_requests
            .load(std::sync::atomic::Ordering::Relaxed);
        if warn
            && recoveries > 0
            && player
                .surface
                .last_recovery
                .lock()
                .unwrap()
                .is_some_and(|time| time.elapsed() < std::time::Duration::from_secs(3))
        {
            player
                .surface
                .warning_paints
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let message = wide(&format!("Video recovery requests: {recoveries}"));
            DrawTextW(
                dc,
                message.as_ptr(),
                -1,
                rect,
                DT_BOTTOM | DT_LEFT | DT_NOPREFIX | DT_SINGLELINE,
            );
        }
        let status = player.surface.status.lock().unwrap().clone();
        if !status.is_empty() {
            let message = wide(&status);
            DrawTextW(
                dc,
                message.as_ptr(),
                -1,
                rect,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
            );
        }
    }
}
unsafe fn draw_workspace(h: HWND, dc: HDC, window_paint: bool) {
    unsafe {
        let mut client = zeroed();
        GetClientRect(h, &mut client);

        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, appearance::color(3));
        let old_font = SelectObject(dc, appearance::font());
        APP.with_borrow(|state| {
            let Some(a) = state else { return };
            if a.studio.enabled {studio::draw(h,dc,a,window_paint);return;}
            let dpi = GetDpiForWindow(h).max(96) as i32;
            let scale = |n: i32| n * dpi / 96;
            let narrow = client.right < scale(640);
            let managed = a.hidden_menu.is_none() && a.fullscreen.is_none();
            let text = |r: RECT, word: &str, color: usize, flags: u32| {
                let mut r = r;
                SetTextColor(dc, appearance::color(color));
                DrawTextW(
                    dc,
                    wide(word).as_ptr(),
                    -1,
                    &mut r,
                    flags | DT_NOPREFIX | DT_END_ELLIPSIS,
                );
            };
            let fill = |r: RECT, color: usize| {
                let b = CreateSolidBrush(appearance::color(color));
                FillRect(dc, &r, b);
                DeleteObject(b);
            };
            let ids = leaves(&a.doc["layout"]);
            let grid=geometry(h,a);
            // Never erase a live image while painting the chrome around it.
            let saved=SaveDC(dc);
            if saved!=0 {
                for (id,r) in &grid.panes {
                    let area=content_rect(h,*r);
                    if area.h>0 && r.w>=scale(36) && a.streams.get(id).is_some_and(|p| !p.surface.disconnected() && p.surface.presented.load(std::sync::atomic::Ordering::Relaxed)>0) {
                        ExcludeClipRect(dc, area.x,area.y,area.x+area.w,area.y+area.h);
                    }
                }
            }
            fill(client,if managed || a.embedded {5}else{0});
            if saved!=0 { RestoreDC(dc,saved); }
            if managed {
                let (left,_)=sidebar::visible_margins(client.right,client.bottom,dpi,false,a.panels);
                if left>0 {
                    let x=if ui_language::rtl(){client.right-left}else{0};
                    let panel=RECT{left:x+scale(8),right:x+left+scale(2),top:scale(if narrow{110}else{60}),bottom:client.bottom-scale(33)};
                    library::rounded(dc,panel,appearance::color(0),appearance::color(0),scale(6),1);
                }
                let bar = scale(if narrow { 100 } else { 52 });
                let foot = client.bottom - scale(33);

                fill(RECT {left:scale(8),right:client.right-scale(8),top:bar,bottom:bar+1},6);
                let old = SelectObject(dc, appearance::heading());
                text(RECT {left:scale(8),top:0,right:scale(117),bottom:if narrow {scale(32)} else {bar}},
                    "Selene",3,DT_SINGLELINE|DT_VCENTER);
                SelectObject(dc,old);
                if !narrow {
                    let ko=ui_language::korean();
                    appearance::navigation(dc,RECT{left:scale(230),right:scale(336),top:scale(10),bottom:scale(44)},true,true,if ko {"작업대"}else{"Workspace"},false);
                    if client.right>=scale(1050){
                        let addr=stream_address(a,&a.active).ok().map(|p|p.to_string()).unwrap_or_default();
                        let name=a.doc["registeredHosts"][&addr]["name"].as_str().unwrap_or(&addr);
                        let ordinal=ids.iter().position(|i|*i==a.active).unwrap_or(0)+1;
                        text(RECT{left:scale(558),top:0,right:client.right-scale(288),bottom:bar},&format!("{ordinal:02}    {name}"),3,DT_SINGLELINE|DT_VCENTER);
                    }
                }
                if !a.msg.is_empty() && !matches!(a.msg.as_str(),"PC를 선택하거나 추가하세요."|"Select or add a PC.") {
                    let old=SelectObject(dc,appearance::small());
                    text(RECT{left:scale(8),top:foot,right:client.right-scale(8),bottom:client.bottom},&a.msg,3,DT_SINGLELINE|DT_VCENTER);
                    SelectObject(dc,old);
                }
            }
            for (id, r) in grid.panes {
                if r.w < scale(36) || r.h < scale(36) {
                    continue;
                }
                let bounds = RECT { left:r.x, top:r.y, right:r.x+r.w, bottom:r.y+r.h };
                if RectVisible(dc, &bounds) == 0 {
                    continue;
                }
                let selected = id == a.active;
                let mut rect = RECT {
                    left: r.x + 2,
                    top: r.y + 2,
                    right: r.x + r.w - 2,
                    bottom: r.y + r.h - 2,
                };
                let outer = rect;
                let mut title=RECT{left:r.x-1,right:r.x+r.w+1,top:r.y+2,bottom:(r.y+scale(36)).min(r.y+r.h)};
                if title.bottom<=title.top {continue;}
                let sending=a.capture_input.as_ref().is_some_and(|p|p.0==id);
                let bg=library::rgb(if sending {0x075f68}else if selected {0x173f49}else{0x172531});
                library::rounded(dc,title,bg,bg,0,1);
                if selected {
                    let progress=0.18+0.82*a.view.input_level();
                    let strip=RECT{left:title.left,top:title.bottom-scale(3),right:title.left+((title.right-title.left) as f32*progress) as i32,bottom:title.bottom};
                    let mint=CreateSolidBrush(library::rgb(0x67ebd7));
                    FillRect(dc,&strip,mint);
                    DeleteObject(mint);
                }
                let pane = a.doc["panes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["id"] == id)
                    .unwrap();
                let ordinal = ids.iter().position(|p| p == &id).unwrap_or(0) + 1;
                let remote = a.capture_input.as_ref().is_some_and(|(key, _)| key == &id);
                let failed = a.streams.get(&id).is_some_and(|p| p.finished());
                let stream = a.streams.get(&id);
                let ready = stream.is_some_and(|p| p.surface.presented.load(std::sync::atomic::Ordering::Acquire)>0);
                let mode = match (remote, selected, ui_language::korean()) {
                    (_, true, true) if failed => "선택 · 끊김 · F8 재연결",
                    (_, true, false) if failed => "Selected · F8 retry",
                    (_, _, true) if failed => "끊김 · F8 재연결",
                    (_, _, false) if failed => "Offline · F8 retry",
                    (true, _, true) => "▶ 입력 중",
                    (true, _, false) => "Input",
                    (_, _, ko) if stream.is_some_and(|p| !p.surface.interactive()) => if ko {"연결 중"} else {"Connecting"},
                    (_, _, ko) if stream.is_some() && !ready => if ko {"첫 영상 대기"} else {"Waiting for video"},
                    (_, _, ko) if stream.is_some_and(|p| !p.surface.window_painted.load(std::sync::atomic::Ordering::Acquire)) => if ko {"표시 준비 중"} else {"Preparing display"},
                    (_, true, true) if a.streams.get(&id).is_some_and(|p| p.surface.interactive()) => "선택 · 보기",
                    (_, true, _) => ui_language::label("Selected"),
                    (_, _, true) => "보기",
                    _ => "View",
                };
                let target = pane["target"]["host"].as_str().or(pane["host"].as_str());
                let display = pane["name"]
                    .as_str()
                    .filter(|n| !n.is_empty())
                    .or_else(|| target.and_then(|addr| a.doc["registeredHosts"][addr]["name"].as_str()).filter(|s| !s.is_empty()))
                    .or(target)
                    .unwrap_or(ui_language::label("No host assigned"));
                if (!a.embedded || a.view.moving()) && selected && stream.is_some_and(|p|p.surface.interactive()) {
                    let b = input_control(h, r);
                    let action = RECT { left:b.x, top:b.y, right:b.x+b.w, bottom:b.y+b.h };
                    title.right = b.x - scale(4);
                    let bg = library::rgb(if remote {0x67ebd7}else{0x2a5860});
                    library::rounded(dc, action, bg, bg, scale(4), 1);
                    SetTextColor(dc, appearance::color(4));
                    let label = match (ui_language::korean(),remote,b.w>=scale(110)) {
                        (true,true,true) => "입력 해제",
                        (true,false,true) => "입력 시작",
                        (true,true,_) => "입력 해제",
                        (true,false,_) => "입력 시작",
                        (_,true,_) => "Release",
                        _ => "Input  F9"
                    };
                    let old=SelectObject(dc,appearance::small());
                    let mut action=action;
                    SetTextColor(dc,library::rgb(if remote {0x0b2e32}else{0xffffff}));
                    DrawTextW(dc,wide(label).as_ptr(),-1,&mut action,DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    SelectObject(dc,old);
                    SetTextColor(dc,appearance::color(3));
                }
                title.left += scale(12);
                title.right -= scale(10);
                let state=if selected && stream.is_some_and(|p|p.surface.interactive()){
                    match (remote,ui_language::korean()) {
                        (true,true)=>"   ◆  입력 중",(true,false)=>"   ◆  Input",
                        (false,true)=>"   ◉  선택",(false,false)=>"   ◉  Selected"
                    }
                }else if stream.is_some_and(|p|p.surface.interactive()) {""}else{mode};
                let label=format!("{ordinal:02}    {display}    {state}");
                SetTextColor(dc,library::rgb(0xf2f7fb));
                DrawTextW(dc,wide(&label).as_ptr(),-1,&mut title,DT_VCENTER|DT_SINGLELINE|DT_END_ELLIPSIS|DT_NOPREFIX);
                SetTextColor(dc,appearance::color(3));
                let r = content_rect(h, r);
                rect = outer;
                InflateRect(&mut rect, -scale(5), -scale(5));
                rect.top = r.y;
                if let Some(player) = a.streams.get(&id) {
                    draw_stream(
                        dc,
                        r,
                        &mut rect,
                        player,
                        a.doc["connectionWarnings"] != false,
                        window_paint,
                    );
                    continue;
                }
                if r.w > 175 && r.h > 85 && kind(pane) == "stream" {
                    let key = connection_key(&a.doc, pane);
                    let opt = stream_settings::StreamSettings::from_options(&key[5]);
                    let mut foot = rect;
                    foot.left += 9;
                    foot.right -= 6;
                    foot.top = (foot.bottom - 26).max(foot.top);
                    let t = wide(&format!(
                        "{}×{} · {} FPS · {} Mbps",
                        opt.width,
                        opt.height,
                        opt.fps,
                        opt.bitrate / 1000
                    ));
                    DrawTextW(
                        dc,
                        t.as_ptr(),
                        -1,
                        &mut foot,
                        DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );
                }
                let label = wide(
                    &if kind(pane) == "stream" && stream_address(a, &id).is_err() {
                        if ui_language::korean() { "F3  PC 선택".to_owned() }
                        else { "F3  Choose PC".to_owned() }
                    } else {
                        format!(
                            "{} · {state}",
                            pane["target"]["host"]
                                .as_str()
                                .or(pane["host"].as_str())
                                .unwrap_or(kind(pane))
                        )
                    },
                );
                DrawTextW(
                    dc,
                    label.as_ptr(),
                    -1,
                    &mut rect,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
                );
            }
        });
        SelectObject(dc, old_font);
    }
}
fn stream_address(a: &App, id: &str) -> Result<std::net::SocketAddr, String> {
    let p = a.doc["panes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == id)
        .ok_or("pane missing")?;
    if kind(p) != "stream" {
        return Err("Select a stream pane".into());
    }
    let host = p["target"]["host"]
        .as_str()
        .or(p["host"].as_str())
        .ok_or("No stream host configured")?;
    parse_address(host, 47989)
}
fn resolve_entered_address(host: &str, default_port: u16) -> Result<std::net::SocketAddr, String> {
    use std::net::ToSocketAddrs;
    if let Ok(addr) = parse_address(host, default_port) {
        return Ok(addr);
    }
    let value = host.trim();
    let (name, port) = match value.rsplit_once(':') {
        Some((name, port)) => (name, port.parse::<u16>().map_err(|_| "Invalid host port")?),
        None => (value, default_port),
    };
    if port == 0
        || name.is_empty()
        || name.len() > 253
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return Err("Enter a host name or IP address and an optional port".into());
    }
    let mut addresses = (name, port)
        .to_socket_addrs()
        .map_err(|e| format!("Could not resolve host name: {e}"))?
        .filter(|a| !a.ip().is_multicast() && !a.ip().is_unspecified())
        .collect::<Vec<_>>();
    addresses.sort_by_key(|a| a.is_ipv6());
    addresses
        .first()
        .copied()
        .ok_or_else(|| "Host name has no usable address".into())
}
fn parse_address(host: &str, default_port: u16) -> Result<std::net::SocketAddr, String> {
    let address: std::net::SocketAddr = host
        .trim()
        .parse()
        .or_else(|_| {
            host.trim()
                .parse::<std::net::IpAddr>()
                .map(|ip| std::net::SocketAddr::new(ip, default_port))
        })
        .map_err(|_| "Expected IP or IP:port")?;
    if address.port() == 0 || address.ip().is_unspecified() || address.ip().is_multicast() {
        return Err("Enter a host IP and a nonzero port".into());
    }
    Ok(address)
}
fn disconnect_stream(a: &mut App, id: &str) {
    a.apply_after_stop.remove(id);
    a.retry_at.remove(id);
    if a.capture_input
        .as_ref()
        .is_some_and(|(captured, _)| captured == id)
    {
        release_input(a);
    }
    if let Some(player) = a.streams.remove(id) {
        player.stop();
        a.retiring.push(player);
    }
    a.sessions.stop(id);
    a.live_keys.remove(id);
}

fn user_disconnect(a: &mut App, id: &str) {
    if a.doc["quitAppAfter"] == true
        && let Some(player) = a.streams.get(id)
        && player
            .surface
            .launched_app
            .load(std::sync::atomic::Ordering::Acquire)
            != 0
        && !player.finished()
        && !a
            .streams
            .iter()
            .any(|(other, p)| other != id && p.address == player.address && !p.finished())
    {
        player
            .surface
            .quit_requested
            .store(true, std::sync::atomic::Ordering::Release);
    }
    disconnect_stream(a, id);
}
fn connect_stream(a: &mut App, id: &str) -> Result<(), String> {
    let address = stream_address(a, id)?;
    if a.retiring.iter().any(|p| {
        p.address == address
            && !p.finished()
            && p.surface
                .quit_requested
                .load(std::sync::atomic::Ordering::Acquire)
    }) {
        return Err("Waiting for the host to finish the previous quit request.".into());
    }
    let p = a.doc["panes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == id)
        .ok_or("pane missing")?;
    if p["chooseApplication"] == true {
        return Err("Select an application on this host before connecting.".into());
    }
    let app = p["target"]["app"]
        .as_str()
        .or(p["app"].as_str())
        .unwrap_or("Desktop").to_owned();
    let options = connection_key(&a.doc, p);
    if options[5]["hdr"] == true || options[5]["hdr"] == "true" {
        return Err(ui_language::label("HDR requested but unavailable — choose SDR").to_string());
    }
    // A failed player stays visible with its error until this pane is retried.
    if a.streams.get(id).is_some_and(|p| p.finished()) {
        disconnect_stream(a, id);
    } else if a.streams.contains_key(id) {
        return Err("Disconnect this pane before reconnecting".into());
    }
    a.streams.insert(
        id.into(),
        playback::Player::start(
            id.into(),
            address,
            a.identity.clone(),
            app,
            options,
            a.doc["detectBlockedConnections"] != false,
        ),
    );
    Ok(())
}
fn save_workspace(a: &mut App) -> Result<(), String> {
    a.doc["activePane"] = a.active.clone().into();
    save_current(a)?;
    a.saved = a.doc.clone();
    a.msg = format!(
        "Saved {}",
        a.path.file_name().unwrap_or_default().to_string_lossy()
    );
    Ok(())
}
fn save_current(a: &mut App) -> Result<(), String> {
    if a.web_version {
        web_profile::save(&a.path, &a.doc)?;
    } else if a.doc["panes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| kind(p) == "web")
    {
        web_profile::promote(&a.path, &a.doc)?;
        a.web_version = true;
    } else {
        save(&a.path, &a.doc)?;
    }
    Ok(())
}
fn sync_browsers(h: HWND, a: &mut App) {
    let Some(api) = a.browser_api else { return };
    let focused = browser_focus(h, a);
    if focused != a.last_browser_focus
        && let Some(id) = &focused
    {
        release_input(a);
        a.active = id.clone();
        a.content_presses = a.content_presses.wrapping_add(1);
    }
    a.last_browser_focus = focused;
    let panes = geometry(h, a).panes;
    a.browsers.retain(|id, b| {
        panes.iter().any(|(visible, _)| id == visible)
            && a.doc["panes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["id"] == id.as_str() && p["target"] == b.target)
    });
    for (id, r) in panes {
        let Some(p) = a.doc["panes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == id && kind(p) == "web")
        else {
            continue;
        };
        let Some(url) = p["target"]["url"].as_str() else {
            continue;
        };
        let r = content_rect(h, r);
        let bounds = (r.x, r.y, r.w.max(1), r.h.max(1));
        let focused = a.active == id;
        if let Some(b) = a.browsers.get_mut(&id) {
            if b.rect != bounds {
                unsafe {
                    (api.resize)(b.handle, bounds.0, bounds.1, bounds.2, bounds.3);
                }
                b.rect = bounds;
            }
            if b.focus != focused {
                unsafe { (api.focus)(b.handle, i32::from(focused)) };
                b.focus = focused;
            }
        } else if let (Ok(name), Ok(target)) = (
            std::ffi::CString::new(id.as_str()),
            std::ffi::CString::new(url),
        ) {
            let handle = unsafe {
                if let Some(open) = a.open_profile {
                    let storage = |key: &str| {
                        p["target"][key]
                            .as_str()
                            .filter(|s| {
                                !s.is_empty()
                                    && s.len() <= 128
                                    && !s.chars().all(|c| c == '.')
                                    && !s
                                        .chars()
                                        .any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'))
                            })
                            .and_then(|s| std::ffi::CString::new(s).ok())
                    };
                    let pair = if a.trusted_profile {
                        storage("profileRef").zip(storage("trustZone"))
                    } else {
                        None
                    };
                    let (profile, zone) = pair
                        .as_ref()
                        .map_or((null(), null()), |(p, z)| (p.as_ptr(), z.as_ptr()));
                    open(
                        h,
                        name.as_ptr(),
                        target.as_ptr(),
                        bounds.0,
                        bounds.1,
                        bounds.2,
                        bounds.3,
                        profile,
                        zone,
                    )
                } else {
                    (api.open)(
                        h,
                        name.as_ptr(),
                        target.as_ptr(),
                        bounds.0,
                        bounds.1,
                        bounds.2,
                        bounds.3,
                    )
                }
            };
            if !handle.is_null() {
                a.browsers.insert(
                    id,
                    BrowserPane {
                        api,
                        handle,
                        target: p["target"].clone(),
                        rect: bounds,
                        focus: focused,
                    },
                );
            }
        }
    }
}
fn reconcile(a: &mut App) {
    a.view.temporary = None;
    let visible = leaves(&a.doc["layout"]);
    let keep = a.doc["presetKeepConnections"] != false;
    let retired: Vec<String> = a
        .streams
        .iter()
        .filter_map(|(id, player)| {
            let matches = a.doc["panes"]
                .as_array()?
                .iter()
                .find(|p| p["id"] == id.as_str())
                .is_some_and(|p| connection_key(&a.doc, p) == player.config);
            (!matches || (!visible.contains(id) && !keep)).then(|| id.clone())
        })
        .collect();
    for id in retired {
        disconnect_stream(a, &id);
    }
    a.live_keys.retain(|id, key| {
        let wanted = if visible.contains(id) {
            a.doc["panes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == id.as_str())
                .is_some_and(|p| connection_key(&a.doc, p) == *key)
        } else {
            keep
        };
        if !wanted {
            a.sessions.stop(id)
        }
        wanted
    });
    a.sessions.reconcile(&visible, keep);
}
fn resolve_edits(h: HWND) -> bool {
    let dirty = APP.with_borrow(|s| s.as_ref().is_some_and(|a| a.saved != a.doc));
    if !dirty {
        return true;
    }
    let choice = unsafe {
        MessageBoxW(
            h,
            wide(ui_language::label(
                "Save workspace edits? Yes saves, No discards, Cancel keeps editing.",
            ))
            .as_ptr(),
            wide("Selene").as_ptr(),
            ui_language::message_style(MB_YESNOCANCEL | MB_ICONQUESTION),
        )
    };
    APP.with_borrow_mut(|s| {
        let a = s.as_mut().unwrap();
        match choice {
            IDYES => match save_current(a) {
                Ok(()) => {
                    a.saved = a.doc.clone();
                    true
                }
                Err(e) => {
                    a.msg = e;
                    false
                }
            },
            IDNO => {
                a.doc = a.saved.clone();
                reconcile(a);
                let ids = leaves(&a.doc["layout"]);
                if !ids.contains(&a.active) {
                    a.active = ids[0].clone()
                }
                true
            }
            _ => false,
        }
    })
}
// CEF may dispatch workspace messages inside its own message loop. Preserve
// their order and let the workspace loop perform its usual focus checks,
// input routing and frame_pending reset before it fetches newer events.
thread_local! {
    static PUMP_MESSAGES: RefCell<Option<std::collections::VecDeque<MSG>>> = const { RefCell::new(None) };
}

unsafe extern "system" fn wnd(h: HWND, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        if (matches!(m, WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN
            | WM_RBUTTONUP | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_XBUTTONDOWN
            | WM_XBUTTONUP | WM_MOUSEWHEEL | WM_MOUSEHWHEEL | WM_KEYDOWN | WM_KEYUP
            | WM_SYSKEYDOWN | WM_SYSKEYUP) || m == WM_APP + 182)
            && InSendMessageEx(std::ptr::null()) == ISMEX_NOSEND
            && PUMP_MESSAGES.with_borrow_mut(|pending| {
                let Some(messages) = pending else { return false };
                let mut msg: MSG = zeroed();
                msg.hwnd = h;
                msg.message = m;
                msg.wParam = w;
                msg.lParam = l;
                messages.push_back(msg);
                true
            })
        {
            return 0;
        }
        match m {
            WM_POINTERDOWN | WM_POINTERUPDATE | WM_POINTERUP | WM_POINTERCAPTURECHANGED => {
                use windows_sys::Win32::UI::Input::Pointer::{
                    GetPointerInfo, GetPointerType, POINTER_INFO,
                };
                let id = w as u32 & 0xffff;
                let mut kind = 0;
                if GetPointerType(id, &mut kind) == 0 || kind != PT_TOUCH {
                    return DefWindowProcW(h, m, w, l);
                }
                let handled = APP.with_borrow_mut(|state| {
                    let Some(a) = state.as_mut() else {
                        return false;
                    };
                    if a.doc["touchTrackpad"] != true {
                        return false;
                    }
                    let Some((target, surface)) = &a.capture_input else {
                        return false;
                    };
                    if target != &a.active || !surface.interactive() {
                        return false;
                    }
                    if m == WM_POINTERCAPTURECHANGED {
                        a.touchpad = Default::default();
                        return true;
                    }
                    let Some((_, (r, vis))) = geometry(h, a)
                        .panes
                        .into_iter()
                        .find(|(id, _)| id == target)
                    else {
                        return false;
                    };
                    let r = content_rect(h, r);
                    let mut info: POINTER_INFO = zeroed();
                    if GetPointerInfo(id, &mut info) == 0 {
                        return true;
                    }
                    let mut point = info.ptPixelLocation;
                    ScreenToClient(h, &mut point);
                    let point = (point.x, point.y);
                    let mut queue = surface.input.lock().unwrap();
                    if queue.len() > 509 {
                        return true;
                    }
                    match m {
                        WM_POINTERDOWN if r.contains(point.0, point.1) => {
                            a.touchpad.begin(id, point)
                        }
                        WM_POINTERUPDATE => {
                            if let Some(event) = a.touchpad.motion(id, point, (r.w, r.h)) {
                                queue.push_back(event);
                            }
                        }
                        WM_POINTERUP => {
                            if let Some(button) = a.touchpad.end(id) {
                                queue.push_back(input::Input::Button(button, true));
                                queue.push_back(input::Input::Button(button, false));
                            }
                        }
                        _ => {}
                    }
                    true
                });
                if handled {
                    0
                } else {
                    DefWindowProcW(h, m, w, l)
                }
            }
            WM_CONTEXTMENU if GetDlgCtrlID(w as HWND)==5401 => {
                if l != -1 {
                    let mut point=POINT{x:l as i16 as i32,y:(l>>16) as i16 as i32};
                    ScreenToClient(w as HWND,&mut point);
                    let row=SendMessageW(w as HWND,LB_ITEMFROMPOINT,0,((point.y<<16)|(point.x&65535)) as isize);
                    if row>>16==0 {SendMessageW(w as HWND,LB_SETCURSEL,row as usize,0);}
                }
                PostMessageW(h,WM_COMMAND,5305,0);
                0
            }
            WM_COMMAND if w as u16 == 5401 && w >> 16 == LBN_DBLCLK as usize => {
                PostMessageW(h, WM_APP + 116, 5251, 0);
                0
            }
            WM_HSCROLL if l != 0 && GetDlgCtrlID(l as HWND) == 5315 => {
                PostMessageW(h, WM_APP + 116, 5315, 0);
                0
            }
            WM_COMMAND if (5201..=5279).contains(&w) || (5300..=5315).contains(&w) => {
                PostMessageW(h, WM_APP + 116, w, 0);
                0
            }
            WM_COMMAND if l == 0 && (transfer_ui::SEND..=transfer_ui::MOVE_GET).contains(&w) => {
                PostMessageW(h, WM_APP + 113, w, 0);
                0
            }
            WM_ENTERMENULOOP => {
                APP.with_borrow_mut(|s| {
                    if let Some(a) = s.as_mut() {
                        release_input(a)
                    }
                });
                DefWindowProcW(h, m, w, l)
            }
            WM_DRAWITEM
                if l != 0
                    && sidebar::draw_button(
                        &*(l as *const windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT),
                    ) =>
            {
                1
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORLISTBOX | WM_CTLCOLOREDIT
                if GetDlgCtrlID(l as HWND) >= 5200 =>
            {
                let dc = w as HDC;
                SetTextColor(dc, appearance::color(3));
                SetBkColor(dc, appearance::color(0));
                appearance::brush(0) as isize
            }
            WM_PRINTCLIENT => {
                draw_workspace(h, w as HDC, false);
                0
            }
            WM_PAINT => {
                let mut ps = zeroed();
                let dc = BeginPaint(h, &mut ps);
                draw_workspace(h, dc, true);
                EndPaint(h, &ps);
                APP.with_borrow(|state| {
                    let Some(a) = state else { return };
                    let visible = leaves(&a.doc["layout"]);
                    let mut synced = a
                        .streams
                        .iter()
                        .filter(|(id, p)| {
                            visible.contains(id)
                                && p.surface.settings.vsync
                                && p.surface.interactive()
                        })
                        .peekable();
                    if synced.peek().is_some() && windows_sys::Win32::Graphics::Dwm::DwmFlush() >= 0
                    {
                        for (_, player) in synced {
                            player
                                .surface
                                .compositor_flushes
                                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                    }
                });
                0
            }
            WM_CLOSE => {
                if resolve_edits(GetAncestor(h, GA_ROOT)) {
                    APP.with_borrow_mut(|s| {
                        let a = s.as_mut().unwrap();
                        a.browsers.clear();
                        if let Some(menu) = a.hidden_menu.take() {
                            DestroyMenu(menu);
                        }
                    });
                    DestroyWindow(h);
                } else {
                    InvalidateRect(h, null(), 0);
                }
                0
            }
            WM_DESTROY => {
                APP.with_borrow(|slot| {
                    if let Some(a) = slot {
                        for p in a.streams.values() {
                            p.surface.frame_window.store(0, std::sync::atomic::Ordering::Release);
                        }
                    }
                });
                PostQuitMessage(0);
                0
            }
            WM_SIZE => {
                PostMessageW(h, WM_APP + 181, 0, 0);
                DefWindowProcW(h, m, w, l)
            }
            WM_DPICHANGED => {
                let r = &*(l as *const RECT);
                SetWindowPos(
                    h,
                    null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                0
            }
            WM_IME_STARTCOMPOSITION | WM_IME_ENDCOMPOSITION | WM_KILLFOCUS | WM_CAPTURECHANGED => {
                APP.with(|cell| {
                    if let Ok(mut s) = cell.try_borrow_mut()
                        && let Some(a) = s.as_mut()
                    {
                        if m == WM_KILLFOCUS
                            && let Some(job) = &a.transfer
                        {
                            job.cancel();
                        }
                        if m != WM_IME_ENDCOMPOSITION {
                            release_input(a);
                            InvalidateRect(h, null(), 0);
                        }
                        if m != WM_CAPTURECHANGED {
                            a.ime = m == WM_IME_STARTCOMPOSITION
                        }
                        a.drag = None;
                        a.pane_drag = None;
                    }
                });
                DefWindowProcW(h, m, w, l)
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}
fn start_transfer(h: HWND, id: usize) -> Result<(), String> {
    if id == transfer_ui::CANCEL {
        APP.with_borrow_mut(|s| {
            if let Some(job) = &s.as_ref().unwrap().transfer {
                job.cancel()
            }
        });
        return Ok(());
    }
    let (pane, surface, endpoint, label) = APP.with_borrow_mut(|s| -> Result<_, String> {
        let a = s.as_mut().unwrap();
        release_input(a);
        if a.transfer.is_some() {
            return Err("Another transfer is running".into());
        }
        let surface = a
            .streams
            .get(&a.active)
            .ok_or("Select a connected stream pane")?
            .surface
            .clone();
        if !surface.interactive() {
            return Err("Waiting for authenticated stream playback".into());
        }
        let endpoint = surface
            .endpoint
            .lock()
            .unwrap()
            .clone()
            .ok_or("Waiting for authenticated stream")?;
        let label = format!("{} ({})", a.active, stream_address(a, &a.active)?);
        Ok((a.active.clone(), surface, endpoint, label))
    })?;
    let Some(op) = transfer_ui::choose(h, id, &label)? else {
        return Ok(());
    };
    APP.with_borrow_mut(|s| {
        let a = s.as_mut().unwrap();
        if pane != a.active
            || surface.disconnected()
            || !a
                .streams
                .get(&pane)
                .is_some_and(|p| std::sync::Arc::ptr_eq(&p.surface, &surface))
        {
            return Err("Pane connection changed".into());
        }
        a.msg = format!("{} · Transfer > Cancel to stop", op.description(&label));
        a.transfer = Some(transfer::Job::start(pane, surface, endpoint, op, &label));
        Ok(())
    })
}
fn poll_transfer(h: HWND, a: &mut App) {
    let Some(job) = a.transfer.as_ref() else {
        return;
    };
    let current = a.active == job.pane
        && !job.surface.disconnected()
        && a.streams
            .get(&job.pane)
            .is_some_and(|p| std::sync::Arc::ptr_eq(&job.surface, &p.surface));
    if !current {
        job.cancel();
    }
    for update in job.rx.try_iter() {
        match update {
            transfer::Update::Progress(done,total) => a.msg = format!("{} · {done} / {total} bytes", job.description),
            transfer::Update::Verified(_) | transfer::Update::Retained | transfer::Update::Unconfirmed => (),
            transfer::Update::Text(seq, value) => {
                if !current || job.canceled() {
                    a.msg = "Received text discarded".into();
                } else if let Err(error) = transfer_ui::publish(h, seq, &value) {
                    a.msg = error;
                } else {
                    a.msg = "Copied text to this PC".into();
                }
            }
            transfer::Update::Done(_,value) => {
                if value != "Text received" {
                    a.msg = format!("{} · {value}", job.description);
                }
                unsafe {
                    SetWindowTextW(
                        h,
                        wide(&format!("Selene — {}", a.msg)).as_ptr(),
                    );
                }
                a.transfer = None;
                break;
            }
        }
    }
}
fn start_remote_input(h: HWND, a: &mut App) -> Result<(), String> {
    if a.streams.get(&a.active).is_some_and(|p| p.surface.interactive()) {
        release_input(a);
        if a.doc["absoluteMouseMode"] == false {
            a.relative_mouse = Some(raw_mouse::Capture::acquire(h)?);
        }
        a.capture_input = Some((a.active.clone(), a.streams[&a.active].surface.clone()));
        a.msg.clear();
    }
    Ok(())
}
fn release_input(a: &mut App) {
    a.relative_mouse.take();
    a.system_capture.take();
    a.touchpad = Default::default();
    a.captured_keys.clear();
    a.one_chord = false;
    a.hover_target = None;
    if let Some((_, surface)) = a.capture_input.take() {
        let mut queue = surface.input.lock().unwrap();
        queue.clear();
        queue.push_back(input::Input::Release);
    }
}
fn set_mouse_mode(h: HWND, a: &mut App, absolute: bool) -> Result<(), String> {
    if absolute {
        a.relative_mouse.take();
    } else if a.capture_input.is_some() && !a.one_chord && a.relative_mouse.is_none() {
        a.relative_mouse = Some(raw_mouse::Capture::acquire(h)?);
    }
    a.doc["absoluteMouseMode"] = absolute.into();
    Ok(())
}
fn route_input(h: HWND, m: &MSG, a: &mut App) -> bool {
    if m.message == WM_MOUSEMOVE
        && a.relative_mouse.is_none()
        && a.capture_input.is_some()
        && a.fullscreen.is_some()
        && a.doc["focusFollowsMouse"] == true
        && !a.one_chord
    {
        let point = (m.lParam as i16 as i32, (m.lParam >> 16) as i16 as i32);
        a.hover_target = geometry(h, a)
            .panes
            .into_iter()
            .find(|(id, r)| a.streams.get(id).is_some_and(|p|
                visible_rect(content_rect(h, *r), &p.surface).contains(point.0, point.1)))
            .map(|(id, _)| id)
            .filter(|id| {
                *id != a.active && a.streams.get(id).is_some_and(|p| p.surface.interactive())
            });
    }
    if !a.one_chord
        && (a.captured_keys.is_empty() || a.doc["holdTargetWhileKeysDown"] == false)
        && let Some(next) = a.hover_target.take()
        && let Some(surface) = a
            .streams
            .get(&next)
            .filter(|p| p.surface.interactive())
            .map(|p| p.surface.clone())
    {
        if let Some((_, previous)) = a.capture_input.take() {
            previous
                .input
                .lock()
                .unwrap()
                .push_back(input::Input::Release);
        }
        a.system_capture.take();
        a.captured_keys.clear();
        a.active = next.clone();
        a.capture_input = Some((next, surface));
    }
    let Some((id, surface)) = a.capture_input.clone() else {
        return false;
    };
    if unsafe { GetFocus() } != h
        || id != a.active
        || surface.disconnected()
        || !a
            .streams
            .get(&id)
            .is_some_and(|p| std::sync::Arc::ptr_eq(&surface, &p.surface))
    {
        release_input(a);
        return matches!(
            m.message,
            WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP
        );
    }
    let mut button_position = None;
    let event = match m.message {
        WM_INPUT if a.relative_mouse.is_some() && m.wParam == 0 => {
            let Some((dx, dy)) = raw_mouse::delta(m.lParam) else {
                return false;
            };
            input::Input::Relative(dx, dy)
        }
        WM_MOUSEMOVE if a.relative_mouse.is_some() => return true,
        WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP => {
            let k = m.wParam as u16;
            if !a.one_chord
                && k == u16::from(b'M')
                && [VK_CONTROL, VK_MENU, VK_SHIFT]
                    .into_iter()
                    .all(|v| unsafe { GetKeyState(i32::from(v)) } < 0)
            {
                if matches!(m.message, WM_KEYDOWN | WM_SYSKEYDOWN) && m.lParam & (1 << 30) == 0 {
                    let absolute = a.relative_mouse.is_some();
                    if let Err(e) = set_mouse_mode(h, a, absolute) {
                        a.msg = e;
                    }
                }
                return true;
            }
            if !a.one_chord && [VK_ESCAPE, VK_F9, VK_F11].contains(&k) {
                if m.message == WM_KEYDOWN {
                    release_input(a)
                }
                return k != VK_F11;
            }
            if matches!(m.message, WM_KEYDOWN | WM_SYSKEYDOWN) && m.lParam & (1 << 30) != 0 {
                return true;
            }
            input::Input::Key(k, m.message == WM_KEYDOWN || m.message == WM_SYSKEYDOWN)
        }
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP
        | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_XBUTTONDOWN | WM_XBUTTONUP | WM_MOUSEWHEEL
        | WM_MOUSEHWHEEL => {
            let mut point = POINT {
                x: m.lParam as i16 as i32,
                y: (m.lParam >> 16) as i16 as i32,
            };
            if matches!(m.message, WM_MOUSEWHEEL | WM_MOUSEHWHEEL) {
                unsafe {
                    ScreenToClient(h, &mut point);
                }
            }
            let (x, y) = (point.x, point.y);
            let Some((_, (r, vis))) = geometry(h, a)
                .panes
                .into_iter()
                .map(|(pane, r)| { let slot = content_rect(h, r); (pane, (picture_rect(slot, &surface), visible_rect(slot, &surface))) })
                .find(|(pane, (_, vis))| *pane == id && (a.relative_mouse.is_some() || vis.contains(x, y)))
            else {
                if m.message != WM_MOUSEMOVE {
                    release_input(a)
                }
                return false;
            };
            let position = video_position_in(r, vis, x, y).map(|(x,y)| input::Input::Position(x,y));
            if a.relative_mouse.is_none() && m.message != WM_MOUSEMOVE {
                button_position = position;
            }
            match m.message {
                WM_MOUSEMOVE => {
                    let Some(pos) = position else { return true };
                    pos
                },
                WM_LBUTTONDOWN | WM_LBUTTONUP => input::Input::Button(
                    if surface.settings.swap_buttons { 3 } else { 1 },
                    m.message == WM_LBUTTONDOWN,
                ),
                WM_RBUTTONDOWN | WM_RBUTTONUP => input::Input::Button(
                    if surface.settings.swap_buttons { 1 } else { 3 },
                    m.message == WM_RBUTTONDOWN,
                ),
                WM_MOUSEWHEEL | WM_MOUSEHWHEEL => input::Input::Wheel(
                    if surface.settings.reverse_scroll {
                        ((m.wParam >> 16) as i16).saturating_neg()
                    } else {
                        (m.wParam >> 16) as i16
                    },
                    m.message == WM_MOUSEHWHEEL,
                ),
                WM_XBUTTONDOWN | WM_XBUTTONUP => input::Input::Button(
                    if m.wParam >> 16 == 1 { 4 } else { 5 },
                    m.message == WM_XBUTTONDOWN,
                ),
                _ => input::Input::Button(2, m.message == WM_MBUTTONDOWN),
            }
        }
        _ => return false,
    };
    let mut q = a.streams[&id].surface.input.lock().unwrap();
    if matches!(event, input::Input::Position(..))
        && matches!(q.back(), Some(input::Input::Position(..)))
    {
        q.pop_back();
    }
    if q.len() + usize::from(button_position.is_some()) >= 512 {
        q.clear();
        q.push_back(input::Input::Release);
        drop(q);
        release_input(a);
        return true;
    }
    if let Some(pos) = button_position {
        if matches!(q.back(), Some(input::Input::Position(..))) { q.pop_back(); }
        q.push_back(pos);
    }
    q.push_back(event);
    drop(q);
    if let input::Input::Key(key, down) = event {
        if down {
            a.captured_keys.insert(key);
        } else {
            a.captured_keys.remove(&key);
        }
        if a.one_chord && !down && a.captured_keys.is_empty() {
            a.system_capture.take();
            a.capture_input = None;
            a.one_chord = false;
            a.msg = "Combination sent. Keyboard returned to workspace.".into();
        }
    }
    true
}
fn fullscreen(h: HWND, a: &mut App) {
    if a.embedded {
        return;
    }
    unsafe {
        if let Some((style, r)) = a.fullscreen.take() {
            SetWindowLongPtrW(h, GWL_STYLE, style);
            SetWindowPos(
                h,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_FRAMECHANGED,
            );
        } else {
            let mut r = zeroed();
            GetWindowRect(h, &mut r);
            let style = GetWindowLongPtrW(h, GWL_STYLE);
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi) != 0 {
                a.fullscreen = Some((style, r));
                let r = mi.rcMonitor;
                SetWindowLongPtrW(h, GWL_STYLE, style & !(WS_OVERLAPPEDWINDOW as isize));
                SetWindowPos(
                    h,
                    null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_FRAMECHANGED,
                );
            }
        }
    }
}
fn handle(h: HWND, m: &MSG, a: &mut App) -> Result<(), String> {
    let x = m.lParam as i16 as i32;
    let y = (m.lParam >> 16) as i16 as i32;
    match m.message {
        WM_LBUTTONDOWN => {
            let s = geometry(h, a);
            if let Some(i) = s.bars.iter().rposition(|b| b.3.contains(x, y)) {
                let pos = if s.bars[i].2 { x } else { y };
                a.drag = Some((i, pos, s));
            } else if let Some((id, r)) = s.panes.into_iter().find(|(_, r)| r.contains(x, y)) {
                if a.view.temporary.is_none() && m.wParam & 4 == 0 && y < content_rect(h, r).y {
                    a.pane_drag = Some((id.clone(), x, y));
                }
                if a.view.temporary.is_none() && m.wParam & 4 != 0 {
                    swap(&mut a.doc["layout"], &a.active, &id)
                } else {
                    a.active = id;
                    if !a.embedded && y>=content_rect(h,r).y && a.doc["panes"].as_array().is_some_and(|ps|ps.iter().any(|p|p["id"]==a.active && kind(p)=="stream" && !p["host"].is_string() && !p["target"]["host"].is_string())){
                        unsafe {
                            if sidebar::registry(&a.doc).is_empty() || a.fullscreen.is_some() || a.hidden_menu.is_some() {
                                PostMessageW(h,WM_COMMAND,5269,0);
                            }else{
                                if !a.panels[0] {PostMessageW(h,WM_APP+116,5254,0);}
                                PostMessageW(h,WM_KEYDOWN,VK_F4 as usize,1);
                            }
                        }
                        return Ok(());
                    }
                    if !a.embedded && a.doc["panelPinned"] == false
                        && a.hidden_menu.is_none()
                        && y >= content_rect(h, r).y
                    {
                        unsafe {
                            PostMessageW(h, WM_COMMAND, 5260, 0);
                        }
                    }
                }
            }
        }
        WM_MOUSEMOVE if !a.embedded && a.hidden_menu.is_some() && y < 4 && a.drag.is_none() => unsafe {
            PostMessageW(h, WM_COMMAND, 5260, 0);
        },
        WM_MOUSEMOVE
            if a.fullscreen.is_some()
                && a.doc["focusFollowsMouse"] == true
                && a.drag.is_none()
                && a.capture_input.is_none() =>
        {
            let (x, y) = (m.lParam as i16 as i32, (m.lParam >> 16) as i16 as i32);
            if let Some((id, _)) = geometry(h, a).panes.iter().find(|(_, r)| r.contains(x, y)) {
                a.active = id.clone();
            }
        }
        WM_MOUSEMOVE => {
            if let Some((i, start, s)) = &a.drag {
                let (path, k, horiz, _, l, r) = &s.bars[*i];
                let pos = if *horiz { x } else { y };
                if pos != *start {
                    resize(&mut a.doc["layout"], path, *k, *l, *r, pos - start);
                    let index = *i;
                    let s = geometry(h, a);
                    a.drag = Some((index, pos, s));
                }
            }
        }
        WM_LBUTTONUP => {
            a.drag = None;
            if let Some((from, sx, sy)) = a.pane_drag.take()
                && ((x - sx).abs() > 5 || (y - sy).abs() > 5)
                && let Some((to, _)) = geometry(h, a)
                    .panes
                    .into_iter()
                    .find(|(_, r)| r.contains(x, y))
                && from != to
            {
                swap(&mut a.doc["layout"], &from, &to);
                a.active = from;
            }
        }
        WM_TIMER => {
            let policy = a.doc["systemKeys"].as_str().unwrap_or("remote");
            let enabled = a.capture_input.is_some()
                && unsafe { GetForegroundWindow() == GetAncestor(h, GA_ROOT) && GetFocus() == h }
                && (a.one_chord
                    || policy == "remote"
                    || (policy == "fullscreen" && a.fullscreen.is_some()));
            if enabled && a.system_capture.is_none() {
                match system_keys::Capture::install(h) {
                    Ok(c) => a.system_capture = Some(c),
                    Err(e) => a.msg = e,
                }
            } else if !enabled {
                a.system_capture.take();
            }

            let surface = a
                .streams
                .get(&a.active)
                .filter(|p| {
                    p.surface.settings.controller
                        && p.surface.interactive()
                        && (unsafe { GetForegroundWindow() == GetAncestor(h, GA_ROOT) }
                            || a.doc["backgroundGamepad"] == true)
                })
                .map(|p| &p.surface);
            a.controllers.poll(
                surface,
                a.doc["forceGamepad"] == true,
                a.doc["swapGamepadButtons"] == true,
                a.doc["gamepadMouse"] == true,
            );

            if let Some((state, mut message)) = a
                .decoder_probe
                .as_ref()
                .and_then(playback::HardwareProbe::poll)
            {
                a.decoder_probe_state = state;
                if ui_language::korean() {
                    message = match state {
                        "verified" => "H.264 하드웨어 디코더 사전 검사 통과",
                        "timeout" => "H.264 사전 검사 시간 초과 · 연결된 칸의 디코더를 확인하세요.",
                        "failed" => "H.264 사전 검사 실패 · 영상이 나오지 않으면 소프트웨어 디코더를 선택하세요.",
                        _ => "H.264 사전 검사 불가 · FFmpeg 설치를 확인하세요.",
                    }.into();
                }
                if state != "verified" && state != "cancelled"
                    && a.doc["configurationWarnings"] != false
                {
                    a.msg = message.clone();
                }
                a.decoder_status = message;
                a.decoder_probe = None;
            }
            for player in a.retiring.iter().filter(|p| {
                p.finished()
                    && p.surface
                        .quit_requested
                        .load(std::sync::atomic::Ordering::Acquire)
            }) {
                let status = player.surface.status.lock().unwrap();
                a.msg = if status.as_str() == "Disconnected" {
                    format!("Host {} confirmed application quit.", player.address)
                } else {
                    format!("Host {} quit request: {status}", player.address)
                };
            }
            a.retiring.retain(|p| !p.finished());
            let ready = a
                .apply_after_stop
                .iter()
                .filter(|id| {
                    stream_address(a, id)
                        .map_or(true, |addr| !a.retiring.iter().any(|p| p.address == addr))
                })
                .cloned()
                .collect::<Vec<_>>();
            for id in ready {
                a.apply_after_stop.remove(&id);
                if let Err(e) = connect_stream(a, &id) {
                    a.msg = format!("Pane {id}: {e}");
                }
            }

            let title = a
                .streams
                .get(&a.active)
                .filter(|stream| {
                    a.doc["richPresence"].as_bool() == Some(true)
                        && !stream.finished()
                        && (stream
                            .surface
                            .presented
                            .load(std::sync::atomic::Ordering::Relaxed)
                            > 0
                            || stream
                                .surface
                                .played
                                .load(std::sync::atomic::Ordering::Relaxed)
                                > 0)
                })
                .and_then(|stream| stream.surface.app_title.get());
            a.presence.update(title.map(String::as_str));
            poll_transfer(h, a);
            a.sessions.poll();
            let awake = a
                .streams
                .values()
                .any(|p| p.surface.settings.keep_awake && p.surface.interactive());
            if awake != a.keep_awake {
                #[link(name = "kernel32")]
                unsafe extern "system" {
                    fn SetThreadExecutionState(flags: u32) -> u32;
                }
                unsafe {
                    SetThreadExecutionState(if awake { 0x80000003 } else { 0x80000000 });
                }
                a.keep_awake = awake;
            }
            if let Some(rx) = &a.status_updates {
                loop {
                    match rx.try_recv() {
                        Ok((addr, info)) => {
                            a.checking_hosts.remove(&addr);
                            a.host_states.insert(addr, info.is_some());
                            if let Some(info) = info {
                                a.running_apps.insert(addr, info.2);
                                a.host_names.insert(addr, (info.0, info.1));
                            }
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        Err(_) => {
                            a.checking_hosts.clear();
                            a.status_updates = None;
                            a.msg = "Host status refreshed.".into();
                            break;
                        }
                    }
                }
            }

            if let Some(result) = a.lan_lookup.as_ref().and_then(|rx| rx.try_recv().ok()) {
                a.lan_lookup = None;
                match result {
                    Ok(rows) => {
                        let addrs = rows
                            .iter()
                            .take(128)
                            .map(|(_, addr)| *addr)
                            .collect::<Vec<_>>();
                        refresh_hosts(a, &addrs);
                        a.found_hosts = rows;
                        a.msg = format!(
                            "{} hosts found. Choose Host > Discovered hosts.",
                            a.found_hosts.len()
                        );
                    }
                    Err(e) => {
                        a.msg = e;
                        a.found_hosts.clear();
                    }
                }
            }
            if a.background_discovery
                && a.doc["discoverOnLan"] == true
                && a.last_scan.is_none_or(|t| {
                    t.elapsed().as_secs()
                        >= a.doc["discoveryIntervalSeconds"]
                            .as_u64()
                            .unwrap_or(60)
                            .clamp(15, 3600)
                })
            {
                scan_lan(a);
            }

            if a.doc["autoReconnect"] == true {
                let delay = std::time::Duration::from_secs(
                    a.doc["reconnectDelaySeconds"]
                        .as_u64()
                        .unwrap_or(2)
                        .clamp(1, 60),
                );
                let now = std::time::Instant::now();
                for (id, p) in &a.streams {
                    if p.finished() {
                        a.retry_at.entry(id.clone()).or_insert(now + delay);
                    }
                }
                let ready: Vec<_> = a
                    .retry_at
                    .iter()
                    .filter(|(_, t)| **t <= now)
                    .map(|(id, _)| id.clone())
                    .collect();
                for id in ready {
                    a.retry_at.remove(&id);
                    if a.streams.get(&id).is_some_and(|p| p.finished()) {
                        a.streams.remove(&id);
                        if let Err(e) = connect_stream(a, &id) {
                            a.msg = e;
                        }
                    }
                }
            } else {
                a.retry_at.clear();
            }

            for (id, player) in &a.streams {
                player.surface.muted.store(
                    (a.doc["muteInBackground"] == true
                        && unsafe { GetForegroundWindow() != GetAncestor(h, GA_ROOT) })
                        || a.doc["audioPolicy"] == "muted"
                        || (a.doc["audioPolicy"] == "selected" && id != &a.active),
                    std::sync::atomic::Ordering::Relaxed,
                );
            }
            if let Some(result) = a.pending_pair.as_mut().and_then(control::PairJob::poll) {
                a.pending_pair = None;
                a.msg = match result {
                    Ok(()) => {
                        if ui_language::korean() {
                            "페어링 완료 · F3에서 앱을 선택하세요.".into()
                        } else {
                            "Paired. Select an app in the PC list.".into()
                        }
                    }
                    Err(e) if ui_language::korean() => format!("페어링 실패 · 주소 확인 후 F5 재시도 · {e}"),
                    Err(e) => format!("Pairing failed: {e}. Check the address and retry F5."),
                };
            }
        }
        WM_KEYDOWN
            if !a.ime
                && m.lParam & (1 << 30) == 0
                && unsafe { GetKeyState(VK_CONTROL.into()) } >= 0 =>
        {
            a.drag = None;
            match m.wParam as u16 {
                VK_F3 if !a.embedded => unsafe {
                    PostMessageW(h, WM_APP + 116, 5269, 0);
                },
                VK_TAB => {
                    let ids = leaves(a.view.layout(&a.doc));
                    let i = ids.iter().position(|v| *v == a.active).unwrap_or(0);
                    a.active = ids[(i + 1) % ids.len()].clone();
                }
                VK_F5 => {
                    if a.pending_pair.is_some() {
                        return Ok(());
                    }
                    let address = stream_address(a, &a.active)?;
                    let dir = a.identity.clone();
                    let pin = control::fresh_pin().map_err(|e| e.to_string())?;
                    a.msg = if ui_language::korean() {
                        format!("{address}의 Sunshine에서 PIN {pin}을 입력하세요.")
                    } else {
                        format!("Enter {pin} in Sunshine on {address} to approve this client.")
                    };
                    a.pending_pair = Some(control::PairJob::start(address, dir, pin));
                }
                VK_F9 => start_remote_input(h,a)?,
                VK_F11 => fullscreen(h, a),
                VK_F8 => {
                    let id = a.active.clone();
                    connect_stream(a, &id)?;
                }
                VK_F6 => {
                    if !matches!(
                        kind(
                            a.doc["panes"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .find(|p| p["id"] == a.active)
                                .unwrap()
                        ),
                        "web" | "stream"
                    ) {
                        return Err("Unsupported target".into());
                    }
                    a.sessions
                        .start(
                            &a.active,
                            &std::env::current_exe().map_err(|e| e.to_string())?,
                        )
                        .map_err(|e| e.to_string())?;
                    let p = a.doc["panes"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["id"] == a.active)
                        .unwrap();
                    a.live_keys
                        .insert(a.active.clone(), connection_key(&a.doc, p));
                }
                VK_F7 => {
                    let id = a.active.clone();
                    user_disconnect(a, &id);
                }
                83 => save_workspace(a)?,
                code => {
                    let c = char::from_u32(code.into()).unwrap_or(' ');
                    if "HVMRXPL".contains(c) {
                        a.active = edit(&mut a.doc, &a.active, c)?;
                        reconcile(a);
                        let order = leaves(&a.doc["layout"]);
                        let number = order.iter().position(|id| id == &a.active).unwrap_or(0) + 1;
                        a.msg = if ui_language::korean() {
                            format!("{number:02}번 칸 선택 · 전체 {}칸", order.len())
                        } else {
                            format!("Pane {number:02} selected · {} panes", order.len())
                        };
                    }
                }
            }
        }
        _ => {}
    }
    let ready = leaves(&a.doc["layout"])
        .into_iter()
        .filter_map(|id| a.sessions.ready_generation(&id).map(|g| (id, g)));
    a.presenter.sync(ready);
    Ok(())
}
struct Lookup {
    offline: bool,
    connect_after: bool,
    pane: String,
    address: std::net::SocketAddr,
    result: Result<Vec<(u32, String)>, String>,
    discover: bool,
    original: Option<std::net::SocketAddr>,
}

fn set_host(a: &mut App, address: std::net::SocketAddr) -> Result<(), String> {
    let direct = a.doc["applicationPreferences"][address.to_string()]["direct"]
        .as_u64()
        .and_then(|id| u32::try_from(id).ok());
    let previous = stream_address(a, &a.active).ok();
    let pane = a.doc["panes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["id"] == a.active)
        .unwrap();
    if kind(pane) != "stream" || a.streams.contains_key(&a.active) {
        return Err("Select a disconnected stream pane to change its host.".into());
    }
    if previous != Some(address) {
        a.lookup = None;
        let had_selection = pane.get("app").is_some() || pane["target"].get("app").is_some();
        pane.as_object_mut().unwrap().remove("app");
        if let Some(target) = pane.get_mut("target").and_then(|t| t.as_object_mut()) {
            target.remove("app");
        }
        if had_selection {
            pane["chooseApplication"] = true.into();
        }
    }
    pane["host"] = address.to_string().into();
    if pane["target"].is_object() {
        pane["target"]["host"] = pane["host"].clone();
    }
    if let Some(id) = direct {
        pane["app"] = id.to_string().into();
        pane.as_object_mut().unwrap().remove("chooseApplication");
        if pane["target"].is_object() {
            pane["target"]["app"] = pane["app"].clone();
        }
    }
    sidebar::remember(&mut a.doc, address);
    a.msg = format!(
        "{} · {address} · Press F5 to pair or choose Select application.",
        a.active
    );
    Ok(())
}
fn preset_shortcut(h: HWND, m: &MSG) -> bool {
    if !matches!(m.message, WM_KEYDOWN | WM_SYSKEYDOWN) || m.lParam & (1 << 30) != 0 {
        return false;
    }
    let key = m.wParam as u16;
    let held = |k: u16| unsafe { GetKeyState(k.into()) < 0 };
    let mask = u8::from(held(VK_CONTROL))
        | (u8::from(held(VK_MENU)) << 1)
        | (u8::from(held(VK_SHIFT)) << 2);
    let management = APP.with_borrow(|s| {
        let a = s.as_ref()?;
        if a.ime {
            return None;
        }
        let host = a.doc["hostKey"]
            .as_str()
            .unwrap_or("F12")
            .strip_prefix('F')
            .and_then(|n| n.parse::<u16>().ok())
            .filter(|n| (1..=24).contains(n))
            .map(|n| VK_F1 + n - 1);
        for (binding, letter, command) in
            [("menuShortcut", 77, 5260), ("fullscreenShortcut", 70, 5265)]
        {
            if (key == letter && host.is_some_and(held))
                || a.doc[binding].as_str().and_then(shortcut) == Some((key, mask))
            {
                return Some(command);
            }
        }
        None
    });
    if let Some(cmd) = management {
        APP.with_borrow_mut(|s| release_input(s.as_mut().unwrap()));
        unsafe {
            PostMessageW(h, WM_COMMAND, cmd, 0);
        }
        return true;
    }
    let id = APP.with_borrow(|s| {
        let a = s.as_ref()?;
        if a.ime || a.capture_input.is_some() {
            return None;
        }
        let list = a.doc["presets"].as_array()?;
        let host = a.doc["hostKey"]
            .as_str()
            .unwrap_or("F12")
            .strip_prefix('F')
            .and_then(|n| n.parse::<u16>().ok())
            .filter(|n| (1..=24).contains(n))
            .map(|n| VK_F1 + n - 1);
        let selected = if (49..=57).contains(&key) && host.is_some_and(held) {
            list.get((key - 49) as usize)
        } else {
            list.iter()
                .find(|p| p["shortcut"].as_str().and_then(shortcut) == Some((key, mask)))
        };
        selected?["id"].as_str().map(str::to_owned)
    });
    if let Some(id) = id {
        APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            match load_named_preset(&mut a.doc, &a.active, &id) {
                Ok(active) => {
                    a.active = active;
                    reconcile(a);
                }
                Err(e) => a.msg = e,
            }
        });
        unsafe {
            InvalidateRect(h, null(), 0);
        }
        true
    } else {
        false
    }
}
fn refresh_hosts(a: &mut App, addrs: &[std::net::SocketAddr]) {
    if addrs.is_empty() || a.status_updates.is_some() {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let timeout = std::time::Duration::from_millis(
        a.doc["discoveryTimeoutMs"]
            .as_u64()
            .unwrap_or(2000)
            .clamp(200, 30000),
    );
    let retry = std::time::Duration::from_millis(
        a.doc["discoveryRetryMs"]
            .as_u64()
            .unwrap_or(5000)
            .min(60000),
    );
    a.checking_hosts.extend(addrs);
    let group = addrs.len().div_ceil(4);
    for chunk in addrs.chunks(group) {
        let work = chunk.to_vec();
        let tx = tx.clone();
        std::thread::spawn(move || {
            for addr in work {
                if tx
                    .send((
                        addr,
                        discovery::probe_ready(addr, timeout, retry)
                            .ok()
                            .and_then(|xml| {
                                let parsed = roxmltree::Document::parse(&xml).ok()?;
                                let field = |key: &str| {
                                    parsed
                                        .root_element()
                                        .children()
                                        .find(|n| n.has_tag_name(key))?
                                        .text()
                                        .map(str::to_owned)
                                };
                                Some((
                                    field("hostname")?,
                                    field("uniqueid")?,
                                    field("currentgame")
                                        .and_then(|x| x.parse().ok())
                                        .unwrap_or(0),
                                ))
                            }),
                    ))
                    .is_err()
                {
                    break;
                }
            }
        });
    }
    a.status_updates = Some(rx);
}
fn scan_lan(a: &mut App) {
    if a.lan_lookup.is_some() {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let timeout = std::time::Duration::from_millis(
        a.doc["discoveryTimeoutMs"]
            .as_u64()
            .unwrap_or(2000)
            .clamp(200, 30000),
    );
    let retries = a.doc["discoveryRetries"].as_u64().unwrap_or(10).min(30) as u32;
    std::thread::spawn(move || {
        let _ = tx.send(discovery::lan_hosts(timeout, retries));
    });
    a.lan_lookup = Some(rx);
    a.last_scan = Some(std::time::Instant::now());
    a.msg = "Searching the local network for streaming hosts…".into();
}
fn report_host_application(
    h: HWND,
    cmd: usize,
    address: std::net::SocketAddr,
    dir: PathBuf,
    id: Option<u32>,
) -> Result<(), String> {
    if APP.with_borrow(|s| s.as_ref().unwrap().host_report.is_some()) {
        return Err("A host request is in progress".into());
    }
    if cmd == 5245 {
        let id = id.ok_or("Choose the application from the host's application grid first")?;
        if unsafe {
            MessageBoxW(
                h,
                wide(
                    &ui_language::label(
                        "Quit application {app} on {host}? Unsaved remote work may be lost.",
                    )
                    .replace("{app}", &id.to_string())
                    .replace("{host}", &address.to_string()),
                )
                .as_ptr(),
                wide(ui_language::label("Quit selected running application")).as_ptr(),
                ui_language::message_style(MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2),
            )
        } != IDYES
        {
            return Ok(());
        }
    }
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let (title, result) = if cmd == 5244 {
            ("Host details", control::host_details(address, &dir))
        } else {
            (
                "Quit application",
                control::quit_selected_application(address, &dir, id.unwrap()).map(|_| {
                    ui_language::label("The selected application is no longer running on {host}.")
                        .replace("{host}", &address.to_string())
                }),
            )
        };
        let _ = tx.send((title.into(), result.map_err(|e| format!("{address}: {e}"))));
    });
    APP.with_borrow_mut(|s| s.as_mut().unwrap().host_report = Some(rx));
    Ok(())
}
fn host_command(h: HWND, cmd: usize) -> Result<(), String> {
    const SHORTCUTS: &str = "H/V split · M/R hide or restore · X swap · Tab select pane · F2 rename · P/L save or load preset · S save profile · F5 pair · F8 connect · F7 disconnect · F9 capture · Esc release · F11 fullscreen · F6 fixture";
    match cmd {
        5276..=5278 => APP.with_borrow_mut(|s| {
            let a=s.as_mut().unwrap();
            if a.studio.enabled{a.studio.page=studio::Page::Wall;}
            a.view.begin(grid_geometry(h,a,false),&a.doc);
            a.view.change(&a.doc,&a.active,cmd-5275);
        }),
        5267 => APP.with_borrow_mut(|s|->Result<(),String>{
            let a=s.as_mut().unwrap();
            save_current(a)?;
            a.saved=a.doc.clone();
            let changed=a.streams.iter().filter_map(|(id,p)|{
                let pane=a.doc["panes"].as_array()?.iter().find(|v|v["id"]==id.as_str())?;
                (p.config!=connection_key(&a.doc,pane) && kind(pane)=="stream" && !p.surface.disconnected()).then_some(id.clone())
            }).collect::<Vec<_>>();
            reconcile(a);
            let count=changed.len();
            a.apply_after_stop.extend(changed);
            a.msg=format!("Saved settings. Reconnecting {count} changed stream panes.");
            Ok(())
        })?,
        5273..=5275 => settings_ui::edit_option(h,true,Some(["resolution","fps","bitrate"][cmd-5273]))?,
        5268 => {
            let lookup=APP.with_borrow(|s| -> Result<_,String> {
                let a=s.as_ref().unwrap();let address=stream_address(a,&a.active)?;
                if a.streams.contains_key(&a.active){return Err("Disconnect this pane before changing its target.".into())}
                let apps=a.doc["cachedApplications"][address.to_string()].as_array().into_iter().flatten().filter_map(|v|Some((u32::try_from(v[0].as_u64()?).ok()?,v[1].as_str()?.to_owned()))).collect::<Vec<_>>();
                if apps.is_empty(){return Err("No cached applications. Pair and open Select application to refresh.".into())}
                Ok(Lookup{offline:true,connect_after:false,discover:false,original:Some(address),address,pane:a.active.clone(),result:Ok(apps)})
            })?;
            finish_lookup(h,lookup)?;
        }
        5266 => {
            unsafe {SetFocus(h);}
            APP.with_borrow_mut(|state| -> Result<(),String> {
                let a=state.as_mut().unwrap();
                release_input(a);
                let surface=a.streams.get(&a.active).filter(|p|p.surface.interactive()).ok_or("Connect a stream before sending a key combination.")?.surface.clone();
                a.capture_input=Some((a.active.clone(),surface));
                a.one_chord=true;
                a.msg="Press and release the combination to send to the selected pane.".into();
                Ok(())
            })?;
        }
        5265 => APP.with_borrow_mut(|s|fullscreen(h,s.as_mut().unwrap())),
        5260 if APP.with_borrow(|s|s.as_ref().is_some_and(|a|a.embedded)) => {
            APP.with_borrow_mut(|s|{let a=s.as_mut().unwrap();release_input(a);a.menu_requests=a.menu_requests.wrapping_add(1);});
        }
        5260 => {
            let menu=APP.with_borrow_mut(|state|{
                let a=state.as_mut().unwrap();
                if let Some(menu)=a.hidden_menu.take(){menu} else {a.hidden_menu=Some(unsafe {GetMenu(h)});null_mut()}
            });
            unsafe {SetMenu(h,menu);DrawMenuBar(h);SetFocus(h);InvalidateRect(h,null(),0);}
        }
        5261 => APP.with_borrow_mut(|state|{
            let a=state.as_mut().unwrap();let pinned=a.doc["panelPinned"]==false;
            a.doc["panelPinned"]=pinned.into();
            a.msg=if pinned {"Management panels stay visible."} else {"Selecting pane content hides management panels. Move to the top edge to restore them."}.into();
        }),
        5262 => unsafe {MessageBoxW(h,wide(concat!("Selene ",env!("CARGO_PKG_VERSION"))).as_ptr(),wide(ui_language::label("About Selene")).as_ptr(),ui_language::message_style(MB_OK));},
        5263 | 5264 => {
            let key=if cmd==5263{"menuShortcut"}else{"fullscreenShortcut"};
            let old=APP.with_borrow(|s|s.as_ref().unwrap().doc[key].as_str().unwrap_or("").to_owned());
            if let Some(value)=dialog::prompt(h,"Workspace shortcut","Ctrl or Alt combination; leave blank for the management key default",&old)? {
                if !value.trim().is_empty() && shortcut(&value).is_none() {return Err("Enter a Ctrl or Alt key combination. Ctrl+C/X/V are reserved for the selected pane.".into());}
                APP.with_borrow_mut(|s|s.as_mut().unwrap().doc[key]=value.trim().into());
            }
        }
        5256 | 5258 => {
            let Some(out) = transfer_ui::pick_path(h, &wide(ui_language::label("Choose a new workspace filename")), false)? else { return Ok(()) };
            APP.with_borrow_mut(|state| -> Result<(), String> {
                let a=state.as_mut().unwrap();
                let mixed=a.web_version || a.doc["panes"].as_array().unwrap().iter().any(|p|kind(p)=="web");
                export_workspace(&out,&a.doc,mixed)?;
                if cmd==5258 {
                    a.path=out.clone();
                    a.web_version=mixed;
                    a.saved=a.doc.clone();
                }
                let actual=if mixed {web_profile::sibling(&out)?} else {out};
                a.msg=format!("Saved workspace to {}", actual.display());
                Ok(())
            })?;
        }
        5257 => {
            let Some(input)=transfer_ui::pick_path(h,&wide(ui_language::label("Open a legacy workspace JSON or Qt host INI")),true)? else {return Ok(())};
            let companion=if input.extension().is_some_and(|v|v.eq_ignore_ascii_case("json")) {
                match unsafe {MessageBoxW(h,wide(ui_language::label("Also import host addresses from a companion Moonlight.ini?")).as_ptr(),wide(ui_language::label("Import workspace")).as_ptr(), ui_language::message_style(MB_YESNOCANCEL | MB_ICONQUESTION))}{
                    IDYES=>{let Some(file)=transfer_ui::pick_path(h,&wide(ui_language::label("Select companion Qt host INI")),true)? else {return Ok(())};Some(file)},
                    IDNO=>None,
                    _=>return Ok(()),
                }
            } else {None};
            let Some(dest)=transfer_ui::pick_path(h,&wide(ui_language::label("Save imported workspace to a new JSON file")),false)? else {return Ok(())};
            let doc=import_with_hosts(&input,&dest,companion.as_deref())?;
            let required=doc["migrationReport"]["requiresPairing"].as_array().map(Vec::len).unwrap_or(0);
            // A separate launch leaves the active sessions, credentials and unsaved document intact.
            let exe=std::env::current_exe().map_err(|e|e.to_string())?;
            let identity=APP.with_borrow(|s|s.as_ref().unwrap().identity.clone());
            let mut launch=std::process::Command::new(exe);
            if let Some(cache)=std::env::var_os("MOONLIGHT_BROWSER_CACHE_ROOT") {
                // CEF permits one running content process per root. The imported window
                // must not attach to the active window's cookie store or process singleton.
                let key=dest.canonicalize().map_err(|e|e.to_string())?;
                let digest=hex::encode(openssl::sha::sha256(key.as_os_str().as_encoded_bytes()));
                let cache=PathBuf::from(cache).join("imported-workspaces").join(digest);
                std::fs::create_dir_all(&cache).map_err(|e|e.to_string())?;
                launch.env("MOONLIGHT_BROWSER_CACHE_ROOT",cache);
            }
            launch.arg("--offline-start").arg("--profile").arg(&dest).arg("--identity-dir").arg(identity).spawn()
                .map_err(|e|format!("Imported to {}. Could not open the workspace: {e}",dest.display()))?;
            APP.with_borrow_mut(|s|s.as_mut().unwrap().msg=format!("Opened {} in another window. {required} pane assignments may need pairing.",dest.display()));
        }
        5259 => {
            let hidden=APP.with_borrow(|s|{
                let a=s.as_ref().unwrap(); let visible=leaves(&a.doc["layout"]);
                a.doc["panes"].as_array().unwrap().iter().filter_map(|p|p["id"].as_str()).filter(|id|!visible.iter().any(|v|v==id)).count()
            });
            if hidden==0{return Err("No hidden panes to remove.".into())}
            if unsafe {MessageBoxW(h,wide(&ui_language::label("Remove {count} hidden panes from this workspace draft?").replace("{count}", &hidden.to_string())).as_ptr(),wide(ui_language::label("Remove hidden panes")).as_ptr(),ui_language::message_style(MB_YESNO|MB_DEFBUTTON2))}==IDYES {
                APP.with_borrow_mut(|state|{
                    let a=state.as_mut().unwrap();let visible=leaves(&a.doc["layout"]);
                    a.doc["panes"].as_array_mut().unwrap().retain(|p|visible.iter().any(|id|p["id"]==id.as_str()));
                    reconcile(a);a.msg="Hidden panes removed. Save or discard the workspace draft.".into();
                });
            }
        }
        5246..=5248 => {
            let (key, values): (&str, &[&str]) = match cmd {
                5246 => ("theme", &["system", "light", "dark"]),
                5247 => ("font", &["system", "noto-sans-kr", "pretendard"]),
                _ => ("fontSize", &["12", "14", "16", "18", "20"]),
            };
            let title = ui_language::command(cmd, ["Color theme", "Interface font", "Text size"][cmd-5246]);
            let labels: Vec<_> = values.iter().map(|v|ui_language::label(v)).collect();
            if let Some(i) = dialog_template::select(h,&labels,title,title,ui_language::label("Apply"),ui_language::label("Cancel"),ui_language::rtl())? {
                let v = values[i];
                APP.with_borrow_mut(|s| -> Result<(), String> {
                    let a = s.as_mut().unwrap();
                    if a.doc["appearance"].is_null() {
                        a.doc["appearance"] = serde_json::json!({});
                    }
                    a.doc["appearance"]
                        .as_object_mut()
                        .ok_or("Invalid appearance settings")?
                        .insert(
                            key.into(),
                            if cmd == 5248 {
                                v.parse::<u32>().unwrap().into()
                            } else {
                                v.into()
                            },
                        );
                    Ok(())
                })?;
            }
        }
        5244 | 5245 => {
            let (address, dir, id) = APP.with_borrow(|s| -> Result<_, String> {
                let a = s.as_ref().unwrap();
                if a.host_report.is_some() {
                    return Err("A host request is in progress".into());
                }
                let p = a.doc["panes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["id"] == a.active)
                    .unwrap();
                let id = p["target"]["app"]
                    .as_str()
                    .or(p["app"].as_str())
                    .and_then(|s| s.parse::<u32>().ok());
                Ok((stream_address(a, &a.active)?, a.identity.clone(), id))
            })?;
            report_host_application(h, cmd, address, dir, id)?;
        }
        5250 => APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            if a.status_updates.is_some() {
                a.msg = "Host refresh already in progress.".into();
                return;
            }
            let addrs = sidebar::registry(&a.doc)
                .keys()
                .filter_map(|s| s.parse::<std::net::SocketAddr>().ok())
                .take(128)
                .collect::<Vec<_>>();
            if addrs.is_empty() {
                a.msg = "Register a host to check its status.".into();
                return;
            }
            refresh_hosts(a,&addrs);
            a.msg = "Checking registered hosts…".into();
        }),
        5229 => APP.with_borrow_mut(|s| scan_lan(s.as_mut().unwrap())),
        5230 => {
            let rows = APP.with_borrow(|s| s.as_ref().unwrap().found_hosts.clone());
            if rows.is_empty() {
                return Err(
                    "Search the local network first. No hosts have been discovered.".into(),
                );
            }
            let labels = rows
                .iter()
                .map(|(n, a)| format!("{n} · {a}"))
                .collect::<Vec<_>>();
            let choice = choose_menu_item(h, &labels)?;
            if choice > 0 {
                let (name, addr) = &rows[choice as usize - 1];
                APP.with_borrow_mut(|s| -> Result<(), String> {
                    let a = s.as_mut().unwrap();
                    set_host(a, *addr)?;
                    let record = &mut a.doc["registeredHosts"][addr.to_string()];
                    if record["name"].as_str().unwrap_or("").is_empty() {
                        record["name"] = name.clone().into();
                    }
                    Ok(())
                })?;
            }
        }
        5226 | 5227 => settings_ui::edit_settings(h, cmd == 5227)?,
        5228 => settings_ui::behavior(h)?,
        5220 => {
            let (ids, labels, selected, mixed) = APP.with_borrow(|s| {
                let a = s.as_ref().unwrap();
                let ids = leaves(&a.doc["layout"]);
                let labels = ids
                    .iter()
                    .map(|id| {
                        let pane = a.doc["panes"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .find(|p| p["id"] == id.as_str())
                            .unwrap();
                        let label = pane["name"]
                            .as_str()
                            .filter(|name| !name.is_empty())
                            .unwrap_or(kind(pane));
                        let address = stream_address(a, id)
                            .ok()
                            .map(|addr| format!(" · {addr}"))
                            .unwrap_or_default();
                        format!("{id} · {label}{address}")
                    })
                    .collect();
                let selected = ids.iter().position(|id| id == &a.active).unwrap_or(0);
                (ids, labels, selected, a.browser_api.is_some())
            });
            if let Some((index, command)) = dialog::Workbench::choose(h, labels, selected, mixed)? {
                let id = ids.get(index).ok_or("Pane unavailable")?;
                APP.with_borrow_mut(|s| -> Result<(), String> {
                    let a = s.as_mut().unwrap();
                    if !leaves(&a.doc["layout"]).contains(id) {
                        return Err("Pane is no longer visible".into());
                    }
                    release_input(a);
                    a.active = id.clone();
                    Ok(())
                })?;
                unsafe {
                    PostMessageW(h, WM_COMMAND, command, 0);
                }
            }
        }
        5201 => {
            let initial = APP.with_borrow(|s| {
                let a = s.as_ref().unwrap();
                stream_address(a, &a.active)
                    .map(|addr| addr.to_string())
                    .unwrap_or_default()
            });
            if let Some(input) = dialog::prompt(
                h,
                "Add or change host",
                "Host name or IP address, optionally followed by :port",
                &initial,
            )? {
                let addr = resolve_entered_address(&input, 49589)?;
                APP.with_borrow_mut(|s| set_host(s.as_mut().unwrap(), addr))?;
            }
        }
        5202 => unsafe {PostMessageW(h,WM_KEYDOWN,VK_F5 as usize,0);},
        5204 => APP.with_borrow_mut(|state|{
            let a=state.as_mut().unwrap();let id=a.active.clone();connect_stream(a,&id)
        })?,
        5205 => APP.with_borrow_mut(|state|{
            let a=state.as_mut().unwrap();let id=a.active.clone();user_disconnect(a,&id);
        }),
        5203 | 5208 | 5252 => APP.with_borrow_mut(|s| -> Result<(), String> {
            let a = s.as_mut().unwrap();
            if a.lookup.is_some() {
                return Err("A host request is already in progress.".into());
            }
            if a.streams.contains_key(&a.active) {
                return Err("Disconnect this pane before changing its target.".into());
            }
            let discover = cmd == 5208;
            let original = stream_address(a, &a.active).ok();
            let address = if discover {
                std::net::SocketAddr::from((
                    [127, 0, 0, 1],
                    stream_address(a, &a.active)
                        .map(|a| a.port())
                        .unwrap_or(49589),
                ))
            } else {
                stream_address(a, &a.active)?
            };
            let pane = a.active.clone();
            let dir = a.identity.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let mut address = address;
                let result = if discover {
                    let mut ports = vec![address.port()];
                    for p in [49589, 47989] {
                        if !ports.contains(&p) {
                            ports.push(p);
                        }
                    }
                    let mut result = Err(String::from("No local Sunshine host found"));
                    for port in ports {
                        result = discovery::probe(port).map(|_| vec![]);
                        if result.is_ok() {
                            address.set_port(port);
                            break;
                        }
                    }
                    result
                } else {
                    control::applications(address, &dir).map_err(|e| e.to_string())
                };
                let _ = tx.send(Lookup {
                    offline:false,
                    connect_after: cmd == 5252,
                    pane,
                    address,
                    result,
                    discover,
                    original,
                });
            });
            a.lookup = Some(rx);
            a.msg = if discover {
                "Looking for Sunshine on this PC…"
            } else {
                "Loading applications from the paired host…"
            }
            .into();
            Ok(())
        })?,
        5218 | 5219 => {
            let (id, target) = APP.with_borrow(|s| -> Result<_, String> {
                let a = s.as_ref().unwrap();
                if a.browser_api.is_none()
                    || a.streams.contains_key(&a.active)
                    || a.sessions.running(&a.active)
                {
                    return Err("Choose a disconnected pane in the mixed workspace.".into());
                }
                let pane = a.doc["panes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["id"] == a.active)
                    .unwrap();
                Ok((a.active.clone(), pane["target"].clone()))
            })?;
            let url = if cmd == 5218 {
                let Some(url) = dialog::prompt(
                    h,
                    "Open browser in pane",
                    "HTTP or HTTPS address for a private browser pane",
                    target["url"].as_str().unwrap_or(""),
                )?
                else {
                    return Ok(());
                };
                Some(url)
            } else {
                None
            };
            APP.with_borrow_mut(|s| -> Result<(), String> {
                let a = s.as_mut().unwrap();
                let mut draft = a.doc.clone();
                let pane = draft["panes"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|p| p["id"] == id)
                    .ok_or("Pane was removed")?;
                if a.active != id || pane["target"] != target {
                    return Err("Pane changed. Select it again.".into());
                }
                if let Some(url) = url {
                    if kind(pane) == "stream" && pane["target"].is_object() {
                        pane["previousStreamTarget"] = pane["target"].clone();
                    }
                    pane["target"] = serde_json::json!({"kind":"web","url":url.trim()});
                    web_profile::validate_targets(&draft)?;
                } else {
                    if kind(pane) != "web" {
                        return Err("Select a browser pane first.".into());
                    }
                    let fields = pane.as_object_mut().unwrap();
                    fields.remove("target");
                    if let Some(previous) = fields.remove("previousStreamTarget").filter(|v| {
                        v.is_object() && v["kind"].as_str().unwrap_or("stream") == "stream"
                    }) {
                        fields.insert("target".into(), previous);
                    }
                }
                release_input(a);
                a.doc = draft;
                reconcile(a);
                a.msg = "Pane target changed. Press S to save.".into();
                Ok(())
            })?;
        }
        5215 => APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            let mut errors = Vec::new();
            let mut started = 0;
            for id in leaves(&a.doc["layout"]) {
                let pane = a.doc["panes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["id"] == id)
                    .unwrap();
                if kind(pane) != "stream" || a.streams.contains_key(&id) {
                    continue;
                }
                match connect_stream(a, &id) {
                    Ok(()) => started += 1,
                    Err(e) => errors.push(format!("{id}: {e}")),
                }
            }
            a.msg = format!(
                "Started {started} connection requests. {}",
                errors.join(" · ")
            );
        }),
        5216 => APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            for pane in a.doc["panes"].as_array().unwrap().clone() {
                user_disconnect(a, pane["id"].as_str().unwrap());
            }
            a.msg = "Disconnected all stream panes.".into();
        }),
        5217 => {
            let summary = APP.with_borrow(|s| {
                let a = s.as_ref().unwrap();
                let visible = leaves(&a.doc["layout"]);
                let mut lines = vec![a.msg.clone(), a.decoder_status.clone(), String::new()];
                for p in a.doc["panes"].as_array().unwrap() {
                    let id = p["id"].as_str().unwrap();
                    let status = if let Some(player) = a.streams.get(id) {
                        if player.surface.disconnected() {
                            "Disconnected"
                        } else if player.surface.interactive() {
                            "Streaming"
                        } else {
                            "Connecting"
                        }
                    } else if a.browsers.contains_key(id) {
                        "Browser open"
                    } else if a.sessions.running(id) {
                        "Fixture running"
                    } else {
                        "Idle"
                    };
                    let visibility = if visible.iter().any(|v| v == id) {
                        "visible"
                    } else {
                        "hidden"
                    };
                    lines.push(format!(
                        "{} · {} · {visibility} · {status}",
                        id,
                        p["name"].as_str().unwrap_or(kind(p))
                    ));
                }
                lines.join("\r\n")
            });
            unsafe {
                MessageBoxW(
                    h,
                    wide(&summary).as_ptr(),
                    wide(ui_language::label("Workspace status")).as_ptr(),
                    ui_language::message_style(MB_OK),
                );
            }
        }
        5249 | 5254 | 5255 => APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            if a.studio.enabled && cmd==5254{
                release_input(a);
                a.studio.page=if a.studio.page==studio::Page::Devices{studio::Page::Wall}else{studio::Page::Devices};
                return Ok(());
            }
            a.view.begin(grid_geometry(h,a,false),&a.doc);
            let i = usize::from(cmd != 5254);
            let mut rect = RECT::default();
            unsafe { GetClientRect(h,&mut rect); }
            let dpi = unsafe { GetDpiForWindow(h) }.max(96) as i32;
            let (left,right) = sidebar::visible_margins(rect.right,rect.bottom,dpi,false,a.panels);
            a.panels[i] = [left,right][i] == 0;
            if rect.right*96/dpi < 880 && a.panels[i] { a.panels[1-i] = false; }
            preferences::save_panels(&a.path,a.panels)
        })?,
        5253 => {
            let Some(value) =
                dialog::prompt(h, "Divider ratio", "First side percentage (1–99)", "50")?
            else {
                return Ok(());
            };
            let ratio = value
                .trim()
                .parse::<i32>()
                .ok()
                .filter(|p| (1..=99).contains(p))
                .ok_or("Enter a percentage from 1 to 99")?;
            APP.with_borrow_mut(|s| -> Result<(), String> {
                let a = s.as_mut().unwrap();
                let bars = geometry(h, a).bars;
                let mut best = None;
                for (path, index, _, _, _, _) in bars {
                    let mut node = &a.doc["layout"];
                    for k in &path {
                        node = &node["children"][*k];
                    }
                    if [index - 1, index]
                        .iter()
                        .any(|k| leaves(&node["children"][*k]).contains(&a.active))
                        && best
                            .as_ref()
                            .is_none_or(|(p, _): &(Vec<usize>, usize)| path.len() > p.len())
                    {
                        best = Some((path, index));
                    }
                }
                let (path, index) = best.ok_or("Split the selected pane first")?;
                resize(&mut a.doc["layout"], &path, index, 50, 50, ratio - 50);
                Ok(())
            })?;
        }
        5231 | 5232 => APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            independent_four(&mut a.doc, &a.active, cmd == 5231)
        })?,
        5233 => APP.with_borrow_mut(|s| balance(&mut s.as_mut().unwrap().doc["layout"])),
        5234 => {
            let hidden = APP.with_borrow(|s| {
                let a = s.as_ref().unwrap();
                let visible = leaves(&a.doc["layout"]);
                a.doc["panes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|p| {
                        let id = p["id"].as_str()?;
                        (!visible.iter().any(|v| v == id)).then(|| {
                            (
                                id.to_string(),
                                format!("{id}  {}", p["name"].as_str().unwrap_or("")),
                            )
                        })
                    })
                    .collect::<Vec<_>>()
            });
            if hidden.is_empty() {
                return Err("All panes are visible".into());
            }
            let i = choose_menu_item(h, &hidden.iter().map(|p| p.1.clone()).collect::<Vec<_>>())?;
            if i > 0 {
                let id = &hidden[i as usize - 1].0;
                APP.with_borrow_mut(|s| -> Result<(), String> {
                    let a = s.as_mut().unwrap();
                    restore_hidden(&mut a.doc, &a.active, id)?;
                    a.active = id.clone();
                    reconcile(a);
                    Ok(())
                })?;
            }
        }
        5239 => {
            if resolve_edits(h) {
                APP.with_borrow_mut(|s| {
                    s.as_mut().unwrap().msg = "Workspace edits resolved.".into()
                });
            }
        }
        5240 => APP.with_borrow_mut(|state| save_workspace(state.as_mut().unwrap()))?,
        5210 => {
            if let Some(name) = dialog::prompt(h, "Save named preset", "Preset name", "")? {
                let name = name.trim();
                if name.is_empty() || name.chars().any(char::is_control) {
                    return Err("Enter a preset name.".into());
                }
                APP.with_borrow_mut(|s| -> Result<(), String> {
                    let a = s.as_mut().unwrap();
                    edit(&mut a.doc, &a.active, 'P')?;
                    a.doc["presets"].as_array_mut().unwrap().last_mut().unwrap()["name"] =
                        name.into();
                    if a.studio.enabled{
                        save_workspace(a)?;
                        a.studio.error=format!("{name} 배치 저장 완료");
                    }else{a.msg = format!("Created preset {name}. Press S to save the workspace.");}
                    Ok(())
                })?;
            }
        }
        5211 | 5235..=5238 => {
            let entries = APP.with_borrow(|s| {
                let presets=&s.as_ref().unwrap().doc["presets"];
                presets.as_array()
                    .into_iter()
                    .flatten()
                    .map(|p| {
                        let id = p["id"].as_str().unwrap_or_default();
                        (id.to_owned(), p["name"].as_str().unwrap_or(id).to_owned(),moonlight_workspace::preset_label(presets,p,|n|ui_language::label(if n==1{"pane"}else{"panes"})))
                    })
                    .collect::<Vec<_>>()
            });
            if entries.is_empty() {
                return Err("Save a preset first.".into());
            }
            let labels = entries
                .iter()
                .map(|(_, _, label)| label.clone())
                .collect::<Vec<_>>();
            let choice = dialog_template::select(
                h,
                &labels.iter().map(String::as_str).collect::<Vec<_>>(),
                ui_language::label("Presets"),
                ui_language::label("Select preset"),
                ui_language::label("Apply"),
                ui_language::label("Cancel"),
                ui_language::rtl(),
            )?.map_or(0, |i| i + 1);
            if choice > 0 {
                let (id, name, _) = &entries[choice as usize - 1];
                if cmd == 5235 || cmd == 5237 {
                    let key = if cmd == 5235 { "name" } else { "shortcut" };
                    let initial = APP.with_borrow(|s| {
                        s.as_ref().unwrap().doc["presets"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .find(|p| p["id"] == id.as_str())
                            .and_then(|p| p[key].as_str())
                            .unwrap_or("")
                            .to_string()
                    });
                    let Some(value) = dialog::prompt(
                        h,
                        if cmd == 5235 {
                            "Rename preset"
                        } else {
                            "Preset shortcut"
                        },
                        if cmd == 5235 {
                            "Name"
                        } else {
                            "Shortcut, e.g. Ctrl+Alt+1. Clear to remove."
                        },
                        &initial,
                    )?
                    else {
                        return Ok(());
                    };
                    let value = value.trim();
                    if cmd == 5235 && value.is_empty() {
                        return Err("Enter a preset name".into());
                    }
                    if cmd == 5237 && !value.is_empty() && shortcut(value).is_none() {
                        return Err("Choose a shortcut with Ctrl or Alt and a letter, digit or function key. Clipboard shortcuts are reserved.".into());
                    }
                    return APP.with_borrow_mut(|s| -> Result<(), String> {
                        let a = s.as_mut().unwrap();
                        let ps = a.doc["presets"].as_array_mut().unwrap();
                        if cmd == 5237
                            && !value.is_empty()
                            && ps.iter().any(|p| {
                                p["id"] != id.as_str()
                                    && p["shortcut"].as_str().and_then(shortcut) == shortcut(value)
                            })
                        {
                            return Err("Another preset already uses that shortcut".into());
                        }
                        ps.iter_mut()
                            .find(|p| p["id"] == id.as_str())
                            .ok_or("Preset removed")?[key] = value.into();
                        Ok(())
                    });
                }
                if cmd == 5236 || cmd == 5238 {
                    let question = if cmd == 5236 {
                        ui_language::label("Delete preset {name}?").replace("{name}", &name)
                    } else {
                        ui_language::label("Replace the saved layout and pane settings of {name} with this workspace?").replace("{name}", &name)
                    };
                    if unsafe {
                        MessageBoxW(
                            h,
                            wide(&question).as_ptr(),
                            wide(ui_language::label("Presets")).as_ptr(),
                            ui_language::message_style(MB_YESNO | MB_DEFBUTTON2),
                        )
                    } != IDYES
                    {
                        return Ok(());
                    }
                    return APP.with_borrow_mut(|s| -> Result<(), String> {
                        let a = s.as_mut().unwrap();
                        let mut draft = a.doc.clone();
                        if cmd == 5236 {
                            draft["presets"]
                                .as_array_mut()
                                .unwrap()
                                .retain(|p| p["id"] != id.as_str());
                            if draft["activePreset"] == id.as_str() {
                                draft.as_object_mut().unwrap().remove("activePreset");
                            }
                        } else {
                            let layout = draft["layout"].clone();
                            let panes = draft["panes"].clone();
                            let defaults = draft
                                .get("defaults")
                                .cloned()
                                .unwrap_or(serde_json::json!({}));
                            let audio = draft["audioPolicy"].clone();
                            let p = draft["presets"]
                                .as_array_mut()
                                .unwrap()
                                .iter_mut()
                                .find(|p| p["id"] == id.as_str())
                                .ok_or("Preset removed")?;
                            p["layout"] = layout;
                            p["panes"] = panes;
                            p["defaults"] = defaults;
                            p["audioPolicy"] = audio;
                        }
                        validate(&draft)?;
                        a.doc = draft;
                        Ok(())
                    });
                }
                APP.with_borrow_mut(|s| -> Result<(), String> {
                    let a = s.as_mut().unwrap();
                    a.active = load_named_preset(&mut a.doc, &a.active, id)?;
                    reconcile(a);
                    a.studio.error=format!("{name} 배치 복원 완료");
                    a.msg = format!("Loaded preset {name}.");
                    Ok(())
                })?;
            }
        }
        5209 => APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            a.pending_pair = None;
            a.msg = "Pairing request closed. Use F5 to retry.".into();
        }),
        5206 | 5212..=5214 => APP.with_borrow_mut(|s| -> Result<(), String> {
            let a = s.as_mut().unwrap();
            let count = match cmd {
                5206 => 4,
                5212 => 1,
                5213 => 2,
                _ => 3,
            };
            a.active = apply_template(&mut a.doc, &a.active, count)?;
            reconcile(a);
            a.msg = format!("Applied {count}-pane layout. Press S to save.");
            Ok(())
        })?,
        5207 => unsafe {
            MessageBoxW(
                h,
                wide(SHORTCUTS).as_ptr(),
                wide("Workspace shortcuts").as_ptr(),
                MB_OK,
            );
        },
        _ => {}
    }
    Ok(())
}
fn choose_menu_item(h: HWND, labels: &[String]) -> Result<i32, String> {
    let selected = unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return Err("Selection menu unavailable".into());
        }
        for (i, title) in labels.iter().enumerate() {
            AppendMenuW(
                menu,
                MF_STRING,
                i + 1,
                wide(&title.replace("&", "&&")).as_ptr(),
            );
        }
        let mut pt = POINT { x: 8, y: 8 };
        ClientToScreen(h, &mut pt);
        let choice = TrackPopupMenu(
            menu,
            TPM_RETURNCMD
                | TPM_NONOTIFY
                | if ui_language::rtl() {
                    TPM_LAYOUTRTL | TPM_RIGHTALIGN
                } else {
                    0
                },
            pt.x,
            pt.y,
            0,
            h,
            null(),
        );
        DestroyMenu(menu);
        choice
    };
    Ok(selected)
}
fn finish_lookup(h: HWND, lookup: Lookup) -> Result<(), String> {
    let apps = lookup.result.map_err(|e| {
        format!(
            "{}: {e}. Check the host address and pairing, then retry.",
            lookup.address
        )
    })?;
    if lookup.discover {
        return APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            if a.active != lookup.pane || stream_address(a, &a.active).ok() != lookup.original {
                return Err("Pane selection changed. Repeat discovery.".into());
            }
            set_host(a, lookup.address)
        });
    }
    if !APP.with_borrow(|s| {
        let a = s.as_ref().unwrap();
        a.active == lookup.pane && stream_address(a, &a.active) == Ok(lookup.address)
    }) {
        return Err("Pane changed. Request the application list again.".into());
    }
    if apps.is_empty() {
        return Err("The host listed no applications.".into());
    }
    let key = lookup.address.to_string();
    APP.with_borrow_mut(|state| {
        let a = state.as_mut().unwrap();
        if a.doc["cachedApplications"].is_null() {
            a.doc["cachedApplications"] = serde_json::json!({});
        }
        if let Some(cache) = a.doc["cachedApplications"].as_object_mut() {
            cache.insert(key.clone(), serde_json::json!(apps));
        }
    });
    let prefs =
        APP.with_borrow(|s| s.as_ref().unwrap().doc["applicationPreferences"][&key].clone());
    if let Some((choice, prefs)) = dialog::applications(
        h,
        &apps,
        &prefs,
        lookup.address,
        APP.with_borrow(|s| s.as_ref().unwrap().identity.clone()),
        lookup.offline,
    )? {
        APP.with_borrow_mut(|s| -> Result<(), String> {
            let a = s.as_mut().unwrap();
            if a.active != lookup.pane || stream_address(a, &a.active)? != lookup.address {
                return Err("Pane changed. Request the application list again.".into());
            }
            if a.doc["applicationPreferences"].is_null() {
                a.doc["applicationPreferences"] = serde_json::json!({});
            }
            a.doc["applicationPreferences"]
                .as_object_mut()
                .ok_or("Invalid application preference list")?
                .insert(key, prefs);
            if let Some(index) = choice {
                let (id, title) = &apps[index];
                let pane = a.doc["panes"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|p| p["id"] == a.active)
                    .unwrap();
                pane.as_object_mut().unwrap().remove("chooseApplication");
                pane["app"] = id.to_string().into();
                if pane["target"].is_object() {
                    pane["target"]["app"] = pane["app"].clone();
                }
                a.msg = format!("{} · {title} · Press F8 to connect.", a.active);
                if lookup.connect_after {
                    let active = a.active.clone();
                    connect_stream(a, &active)?;
                }
            }
            Ok(())
        })?;
    }
    Ok(())
}
pub fn run(
    browser_api: Option<BrowserApi>,
    open_profile: Option<OpenProfile>,
) -> Result<(), String> {
    let mut args = std::env::args_os().skip(1).peekable();
    let workspace_entry = args.peek().is_some_and(|arg| arg == "workspace");
    if workspace_entry {
        args.next();
    }
    let stream_target = if args.peek().is_some_and(|s| s == "stream") {
        args.next();
        let host = args
            .next()
            .and_then(|s| s.into_string().ok())
            .ok_or("Usage: stream HOST[:PORT] APP")?;
        let app = args
            .next()
            .and_then(|s| s.into_string().ok())
            .ok_or("Usage: stream HOST[:PORT] APP")?;
        Some((resolve_entered_address(&host, 47989)?, app))
    } else {
        None
    };
    let mut path = PathBuf::from("moonlight-native.json");
    let mut import = None;
    let mut qt_hosts = None;
    let mut identity = None;
    let mut connect_visible = false;
    let mut smoke = false;
    let mut surface_parent = None;
    let mut quiet_start = false;
    let mut trusted_profile = false;
    while let Some(opt) = args.next() {
        match opt.to_str() {
            Some("--pair" | "--applist" | "--describe-app" | "--capture-app") => {
                let addr = args
                    .next()
                    .and_then(|s| s.to_str()?.parse().ok())
                    .ok_or("expected IP:HTTP_PORT")?;
                let profile = args
                    .next()
                    .map(PathBuf::from)
                    .ok_or("expected identity directory")?;
                let app = if opt == "--describe-app" || opt == "--capture-app" {
                    Some(
                        args.next()
                            .and_then(|v| v.to_str()?.parse::<u32>().ok())
                            .ok_or("expected app ID")?,
                    )
                } else {
                    None
                };
                let capture = if opt == "--capture-app" {
                    Some(PathBuf::from(
                        args.next().ok_or("expected new capture directory")?,
                    ))
                } else {
                    None
                };
                if args.next().is_some() {
                    return Err("unexpected argument".into());
                }
                moonlight_workspace::control::command(
                    opt == "--pair",
                    addr,
                    &profile,
                    app,
                    capture.as_deref(),
                )
                .map_err(|e| e.to_string())?;
                return Ok(());
            }
            Some("--probe-local") => {
                let port = args
                    .next()
                    .and_then(|s| s.to_str()?.parse().ok())
                    .ok_or("missing port")?;
                println!("{}", moonlight_workspace::discovery::probe(port)?);
                return Ok(());
            }
            Some("--fixture-worker") => {
                moonlight_workspace::session::fixture();
                return Ok(());
            }
            Some("--iced-surface") => {
                let raw = args
                    .next()
                    .and_then(|s| s.to_str()?.parse::<usize>().ok())
                    .ok_or("Missing Iced parent window")?;
                let parent = raw as HWND;
                if !workspace_entry || unsafe { IsWindow(parent) } == 0 {
                    return Err("Invalid Iced surface parent".into());
                }
                surface_parent = Some(parent);
            }
            Some("--identity-dir") => {
                identity = Some(PathBuf::from(
                    args.next().ok_or("expected identity directory")?,
                ))
            }
            Some("--connect-visible") => connect_visible = true,
            Some("--web-profile") => trusted_profile = true,
            Some("--profile") => path = args.next().ok_or("missing profile")?.into(),
            Some("--import") => import = Some(PathBuf::from(args.next().ok_or("missing import")?)),
            Some("--qt-hosts") => {
                qt_hosts = Some(PathBuf::from(args.next().ok_or("missing Qt host INI")?))
            }
            Some("--offline-start") => quiet_start = true,
            Some("--smoke") => smoke = true,
            _ => return Err("unknown argument".into()),
        }
    }
    if qt_hosts.is_some() && import.is_none() {
        return Err("--qt-hosts requires --import".into());
    }
    if import.is_some() && path.exists() {
        return Err("import requires a new destination profile".into());
    }
    let scratch = if stream_target.is_some() {
        Some(tempfile::tempdir().map_err(|e| e.to_string())?)
    } else {
        None
    };
    if let Some(dir) = &scratch {
        if import.is_some() || qt_hosts.is_some() || trusted_profile {
            return Err("Stream launch cannot import or promote a workspace.".into());
        }
        identity.get_or_insert_with(|| path.with_extension("identity"));
        path = dir.path().join("stream.json");
    }
    let web_version = import.is_none()
        && browser_api.is_some()
        && web_profile::sibling(&path)?
            .try_exists()
            .map_err(|e| e.to_string())?;
    if trusted_profile && (!web_version || open_profile.is_none()) {
        return Err(
            "--web-profile requires the v2 browser bootstrap and an existing v2 sibling".into(),
        );
    }
    let imported = import.is_some();
    let mut doc = if let Some((address, requested)) = stream_target {
        let identity = identity.as_ref().unwrap();
        let apps = control::applications(address, identity).map_err(|e| e.to_string())?;
        let (id, _) = apps
            .iter()
            .find(|(id, name)| requested == id.to_string() || requested == *name)
            .ok_or("Application is not listed by the paired host")?;
        let current = control::current_application(address, identity).map_err(|e| e.to_string())?;
        if current != 0 && current != *id {
            let name = apps
                .iter()
                .find(|(a, _)| *a == current)
                .map(|(_, n)| n.clone())
                .unwrap_or_else(|| current.to_string());
            let ask = format!(
                "Quit {name} on {address} and start {requested}? Unsaved remote work may be lost."
            );
            if unsafe {
                MessageBoxW(
                    null_mut(),
                    wide(&ask).as_ptr(),
                    wide("Start remote application").as_ptr(),
                    MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
                )
            } != IDYES
            {
                return Ok(());
            }
            control::quit_selected_application(address, identity, current)
                .map_err(|e| e.to_string())?;
        }
        let mut doc = fresh();
        doc["panes"][0]["host"] = address.to_string().into();
        doc["panes"][0]["app"] = id.to_string().into();
        connect_visible = true;
        doc
    } else if let Some(src) = import {
        import_with_hosts(&src, &path, qt_hosts.as_deref())?
    } else if web_version {
        web_profile::load(&path)?
    } else if path.try_exists().map_err(|e| e.to_string())? {
        load(&path)?
    } else {
        fresh()
    };
    settings_ui::repair_localized_settings(&mut doc);
    ui_language::initialize(doc["language"].as_str().unwrap_or("system"));
    let message = if doc["migrationReport"].is_object() {
        format!(
            "{} imported pane assignments require pairing with a new identity. Press F5 to pair. See migrationReport for unresolved hosts.",
            doc["migrationReport"]["requiresPairing"]
                .as_array()
                .map_or(0, Vec::len)
        )
    } else if imported {
        "Imported layout, pane settings and presets. Pair each host with F5 when using a new identity.".into()
    } else {
        if ui_language::korean() { "PC를 선택하거나 추가하세요.".into() }
        else { "Select or add a PC.".into() }
    };
    let connect_visible =
        connect_visible || (!smoke && !imported && !quiet_start && doc["connectOnOpen"] == true);

    let decoder_probe =
        (!smoke && doc["configurationWarnings"] != false).then(playback::HardwareProbe::start);
    APP.set(Some(App {
        studio: studio::init(&path,!smoke && !doc["panes"].as_array().into_iter().flatten().any(|p|kind(p)=="web")),
        decoder_probe_state: if decoder_probe.is_some() { "checking" } else { "disabled" },
        decoder_probe,
        decoder_status: String::new(),
        active: {
            let visible = leaves(&doc["layout"]);
            visible
                .iter()
                .find(|id| doc["activePane"] == id.as_str())
                .unwrap_or(&visible[0])
                .clone()
        },
        last_browser_focus: None,
        lookup: None,
        pending_pair: None,
        host_report: None,
        lan_lookup: None,
        found_hosts: vec![],
        menu_requests: 0,
        content_presses: 0,
        checking_hosts: Default::default(),
        host_states: Default::default(),
        running_apps: Default::default(),
        keep_awake: false,
        panels: preferences::read_panels(&path),
        view: Default::default(),
        hidden_menu: None,
        status_updates: None,
        host_names: Default::default(),
        last_scan: None,
        background_discovery: !smoke && !imported && !quiet_start,
        embedded: surface_parent.is_some(),
        transfer: None,
        relative_mouse: None,
        system_capture: None,
        controllers: Default::default(),
        presence: Default::default(),
        touchpad: Default::default(),
        captured_keys: Default::default(),
        one_chord: false,
        hover_target: None,
        capture_input: None,
        fullscreen: None,
        browsers: Default::default(),
        browser_api,
        open_profile,
        trusted_profile,
        web_version,
        apply_after_stop: Default::default(),
        retry_at: Default::default(),
        retiring: Vec::new(),
        streams: Default::default(),
        identity: identity.unwrap_or_else(|| path.with_extension("identity")),
        saved: doc.clone(),
        doc,
        path,
        msg: message,
        sessions: Supervisor::default(),
        live_keys: Default::default(),
        presenter: Default::default(),
        drag: None,
        pane_drag: None,
        ime: false,
    }));
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst = GetModuleHandleW(null());
        let name = wide("Moonlight Rust Workspace");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd),
            hInstance: inst,
            lpszClassName: name.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            style: CS_HREDRAW | CS_VREDRAW,
            ..zeroed()
        };
        if RegisterClassW(&wc) == 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let h = CreateWindowExW(
            0,
            name.as_ptr(),
            wide("Selene").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            960,
            700,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        if h.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        transfer_ui::menu(h, browser_api.is_some());
        let mut sidebar = sidebar::Sidebar::create(h)?;
        APP.with_borrow(|s| sidebar.update(h, s.as_ref().unwrap()));
        let launch = APP.with_borrow(|s| {
            s.as_ref().unwrap().doc["launchWindow"]
                .as_str()
                .unwrap_or("windowed")
                .to_owned()
        });
        if let Some(parent) = surface_parent {
            let menu = GetMenu(h);
            SetMenu(h, null_mut());
            APP.with_borrow_mut(|s| s.as_mut().unwrap().hidden_menu = Some(menu));
            SetWindowLongPtrW(
                h,
                GWL_STYLE,
                (WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS) as isize,
            );
            SetParent(h, parent);
            if GetParent(h) != parent {
                return Err("Could not attach the native content surface".into());
            }
            SetWindowPos(
                h,
                null_mut(),
                0,
                0,
                1,
                1,
                SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_NOZORDER,
            );
        } else {
            ShowWindow(
                h,
                if smoke {
                    SW_SHOWNOACTIVATE
                } else if launch == "maximized" {
                    SW_SHOWMAXIMIZED
                } else {
                    SW_SHOW
                },
            );
            if !smoke && launch == "borderless" {
                let style = GetWindowLongPtrW(h, GWL_STYLE);
                SetWindowLongPtrW(
                    h,
                    GWL_STYLE,
                    (style & !(WS_OVERLAPPEDWINDOW as isize)) | WS_POPUP as isize,
                );
                SetWindowPos(
                    h,
                    null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }
            if !smoke && launch == "fullscreen" {
                APP.with_borrow_mut(|s| fullscreen(h, s.as_mut().unwrap()));
            }
        }
        UpdateWindow(h);
        SetTimer(h, 1, 33, None);
        APP.with_borrow_mut(|s| sync_browsers(h, s.as_mut().unwrap()));
        if connect_visible {
            APP.with_borrow_mut(|s| {
                let a = s.as_mut().unwrap();
                for id in leaves(&a.doc["layout"]) {
                    if !a.doc["panes"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|p| p["id"] == id && kind(p) == "stream")
                    {
                        continue;
                    }
                    if let Err(e) = connect_stream(a, &id) {
                        a.msg = e;
                    }
                }
            });
        }
        let entry = CreateWindowExW(
            0,
            wide("EDIT").as_ptr(),
            wide("").as_ptr(),
            WS_CHILD | WS_BORDER | ES_AUTOHSCROLL as u32,
            12,
            25,
            380,
            28,
            h,
            null_mut(),
            inst,
            null(),
        );
        if entry.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        SendMessageW(entry, 0x00c5, 256, 0);
        if smoke {
            PostMessageW(h, WM_KEYDOWN, VK_F2 as usize, 0);
            PostMessageW(entry, WM_CHAR, '한' as usize, 0);
            PostMessageW(entry, WM_KEYDOWN, VK_F2 as usize, 0);
            PostMessageW(h, WM_IME_STARTCOMPOSITION, 0, 0);
            PostMessageW(h, WM_KEYDOWN, 'H' as usize, 0);
            PostMessageW(h, WM_IME_ENDCOMPOSITION, 0, 0);
            PostMessageW(h, WM_KEYDOWN, 'V' as usize, 1 << 30);
            for c in ['H', 'V'] {
                PostMessageW(h, WM_KEYDOWN, c as usize, 0);
            }
            let mut client = zeroed();
            GetClientRect(h, &mut client);
            let dpi = GetDpiForWindow(h).max(96) as i32;
            let (left, right) = APP.with_borrow(|s| sidebar::visible_margins(client.right,client.bottom,dpi,false,s.as_ref().unwrap().panels));
            let x = left + (client.right - left - right) / 2;
            let y = client.bottom / 3;
            let point = |x: i32| ((y << 16) | x) as isize;
            PostMessageW(h, WM_LBUTTONDOWN, 1, point(x));
            PostMessageW(h, WM_MOUSEMOVE, 1, point(x + 60));
            PostMessageW(h, WM_LBUTTONUP, 0, point(x + 60));
            for c in ['P', 'M', 'R', 'X', 'S'] {
                PostMessageW(h, WM_KEYDOWN, c as usize, 0);
            }
            PostMessageW(h, WM_CLOSE, 0, 0);
        }
        let mut library = library::Library::create(h)?;
        studio::create(h);
        let in_studio=||APP.with_borrow(|s|s.as_ref().is_some_and(|a|a.studio.enabled));
        if in_studio(){sidebar.suspend(h);InvalidateRect(h,null(),0);}
        if !in_studio() && !workspace_entry && !smoke && !connect_visible && launch != "fullscreen" {
            library.open(h);
        }
        let mut bridge = surface_parent.map(|_| iced_surface::Surface::new());
        // Keep polling input and network work at 33 ms. A static workspace needs
        // no frame until its visible state changes or Windows exposes it.
        let mut last_status = String::new();
        let mut input_press: Option<(String, u64, bool)> = None;
        let mut stream_state = Vec::new();
        let mut m = zeroed();
        let mut pending = std::collections::VecDeque::new();
        loop {
            let status = if let Some(next) = pending.pop_front() {
                m = next;
                1
            } else {
                GetMessageW(&mut m, null_mut(), 0, 0)
            };
            if status < 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            if status == 0 {
                break;
            }
            if m.hwnd == h && m.message == WM_APP + 182 {
                use std::sync::atomic::Ordering;
                APP.with_borrow(|slot| {
                    let a = slot.as_ref().unwrap();
                    let panes = geometry(h, a).panes;
                    let visible = !library.visible() && IsIconic(GetAncestor(h, GA_ROOT)) == 0;
                    for (id, player) in &a.streams {
                        // Drain hidden panes too so restoring a pane cannot strand its wakeup.
                        if player.surface.frame_pending.swap(false, Ordering::AcqRel)
                            && visible
                            && (a.studio.enabled || panes.iter().any(|(key,_)|key==id))
                        {
                            if a.studio.enabled {InvalidateRect(h,null(),0); continue;}
                            let pane=&panes.iter().find(|(key,_)|key==id).unwrap().1;
                            let r = content_rect(h, *pane);
                            let area = RECT {
                                left: r.x,
                                top: r.y,
                                right: r.x + r.w,
                                bottom: r.y + r.h,
                            };
                            InvalidateRect(h, &area, 0);
                        }
                    }
                });
                continue;
            }
            // With both panels closed Tab cycles panes. Keep command search reachable
            // from the library and workspace without consuming remote or Shift+F10.
            if bridge.is_none()
                && m.message == WM_KEYDOWN
                && m.wParam == VK_F10 as usize
                && (m.hwnd == h || IsChild(h, m.hwnd) != 0)
                && [VK_SHIFT, VK_CONTROL, VK_MENU].iter().all(|k| GetKeyState((*k).into()) >= 0)
                && APP.with_borrow(|s| s.as_ref().is_some_and(|a| a.capture_input.is_none() && !a.ime))
            {
                if m.lParam & (1 << 30) == 0 {
                    PostMessageW(h, WM_APP + 116, 5300, 0);
                }
                continue;
            }
            if m.hwnd == h && m.message == WM_APP + 116 && m.wParam == 5269 {
                library.open(h);
                APP.with_borrow_mut(|s|{
                    let a=s.as_mut().unwrap();
                    a.studio.target.clear();
                    if std::mem::take(&mut a.studio.add)&&!sidebar::registry(&a.doc).is_empty(){
                        PostMessageW(h,WM_APP+180,104,0);
                    }
                });
                continue;
            }
            if m.hwnd == h && m.message == WM_APP + 116 && (5270..=5272).contains(&m.wParam) {
                if let Err(e) = library.workspace_action(m.wParam) {
                    APP.with_borrow_mut(|s| s.as_mut().unwrap().msg = e);
                }
                continue;
            }
            if library.message(h, &m) {
                continue;
            }
            if m.message == WM_KEYDOWN
                && m.wParam == VK_ESCAPE as usize
                && m.hwnd != entry
                && IsChild(h, m.hwnd) != 0
            {
                SetFocus(h);
                continue;
            }
            if m.hwnd == h && m.message == WM_TIMER {
                APP.with_borrow_mut(|s| {
                    let a=s.as_mut().unwrap();
                    a.view.observe_input(a.capture_input.is_some(),&a.doc);
                    if a.view.ticking(){InvalidateRect(h,null(),0);}
                });
                if let Some(bridge) = bridge.as_mut() {
                    bridge.tick(h);
                }
                APP.with_borrow_mut(|s|studio::sync(h,s.as_mut().unwrap(),!library.visible()));
                if library.visible() || bridge.is_some() || in_studio() {
                    sidebar.suspend(h)
                } else {
                    APP.with_borrow(|s| sidebar.update(h, s.as_ref().unwrap()));
                }
                let report = APP.with_borrow_mut(|s| {
                    let a = s.as_mut().unwrap();
                    let value = a.host_report.as_ref()?.try_recv().ok()?;
                    a.host_report = None;
                    Some(value)
                });
                if let Some((title, result)) = report {
                    let (text, icon) = match result {
                        Ok(v) => (v, MB_ICONINFORMATION),
                        Err(e) => (e, MB_ICONWARNING),
                    };
                    MessageBoxW(
                        h,
                        wide(&text).as_ptr(),
                        wide(ui_language::label(&title)).as_ptr(),
                        ui_language::message_style(MB_OK | icon),
                    );
                }

                let ready = APP.with_borrow_mut(|s| {
                    let a = s.as_mut().unwrap();
                    let value = a.lookup.as_ref()?.try_recv().ok()?;
                    a.lookup = None;
                    Some(value)
                });
                if let Some(lookup) = ready
                    && let Err(e) = finish_lookup(h, lookup)
                {
                    APP.with_borrow_mut(|s| s.as_mut().unwrap().msg = e);
                }
            }
            if m.hwnd == h && m.message == system_keys::FORWARD {
                if system_keys::Capture::current(m.lParam)
                    && GetForegroundWindow() == GetAncestor(h, GA_ROOT)
                {
                    let mut key = m;
                    key.message = if m.wParam & (1 << 16) == 0 {
                        WM_KEYDOWN
                    } else {
                        WM_KEYUP
                    };
                    key.wParam = m.wParam & 0xffff;
                    key.lParam = 1;
                    APP.with_borrow_mut(|s| {
                        route_input(h, &key, s.as_mut().unwrap());
                    });
                }
                continue;
            }
            if m.hwnd == h && m.message == WM_APP + 116 {
                let result =
                    if m.wParam==5279 {
                        let cmd=APP.with_borrow(|s|if s.as_ref().unwrap().view.temporary.is_some(){5278}else{5277});
                        host_command(h,cmd)
                    } else if (5302..=5315).contains(&m.wParam) || (5273..=5275).contains(&m.wParam) {
                        sidebar.inspector_action(h, m.wParam)
                    } else if [5300, 5301].contains(&m.wParam) {
                        library.workspace_action(m.wParam)
                    } else if (5221..=5225).contains(&m.wParam)
                        || (5241..=5243).contains(&m.wParam)
                        || m.wParam == 5251
                    {
                        sidebar.manage(h, m.wParam)
                    } else {
                        host_command(h, m.wParam)
                    };
                if let Err(e) = result {
                    APP.with_borrow_mut(|s| {let a=s.as_mut().unwrap();a.studio.error=e.clone();a.msg=e;});
                }
                if !in_studio() && bridge.is_none() && matches!(m.wParam,5249|5254|5255|5276..=5279) {
                    APP.with_borrow(|s|sidebar.update(h,s.as_ref().unwrap()));
                }
                InvalidateRect(h, null(), 0);
                continue;
            }
            if m.hwnd == h && m.message == WM_APP + 113 {
                if let Err(e) = start_transfer(h, m.wParam) {
                    APP.with_borrow_mut(|s| s.as_mut().unwrap().msg = e);
                }
                InvalidateRect(h, null(), 0);
                continue;
            }
            if m.message == WM_TIMER
                && m.hwnd == h
                && let Some(api) = browser_api
            {
                PUMP_MESSAGES.set(Some(std::mem::take(&mut pending)));
                (api.pump)();
                pending = PUMP_MESSAGES.take().unwrap_or_default();
                APP.with_borrow_mut(|s| sync_browsers(h, s.as_mut().unwrap()));
            }
            if m.message == WM_KEYDOWN
                && m.wParam == VK_TAB as usize
                && m.hwnd != entry
                && GetParent(m.hwnd) == h
                && (5201..=5406).contains(&GetDlgCtrlID(m.hwnd))
            {
                let next =
                    GetNextDlgTabItem(h, m.hwnd, i32::from(GetKeyState(VK_SHIFT.into()) < 0));
                if !next.is_null() {
                    SetFocus(next);
                }
                continue;
            }
            if m.hwnd == h
                && m.message == WM_KEYDOWN
                && m.wParam == VK_F4 as usize
                && IsWindowVisible(GetDlgItem(h, 5405)) != 0
            {
                SetFocus(GetDlgItem(h, 5405));
                continue;
            }
            if m.hwnd == h
                && !APP.with_borrow(|s| s.as_ref().is_some_and(|a| a.one_chord))
                && preset_shortcut(h, &m)
            {
                continue;
            }
            if !library.visible() && studio::message(h,&m){continue;}
            if !in_studio() && (bridge.is_none() || APP.with_borrow(|s|s.as_ref().is_some_and(|a|a.view.moving()))) && m.hwnd == h && !library.visible()
                && matches!(m.message, WM_LBUTTONDOWN | WM_LBUTTONUP)
            {
                let x = m.lParam as i16 as i32;
                let y = (m.lParam >> 16) as i16 as i32;
                let consumed = APP.with_borrow_mut(|slot| {
                    let a = slot.as_mut().unwrap();
                    let hit = geometry(h,a).panes.iter().any(|(id,r)| {
                        *id == a.active && input_control(h,*r).contains(x,y)
                    });
                    if m.message == WM_LBUTTONUP {
                        if let Some((id,generation,release)) = input_press.take() {
                            if hit && id == a.active && a.streams.get(&id).is_some_and(|p|p.generation == generation) {
                                if release { release_input(a); }
                                else if let Err(e) = start_remote_input(h,a) { a.msg = e; }
                            }
                            return true;
                        }
                    } else {
                        input_press = None;
                        if hit && let Some(p) = a.streams.get(&a.active).filter(|p|p.surface.interactive()) {
                            input_press = Some((a.active.clone(), p.generation, a.capture_input.is_some()));
                            return true;
                        }
                    }
                    false
                });
                if consumed {
                    SetFocus(h);
                    InvalidateRect(h,null(),0);
                    continue;
                }
            }
            if bridge.is_some() && m.hwnd == h && m.message == WM_LBUTTONDOWN {
                APP.with_borrow_mut(|slot| {
                    let a = slot.as_mut().unwrap();
                    let (x,y)=(m.lParam as i16 as i32,(m.lParam >> 16) as i16 as i32);
                    if geometry(h,a).panes.iter().any(|(id,r)| {
                        let slot = content_rect(h,*r);
                        a.streams.get(id).map_or(slot, |p| visible_rect(slot, &p.surface)).contains(x,y)
                    }) {
                        a.content_presses = a.content_presses.wrapping_add(1);
                    }
                });
                SetFocus(h);
            }
            if m.hwnd == h && APP.with_borrow_mut(|s| route_input(h, &m, s.as_mut().unwrap())) {
                if m.message == WM_KEYDOWN && matches!(m.wParam as u16, VK_ESCAPE | VK_F9) {
                    InvalidateRect(h, null(), 0);
                }
                if m.message == WM_INPUT {
                    DefWindowProcW(h, m.message, m.wParam, m.lParam);
                }
                continue;
            }
            if m.hwnd == h
                && m.message == WM_KEYDOWN
                && m.wParam == u32::from('L') as usize
                && m.lParam & (1 << 30) == 0
                && APP.with_borrow(|s| !s.as_ref().unwrap().ime)
                && !resolve_edits(h)
            {
                continue;
            }
            if m.hwnd == h && m.message == WM_KEYDOWN && m.wParam == VK_F2 as usize {
                let value = APP.with_borrow(|s| {
                    let a = s.as_ref().unwrap();
                    let p = a.doc["panes"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["id"] == a.active)
                        .unwrap();
                    wide(p["name"].as_str().unwrap_or(""))
                });
                SetWindowPos(entry,HWND_TOP,12,12,380,32,SWP_NOACTIVATE);
                SetWindowTextW(entry, value.as_ptr());
                ShowWindow(entry, SW_SHOW);
                SetFocus(entry);
                continue;
            }
            if IsWindowVisible(entry) != 0
                && ((m.hwnd == entry
                    && m.message == WM_KEYDOWN
                    && [VK_F2 as usize, VK_ESCAPE as usize].contains(&m.wParam))
                    || (m.hwnd == h && m.message == WM_LBUTTONDOWN))
            {
                if !(m.message == WM_KEYDOWN && m.wParam == VK_ESCAPE as usize) {
                    let mut buf = [0u16; 257];
                    let len = GetWindowTextW(entry, buf.as_mut_ptr(), 257);
                    APP.with_borrow_mut(|s| {
                        let a = s.as_mut().unwrap();
                        let p = a.doc["panes"]
                            .as_array_mut()
                            .unwrap()
                            .iter_mut()
                            .find(|p| p["id"] == a.active)
                            .unwrap();
                        p["name"] = String::from_utf16_lossy(&buf[..len as usize]).into();
                    });
                }
                ShowWindow(entry, SW_HIDE);
                SetFocus(h);
                if m.hwnd == entry {
                    continue;
                }
            }
            if m.hwnd == h
                && matches!(
                    m.message,
                    WM_KEYDOWN | WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_TIMER
                )
            {
                let repaint = APP.with_borrow_mut(|s| {
                    let a = s.as_mut().unwrap();
                    if m.message == WM_MOUSEMOVE && a.drag.is_none()
                        && a.hidden_menu.is_none()
                        && !(a.fullscreen.is_some() && a.doc["focusFollowsMouse"] == true)
                    {
                        return false;
                    }
                    if let Err(e) = handle(h, &m, a) {
                        a.msg = e;
                    }
                    if let Some(job) = &a.transfer
                        && job.pane != a.active
                    {
                        job.cancel();
                    }
                    let mut changed = false;
                    if m.message == WM_TIMER {
                        let current: Vec<_> = a.streams.values().map(|p| {
                            p.surface.frame_window.store(h as usize, std::sync::atomic::Ordering::Release);
                            (p.generation, p.surface.interactive(), p.finished())
                        }).collect();
                        changed = stream_state != current;
                        stream_state = current;
                    }
                    if changed || m.message != WM_TIMER || !a.live_keys.is_empty()
                        || a.msg != last_status
                    {
                        last_status.clone_from(&a.msg);
                        true
                    } else {
                        false
                    }
                });
                if m.message == WM_LBUTTONDOWN {
                    SetCapture(h);
                }
                if m.message == WM_LBUTTONUP {
                    ReleaseCapture();
                }
                if repaint && !library.visible() {
                    InvalidateRect(h, null(), 0);
                }
            }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        APP.set(None);
    }
    Ok(())
}
fn main() {
    if let Err(e) = run(None, None) {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
