// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use super::*;
use std::net::SocketAddr;

const HOST_LIST: i32 = 5401;
const HOST_TITLE: i32 = 5402;
const PANE_TITLE: i32 = 5403;
const PANE_DETAIL: i32 = 5404;
const SEARCH: i32 = 5405;
const FILTER: i32 = 5406;

const CONTROLS: &[(i32, &str, &str, u32)] = &[
    (5277,"BUTTON","Two panes",WS_TABSTOP),
    (5278,"BUTTON","Restore layout",WS_TABSTOP),
    (5300, "BUTTON", "View", WS_TABSTOP),
    (5301, "BUTTON", "Settings", WS_TABSTOP),
    (5302, "BUTTON", "Pane settings", WS_TABSTOP),
    (5303, "BUTTON", "Common settings", WS_TABSTOP),
    (5304, "BUTTON", "Presets", WS_TABSTOP),
    (5305, "BUTTON", "Host actions", WS_TABSTOP),
    (5306, "BUTTON", "Advanced settings", WS_TABSTOP),
    (5307, "BUTTON", "Target and application", WS_TABSTOP),
    (5308, "BUTTON", "Use common default", WS_TABSTOP),
    (5309, "BUTTON", "Use common default", WS_TABSTOP),
    (5310, "BUTTON", "Use common default", WS_TABSTOP),
    (5311, "BUTTON", "5 Mbps", WS_TABSTOP),
    (5312, "BUTTON", "10 Mbps", WS_TABSTOP),
    (5313, "BUTTON", "20 Mbps", WS_TABSTOP),
    (5314, "BUTTON", "50 Mbps", WS_TABSTOP),
    (5315, "msctls_trackbar32", "", WS_TABSTOP),
    (5316, "STATIC", "Resolution", 0),
    (5317, "STATIC", "FPS", 0),
    (5318, "STATIC", "Bitrate", 0),
    (
        5319,
        "STATIC",
        "Changing quality and applying it reconnects this pane.",
        0,
    ),
    (5320, "STATIC", "Registered hosts", 0),
    (5321, "STATIC", "Discovered hosts", 0),
    (5229, "BUTTON", "Scan now", WS_TABSTOP),
    (5230, "BUTTON", "Manage", WS_TABSTOP),
    (5210, "BUTTON", "Save named preset", WS_TABSTOP),
    (5211, "BUTTON", "Load named preset", WS_TABSTOP),
    (5235, "BUTTON", "Rename preset", WS_TABSTOP),
    (5236, "BUTTON", "Delete preset", WS_TABSTOP),
    (5270, "BUTTON", "Edit layout", WS_TABSTOP),
    (5271, "BUTTON", "Presets", WS_TABSTOP),
    (5272, "BUTTON", "Transfer", WS_TABSTOP),
    (5215, "BUTTON", "Connect all panes", WS_TABSTOP),
    (5273, "BUTTON", "Resolution", WS_TABSTOP),
    (5274, "BUTTON", "Frame rate", WS_TABSTOP),
    (5275, "BUTTON", "Video bitrate (kbps)", WS_TABSTOP),
    (5267, "BUTTON", "Save and apply", WS_TABSTOP),
    (5269, "BUTTON", "Host and application library", WS_TABSTOP),
    (5254, "BUTTON", "Hosts", WS_TABSTOP),
    (5255, "BUTTON", "Pane settings", WS_TABSTOP),
    (HOST_TITLE, "STATIC", "Connection target", 0),
    (
        SEARCH,
        "EDIT",
        "",
        WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32,
    ),
    (FILTER, "COMBOBOX", "", WS_TABSTOP | CBS_DROPDOWNLIST as u32),
    (
        HOST_LIST,
        "LISTBOX",
        "",
        WS_TABSTOP
            | WS_VSCROLL
            | LBS_NOTIFY as u32
            | LBS_OWNERDRAWFIXED as u32
            | LBS_HASSTRINGS as u32
            | LBS_NOINTEGRALHEIGHT as u32,
    ),
    (5221, "BUTTON", "Assign to pane", WS_TABSTOP),
    (5251, "BUTTON", "Connect host", WS_TABSTOP),
    (5222, "BUTTON", "+ Add host", WS_TABSTOP),
    (5223, "BUTTON", "Rename…", WS_TABSTOP),
    (5224, "BUTTON", "Favorite", WS_TABSTOP),
    (5225, "BUTTON", "Unregister…", WS_TABSTOP),
    (PANE_TITLE, "STATIC", "Selected pane", 0),
    (PANE_DETAIL, "STATIC", "", 0x80 /* SS_NOPREFIX */),
    (5203, "BUTTON", "Applications…", WS_TABSTOP),
    (5202, "BUTTON", "Pair with PIN", WS_TABSTOP),
    (5204, "BUTTON", "Connect this pane", WS_TABSTOP),
    (5205, "BUTTON", "Disconnect", WS_TABSTOP),
    (5217, "BUTTON", "Status…", WS_TABSTOP),
    (5227, "BUTTON", "Pane settings…", WS_TABSTOP),
    (5220, "BUTTON", "Connection workbench…", WS_TABSTOP),
];

pub fn registry(doc: &Value) -> serde_json::Map<String, Value> {
    if let Some(map) = doc["registeredHosts"].as_object() {
        return map.clone();
    }
    let mut hosts = serde_json::Map::new();
    for p in doc["panes"].as_array().into_iter().flatten() {
        if kind(p) != "stream" {
            continue;
        }
        let Some(host) = p["target"]["host"].as_str().or(p["host"].as_str()) else {
            continue;
        };
        if let Ok(addr) = parse_address(host, 47989) {
            hosts
                .entry(addr.to_string())
                .or_insert_with(|| serde_json::json!({"name":p["name"].as_str().unwrap_or(""),"wakeMac":p["wakeMac"],"legacyHostId":p["legacyHostId"],"hostname":p["name"]}));
        }
    }
    hosts
}

pub fn remember(doc: &mut Value, address: SocketAddr) {
    let mut hosts = registry(doc);
    hosts
        .entry(address.to_string())
        .or_insert_with(|| serde_json::json!({}));
    doc["registeredHosts"] = hosts.into();
}

#[derive(Default)]
pub struct Sidebar {
    tab: usize,
    target_open: bool,
    advanced_open: bool,
    hosts: Vec<(SocketAddr, String)>,

    bounds: (i32, i32, i32, bool, [bool;2]),
}
pub fn margins(width: i32, height: i32, dpi: i32, fullscreen: bool, panel: u8) -> (i32, i32) {
    if dpi <= 0 || fullscreen || height < 360 * dpi / 96 {
        return (0, 0);
    }
    match width * 96 / dpi {
        w if w >= 880 => (160 * dpi / 96, 272 * dpi / 96),
        w if w >= 640 => (176 * dpi / 96, 0),
        _ if panel == 1 => (width, 0),
        _ if panel == 2 => (0, width),
        _ => (0, 0),
    }
}
pub fn visible_margins(w:i32, h:i32, dpi:i32, hidden:bool, panels:[bool;2]) -> (i32,i32) {
    let compact = if panels[0] {1} else if panels[1] {2} else {0};
    let (left,right) = margins(w,h,dpi,hidden,compact);
    if dpi <= 0 || hidden || h < 360*dpi/96 {return (0,0);}
    if (640..880).contains(&(w*96/dpi)) && compact == 2 { return (0,272*dpi/96); }
    // 226 logical pixels of content plus the same 6 px gutter as Iced.
    let left=if w*96/dpi>=880 {232*dpi/96}else{left};
    (if panels[0] {left} else {0}, if panels[1] {right} else {0})
}
unsafe fn child(h: HWND, id: i32) -> HWND {
    unsafe { GetDlgItem(h, id) }
}
pub(super) fn text_of(h: HWND) -> String {
    unsafe {
        let mut buf = vec![0; (GetWindowTextLengthW(h).clamp(0, 512) + 1) as usize];
        let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..n as usize])
    }
}
// The unthemed direct EXE does not paint EM_SETCUEBANNER. Draw only the
// unfocused, empty state and leave the native edit/IME and caret untouched.
pub(super) unsafe extern "system" fn search_hint(h: HWND, msg:u32, w:usize, l:isize, id:usize, _:usize)->isize {
    use windows_sys::Win32::UI::Shell::{DefSubclassProc,RemoveWindowSubclass};
    unsafe {
        if msg==WM_NCDESTROY {RemoveWindowSubclass(h,Some(search_hint),id);}
        let result=DefSubclassProc(h,msg,w,l);
        if matches!(msg,WM_SETFOCUS|WM_KILLFOCUS) {InvalidateRect(h,null(),1);}
        if matches!(msg,WM_PAINT|WM_PRINTCLIENT) && GetFocus()!=h && GetWindowTextLengthW(h)==0 {
            let dc=if msg==WM_PRINTCLIENT {w as HDC}else{GetDC(h)};
            if !dc.is_null() {
                let saved=SaveDC(dc);
                let mut r=RECT::default();
                GetClientRect(h,&mut r);
                let paper=CreateSolidBrush(appearance::color(5));
                FillRect(dc,&r,paper);
                DeleteObject(paper);
                SetBkMode(dc,TRANSPARENT as i32);
                SetTextColor(dc,appearance::color(7));
                SelectObject(dc,appearance::small());
                r.left+=9*GetDpiForWindow(h) as i32/96;
                let label=if ui_language::korean(){"이름 또는 주소 검색"}else{ui_language::label("Search hosts")};
                DrawTextW(dc,wide(label).as_ptr(),-1,&mut r,DT_SINGLELINE|DT_VCENTER|DT_END_ELLIPSIS|DT_NOPREFIX);
                RestoreDC(dc,saved);
                if msg==WM_PAINT {ReleaseDC(h,dc);}
            }
        }
        result
    }
}
pub fn draw_button(item: &windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT) -> bool {
    if item.CtlID == HOST_LIST as u32 {
        if item.itemID == u32::MAX {
            return true;
        }
        unsafe {
            let len = SendMessageW(item.hwndItem, LB_GETTEXTLEN, item.itemID as usize, 0);
            if !(0..=2048).contains(&len) {
                return true;
            }
            let mut buf = vec![0u16; len as usize + 1];
            SendMessageW(
                item.hwndItem,
                LB_GETTEXT,
                item.itemID as usize,
                buf.as_mut_ptr() as isize,
            );
            let text = String::from_utf16_lossy(&buf[..len as usize]);
            let r = item.rcItem;
            FillRect(item.hDC, &r, appearance::brush(0));
            let dpi = GetDpiForWindow(item.hwndItem) as i32;
            let scale=|n:i32|n*dpi/96;
            let mut card = r;
            card.bottom-=scale(8);
            let selected = item.itemState & 1 != 0;
            let focused = item.itemState & 16 != 0 && GetFocus()==item.hwndItem;
            let fill=appearance::color(if selected {9}else{0});
            library::rounded(item.hDC,card,fill,if focused {appearance::color(2)}else{fill},scale(6),scale(2));
            let old=SelectObject(item.hDC,appearance::symbol_font());
            SetBkMode(item.hDC, TRANSPARENT as i32);
            SetTextColor(item.hDC,appearance::color(3));
            let (name,state)=text.rsplit_once('\t').unwrap_or((&text,""));
            let mut label=card;
            label.left+=scale(10);
            label.right-=scale(8);
            label.top+=scale(9);
            label.bottom=label.top+scale(24);
            let flags=DT_SINGLELINE|DT_VCENTER|DT_END_ELLIPSIS|DT_NOPREFIX;
            DrawTextW(item.hDC,wide("\u{e7f4}").as_ptr(),-1,&mut label,flags);
            label.left+=scale(28);
            SelectObject(item.hDC,appearance::font());
            DrawTextW(item.hDC,wide(name).as_ptr(),-1,&mut label,flags);
            label.left-=scale(28);
            label.top+=scale(25);
            label.bottom=card.bottom-scale(8);
            SelectObject(item.hDC,appearance::small());
            let status=if selected {format!("{} · {state}",if ui_language::korean(){"선택"}else{"Selected"})}else{state.to_string()};
            DrawTextW(item.hDC,wide(&status).as_ptr(),-1,&mut label,flags);
            SelectObject(item.hDC, old);
        }
        return true;
    }
    if !CONTROLS
        .iter()
        .any(|c| c.0 == item.CtlID as i32 && c.1 == "BUTTON")
    {
        return false;
    }
    unsafe {
        let r = item.rcItem;
        let pressed = item.itemState & 1 != 0;
        let focus = item.itemState & 16 != 0;
        if item.CtlID == 5269 {
            appearance::navigation(item.hDC,r,false,false,&text_of(item.hwndItem),focus);
            return true;
        }
        if matches!(item.CtlID,5277|5278|5300|5301){
            let dc=item.hDC;
            let dpi=GetDpiForWindow(item.hwndItem) as i32;
            let scale=|v:i32|v*dpi/96;
            let active=GetWindowLongPtrW(item.hwndItem,GWLP_USERDATA)!=0;
            let bg=appearance::color(if active || pressed {9}else{0});
            library::rounded(dc,r,bg,if focus {appearance::color(2)}else{bg},scale(6),scale(2));
            let old=SelectObject(dc,appearance::font());
            SetBkMode(dc,TRANSPARENT as i32);
            SetTextColor(dc,appearance::color(3));
            let mut label=r;
            if matches!(item.CtlID,5277|5278) {
                let rows=if item.CtlID==5277 {1}else{2};
                let color=appearance::color(if active {2}else{3});
                for y in 0..rows {for x in 0..2 {
                    let left=scale(12+11*x);
                    let top=scale(9+9*y);
                    library::rounded(dc,RECT{left,top,right:left+scale(9),bottom:top+scale(if rows==1 {16}else{7})},color,color,0,1);
                }}
                label.left=scale(40);
            }else{
                SelectObject(dc,appearance::symbol_font());
                label.left=scale(13);
                DrawTextW(dc,wide(if item.CtlID==5300 {"\u{e721}"}else{"\u{e713}"}).as_ptr(),-1,&mut label,DT_VCENTER|DT_SINGLELINE);
                SelectObject(dc,appearance::font());
                label.left=scale(36);
            }
            if item.CtlID!=5301 {DrawTextW(dc,wide(&text_of(item.hwndItem)).as_ptr(),-1,&mut label,DT_SINGLELINE|DT_VCENTER|DT_END_ELLIPSIS);}
            SelectObject(dc,old);
            return true;
        }
        let primary = item.CtlID == 5204;
        let disabled = IsWindowEnabled(item.hwndItem) == 0;
        let tool = matches!(item.CtlID,5254|5255|5270|5279|5300|5301);
        let face = appearance::color(if disabled {
            1
        } else if primary {
            2
        } else if pressed {
            9
        } else if tool {
            5
        } else {
            0
        });
        let check = matches!(item.CtlID, 5308..=5310);
        let tab = matches!(item.CtlID, 5302..=5304);
        if check || tab {
            FillRect(item.hDC, &r, appearance::brush(0));
            if tab && GetWindowLongPtrW(item.hwndItem, GWLP_USERDATA) != 0 {
                let mut bar = r;
                bar.top = bar.bottom - 3;
                FillRect(item.hDC, &bar, appearance::brush(2));
            }
        } else {
            FillRect(item.hDC, &r, appearance::brush(0));
            library::rounded(
                item.hDC,
                r,
                face,
                if focus { appearance::color(3) } else { face },
                6,
                if focus { 2 } else { 1 },
            );
        }
        let selected = primary && !disabled;
        let old = SelectObject(item.hDC, appearance::font());
        SetBkMode(item.hDC, TRANSPARENT as i32);
        SetTextColor(item.hDC, appearance::color(if selected { 4 } else { 3 }));
        let mut label = r;
        label.left += if check || item.CtlID==5305 { 9 } else { 4 };
        label.right -= 4;
        if matches!(item.CtlID,5254|5255) && label.right-label.left >= 96 {
            let previous=SelectObject(item.hDC,appearance::symbol_font());
            DrawTextW(item.hDC,wide(if item.CtlID==5254 {"\u{e8d4}"}else{"\u{e946}"}).as_ptr(),-1,&mut label,DT_VCENTER|DT_SINGLELINE);
            SelectObject(item.hDC,previous);
            label.left+=18*GetDeviceCaps(item.hDC,LOGPIXELSX as i32).max(96)/96;
        }
        DrawTextW(
            item.hDC,
            wide(&text_of(item.hwndItem)).as_ptr(),
            -1,
            &mut label,
            (if check || item.CtlID==5305 { DT_LEFT } else { DT_CENTER })
                | DT_VCENTER
                | DT_SINGLELINE
                | DT_END_ELLIPSIS
                | DT_NOPREFIX,
        );
        SelectObject(item.hDC, old);
    }
    true
}
impl Sidebar {
    pub fn create(h: HWND) -> Result<Self, String> {
        unsafe {
            use windows_sys::Win32::UI::Controls::{
                ICC_BAR_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx,
            };
            InitCommonControlsEx(&INITCOMMONCONTROLSEX {
                dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_BAR_CLASSES,
            });
            for &(id, class, text, style) in CONTROLS {
                let item = CreateWindowExW(
                    if ui_language::rtl() {
                        WS_EX_RTLREADING | WS_EX_RIGHT | WS_EX_LEFTSCROLLBAR
                    } else {
                        0
                    },
                    wide(class).as_ptr(),
                    wide(ui_language::label(text)).as_ptr(),
                    WS_CHILD
                        | style
                        | if class == "BUTTON" {
                            BS_OWNERDRAW as u32
                        } else {
                            0
                        },
                    0,
                    0,
                    0,
                    0,
                    h,
                    id as usize as _,
                    GetModuleHandleW(null()),
                    null(),
                );
                if item.is_null() {
                    return Err(std::io::Error::last_os_error().to_string());
                }
                SendMessageW(
                    item,
                    WM_SETFONT,
                    GetStockObject(DEFAULT_GUI_FONT) as usize,
                    0,
                );
            }
            windows_sys::Win32::UI::Shell::SetWindowSubclass(child(h,SEARCH),Some(search_hint),1,0);
            for filter in [
                "All hosts",
                "Favorites",
                "Connected",
                "Online",
                "Offline",
                "Discovered",
            ] {
                SendMessageW(
                    child(h, FILTER),
                    CB_ADDSTRING,
                    0,
                    wide(ui_language::label(filter)).as_ptr() as isize,
                );
            }
            SendMessageW(child(h, FILTER), CB_SETCURSEL, 0, 0);
            SendDlgItemMessageW(
                h,
                5315,
                windows_sys::Win32::UI::Controls::TBM_SETRANGE,
                1,
                (150 << 16) | 1,
            );
            Ok(Self::default())
        }
    }
    pub fn suspend(&mut self, h: HWND) {
        if self.bounds.0 == 0 {
            return;
        }
        unsafe {
            for &(id, _, _, _) in CONTROLS {
                ShowWindow(child(h, id), SW_HIDE);
            }
        }
        self.bounds = Default::default();
    }
    pub fn update(&mut self, h: HWND, a: &App) {
        unsafe {
            let mut client: RECT = zeroed();
            GetClientRect(h, &mut client);
            let dpi = GetDpiForWindow(h).max(96) as i32;
            appearance::sync(h, &a.doc);
            let bounds = (
                client.right,
                client.bottom,
                dpi,
                a.fullscreen.is_some() || a.hidden_menu.is_some(),
                a.panels,
            );
            if self.bounds != bounds {
                self.bounds = bounds;
                let (left,right) = visible_margins(bounds.0,bounds.1,dpi,bounds.3,bounds.4);
                let scale = |n: i32| n * dpi / 96;
                let narrow = bounds.0 * 96 / dpi < 640 && !bounds.3;
                for &(id, _, _, _) in CONTROLS {
                    ShowWindow(child(h, id), SW_HIDE);
                }
                let wd = bounds.0 * 96 / dpi;
                if !bounds.3 {
                    let tools = if narrow {
                        vec![
                            (5270, 4, 98),
                            (5271, 106, 64),
                            (5300, wd - 135, 62),
                            (5301, wd - 69, 64),
                        ]
                    } else {
                        let mut items=vec![(5269,118,104),(5300,wd-145,85),(5301,wd-52,44)];
                        if wd>=840 {items.push((5254,wd-255,102));}
                        items
                    };
                    for (id, x, w) in tools {
                        SetWindowPos(
                            child(h, id),
                            null_mut(),
                            scale(x),
                            scale(if narrow { 32 } else { 11 }),
                            scale(w),
                            scale(if narrow { 29 } else { 32 }),
                            SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
                        );
                    }
                }
                for (i, id) in [5254, 5255].into_iter().enumerate() {
                    let item = child(h, id);
                    if narrow {
                        let width = (bounds.0 - scale(24)) / 2;
                        SetWindowPos(
                            item,
                            null_mut(),
                            scale(8)
                                + (width + scale(8))
                                    * (if ui_language::rtl() { 1 - i } else { i }) as i32,
                            scale(68),
                            width,
                            scale(28),
                            SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
                        );
                    }
                    let opened = if i == 0 { left > 0 } else { right > 0 };
                    let caption = match (i,opened,ui_language::korean()) {
                        (0,true,true) => "PC 목록 접기",
                        (0,false,true) => "PC 목록 열기",
                        (_,true,true) => "칸 상세 접기",
                        (_,false,true) => "칸 상세 열기",
                        (0,true,false) => "Hide PCs",
                        (0,false,false) => "Show PCs",
                        (_,true,false) => "Hide details",
                        (_,false,false) => "Show details",
                    };
                    SetWindowTextW(item,wide(if i==0 && !narrow && ui_language::korean() {"PC 목록"}else{caption}).as_ptr());
                }
                SetWindowTextW(child(h,5269),wide(if ui_language::korean() {"PC 연결"} else {"Connect  F3"}).as_ptr());
                SetWindowTextW(child(h,5300),wide(if ui_language::korean() {"명령"} else {"Commands"}).as_ptr());
                SetWindowTextW(child(h,5270),wide(if ui_language::korean() {"배치 편집"} else {"Layout"}).as_ptr());
                let place = |id: i32, is_left: bool, top: i32, height: i32| {
                    let col = if is_left { left } else { right };
                    let x = if is_left != ui_language::rtl() {
                        0
                    } else {
                        bounds.0 - col
                    };
                    let ctl = child(h, id);
                    if col > 0 {
                        SetWindowPos(
                            ctl,
                            null_mut(),
                            x + scale(8),
                            scale(if narrow { top + 36 } else { top }),
                            col - scale(16),
                            scale(height),
                            SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                        );
                    } else {
                        ShowWindow(ctl, SW_HIDE);
                    }
                };
                let height = bounds.1 * 96 / dpi - if narrow { 36 } else { 0 };
                let ko=ui_language::korean();
                SetWindowTextW(child(h,HOST_TITLE),wide(if ko {"내 PC"}else{"Computers"}).as_ptr());
                SetWindowTextW(child(h,5222),wide(if ko {"+ PC 추가"}else{"+ Add PC"}).as_ptr());
                SetWindowTextW(child(h,5305),wide(if ko {"PC 관리  ⋯"}else{"Manage PC"}).as_ptr());
                let hosts=|id,x,y,w,ht|{
                    let ctl=child(h,id);
                    if left>0 {
                        let base=if ui_language::rtl(){bounds.0-left}else{0};
                        SetWindowPos(ctl,null_mut(),base+scale(x),scale(y+if narrow{44}else{0}),scale(w),scale(ht),SWP_NOZORDER|SWP_NOACTIVATE|SWP_SHOWWINDOW);
                    }
                };
                let width=left*96/dpi-26;
                hosts(HOST_TITLE,18,72,width-90,30);
                hosts(5222,18+width-88,68,88,34);
                hosts(SEARCH,18,109,width,39);
                let end=(height-86).max(221);
                hosts(HOST_LIST,18,156,width,end-156);
                SendDlgItemMessageW(h,HOST_LIST,LB_SETITEMHEIGHT,0,scale(72) as isize);
                hosts(5305,18,end+4,width,34);
                SendMessageW(child(h,HOST_TITLE),WM_SETFONT,appearance::heading() as usize,1);
                SendMessageW(child(h,SEARCH),WM_SETFONT,appearance::font() as usize,1);
                SendMessageW(child(h,SEARCH),0x00d3,3,(8<<16)|8);
                place(PANE_TITLE, false, 71, 24);
                place(PANE_DETAIL, false, 99, 31);
                let right_x = if ui_language::rtl() {
                    0
                } else {
                    bounds.0 - right
                };
                let tw = (right - scale(16)) / 3;
                if right > 0 {
                    for (i, id) in [5302, 5303, 5304].into_iter().enumerate() {
                        SetWindowPos(
                            child(h, id),
                            null_mut(),
                            right_x + scale(8) + i as i32 * tw,
                            scale(if narrow { 169 } else { 133 }),
                            tw,
                            scale(34),
                            SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
                        );
                    }
                }
                if self.tab == 2 {
                    for (i, id) in [5211, 5210, 5235, 5236, 5271].into_iter().enumerate() {
                        place(id, false, 178 + i as i32 * 42, 36);
                    }
                } else {
                    let mut y = 180;
                    if self.tab == 0 {
                        place(5204, false, y, 37);
                        place(5205, false, y + 44, 36);
                        place(5319, false, y + 89, 38);
                        y += 135;
                    }
                    for (i, (label, check, choice)) in
                        [(5316, 5308, 5273), (5317, 5309, 5274), (5318, 5310, 5275)]
                            .into_iter()
                            .enumerate()
                    {
                        place(label, false, y, 20);
                        y += 23;
                        if self.tab == 0 {
                            place(check, false, y, 23);
                            y += 25;
                        }
                        place(choice, false, y, 36);
                        y += 43;
                        if i == 2 {
                            place(5315, false, y, 25);
                            y += 28;
                            if right > 0 {
                                for (j, id) in [5311, 5312, 5313, 5314].into_iter().enumerate() {
                                    let col = (right - scale(20)) / 2;
                                    SetWindowPos(
                                        child(h, id),
                                        null_mut(),
                                        right_x + scale(8) + (j % 2) as i32 * (col + scale(4)),
                                        scale(
                                            y + (j / 2) as i32 * 36 + if narrow { 36 } else { 0 },
                                        ),
                                        col,
                                        scale(32),
                                        SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
                                    );
                                }
                            }
                            y += 76;
                        }
                    }
                    place(5306, false, y, 34);
                    y += 37;
                    if self.advanced_open {
                        place(5227, false, y, 32);
                        place(5267, false, y + 36, 32);
                        y += 74;
                    }
                    place(5307, false, y, 34);
                    if self.target_open {
                        for (i, id) in [5221, 5203, 5202, 5217].into_iter().enumerate() {
                            place(id, false, y + 37 + i as i32 * 35, 31);
                        }
                    }
                }
                RedrawWindow(
                    h,
                    null(),
                    null_mut(),
                    RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
                );
            }
            let count=leaves(&a.doc["layout"]).len();
            let show=!bounds.3 && bounds.0*96/dpi>=840 && count>2;
            for (id,x,active,num) in [(5277,374,a.view.temporary.is_some() && leaves(a.view.layout(&a.doc)).len()==2,2),(5278,462,a.view.temporary.is_none(),count)]{
                let ctl=child(h,id);
                let label=if ui_language::korean(){format!("{num}칸")}else{format!("{num}")};
                if show && (IsWindowVisible(ctl)==0 || GetWindowLongPtrW(ctl,GWLP_USERDATA)!=active as isize || text_of(ctl)!=label) {
                    SetWindowLongPtrW(ctl,GWLP_USERDATA,active as isize);
                    SetWindowTextW(ctl,wide(&label).as_ptr());
                    SetWindowPos(ctl,null_mut(),x*dpi/96,10*dpi/96,80*dpi/96,34*dpi/96,SWP_NOACTIVATE|SWP_NOZORDER|SWP_SHOWWINDOW);
                    InvalidateRect(ctl,null(),0);
                }else if !show && IsWindowVisible(ctl)!=0 {ShowWindow(ctl,SW_HIDE);}
            }
            let query = text_of(child(h, SEARCH)).to_lowercase();
            let filter = SendMessageW(child(h, FILTER), CB_GETCURSEL, 0, 0);
            let mut inventory = registry(&a.doc);
            for (name, addr) in &a.found_hosts {
                inventory
                    .entry(addr.to_string())
                    .or_insert_with(|| serde_json::json!({"name":name,"discovered":true}));
            }
            let entries = inventory
                .into_iter()
                .filter_map(|(key, meta)| {
                    let addr = key.parse::<SocketAddr>().ok()?;
                    let favorite = meta["favorite"] == true;
                    let name = meta["name"].as_str().unwrap_or("");
                    let mut label = if name.is_empty() {
                        key.clone()
                    } else {
                        name.to_owned()
                    };
                    if favorite {
                        label.insert_str(0, "★ ");
                    }
                    let connected = a.streams.iter().any(|(id, p)| {
                        p.surface.interactive() && stream_address(a, id) == Ok(addr)
                    });
                    let online = a.host_states.get(&addr).copied();
                    let discovered = a.found_hosts.iter().any(|(_, ip)| ip == &addr);
                    let status = if connected {
                        "Connected"
                    } else {
                        match online {
                            Some(true) => "online",
                            Some(false) => "offline",
                            None if discovered => "discovered",
                            None => "unchecked",
                        }
                    };
                    label.push_str(&format!("\t{}", if connected && ui_language::korean(){"연결됨"}else{ui_language::label(status)}));
                    let matches = key.to_lowercase().contains(&query) || label.to_lowercase().contains(&query)
                        || ["hostname", "legacyHostId"].iter().any(|key| {
                            meta[key]
                                .as_str()
                                .is_some_and(|s| s.to_lowercase().contains(&query))
                        })
                        || a.host_names.get(&addr).is_some_and(|(name, id)| {
                            name.to_lowercase().contains(&query)
                                || id.to_lowercase().contains(&query)
                        });
                    ((match filter {
                        1 => favorite,
                        2 => connected,
                        3 => connected || online == Some(true),
                        4 => !connected && online == Some(false),
                        5 => discovered,
                        _ => true,
                    }) && matches)
                        .then_some((addr, label))
                })
                .collect::<Vec<_>>();
            if entries != self.hosts {
                let list = child(h, HOST_LIST);
                let top = SendMessageW(list, LB_GETTOPINDEX, 0, 0);
                let prev = self
                    .hosts
                    .get(SendMessageW(list, LB_GETCURSEL, 0, 0) as usize)
                    .map(|p| p.0).or_else(||stream_address(a,&a.active).ok());
                SendMessageW(list, LB_RESETCONTENT, 0, 0);
                for (_, name) in &entries {
                    SendMessageW(list, LB_ADDSTRING, 0, wide(name).as_ptr() as isize);
                }
                if !entries.is_empty() {
                    SendMessageW(
                        list,
                        LB_SETCURSEL,
                        entries.iter().position(|p| Some(p.0) == prev).unwrap_or(0),
                        0,
                    );
                }
                if top > 0 && prev.is_some_and(|addr| entries.iter().any(|p| p.0 == addr)) {
                    SendMessageW(list, LB_SETTOPINDEX, top as usize, 0);
                }
                self.hosts = entries;
            }
            let set = |id: i32, text: String| {
                let ctl = child(h, id);
                if text_of(ctl) != text {
                    SetWindowTextW(ctl, wide(&text).as_ptr());
                }
            };
            let ids = leaves(&a.doc["layout"]);
            let ordinal = ids.iter().position(|id| id == &a.active).unwrap_or(0) + 1;
            set(
                PANE_TITLE,
                format!("{} {ordinal}", ui_language::label("Pane")),
            );
            let live = a
                .streams
                .get(&a.active)
                .is_some_and(|p| p.surface.interactive());
            let target = stream_address(a, &a.active).ok();
            let online = target
                .and_then(|addr| a.host_states.get(&addr).copied());
            set(
                PANE_DETAIL,
                format!(
                    "{} · {}",
                    ui_language::label(if target.is_none() {
                        "No host assigned"
                    } else if live || online == Some(true) {
                        "Online"
                    } else if online == Some(false) {
                        "Offline"
                    } else {
                        "unchecked"
                    }),
                    ui_language::label(if live { "Connected" } else { "Disconnected" })
                ),
            );
            set(
                5251,
                format!(
                    "{} {ordinal} · {}",
                    ui_language::label("Pane"),
                    ui_language::label("Connect")
                ),
            );
            set(
                5321,
                format!(
                    "{}   {}",
                    if ui_language::korean() { "검색된 PC" } else { ui_language::label("Discovered hosts") },
                    a.found_hosts.len()
                ),
            );
            let Some(p) = a.doc["panes"]
                .as_array()
                .and_then(|p| p.iter().find(|p| p["id"] == a.active))
            else {
                return;
            };
            let key = connection_key(&a.doc, p);
            let common = self.tab == 1;
            let opts = stream_settings::StreamSettings::from_options(if common {
                &a.doc["defaults"]
            } else {
                &key[5]
            });
            for (i, (name, value)) in [
                ("resolution", format!("{} × {}", opts.width, opts.height)),
                ("fps", opts.fps.to_string()),
                ("bitrate", format!("{} Mbps", opts.bitrate / 1000)),
            ]
            .into_iter()
            .enumerate()
            {
                set(5273 + i as i32, format!("{value}   ▾"));
                let inherited = p["overrides"].get(name).is_none();
                set(
                    5308 + i as i32,
                    format!(
                        "{}  {}",
                        if inherited { "☑" } else { "☐" },
                        ui_language::label("Use common default")
                    ),
                );
            }
            for i in 0..3 {
                let ctl = child(h, 5302 + i);
                let state = (self.tab == i as usize) as usize;
                if GetWindowLongPtrW(ctl, GWLP_USERDATA) != state as isize {
                    SetWindowLongPtrW(ctl, GWLP_USERDATA, state as isize);
                    InvalidateRect(ctl, null(), 0);
                }
            }
            SendDlgItemMessageW(
                h,
                5315,
                windows_sys::Win32::UI::Controls::TBM_SETPOS,
                1,
                (opts.bitrate / 1000) as isize,
            );
            EnableWindow(child(h, 5205), live as i32);
        }
    }
    fn set_option(&self, key: &str, val: Option<String>) -> Result<(), String> {
        APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            let opts = if self.tab == 1 {
                &mut a.doc["defaults"]
            } else {
                let p = a.doc["panes"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|p| p["id"] == a.active)
                    .ok_or("Pane missing")?;
                &mut p["overrides"]
            };
            if opts.is_null() {
                *opts = serde_json::json!({});
            }
            let map = opts.as_object_mut().ok_or("Invalid options")?;
            if let Some(val) = val {
                map.insert(key.into(), val.into());
            } else {
                map.remove(key);
            }
            Ok(())
        })
    }
    pub fn inspector_action(&mut self, h: HWND, id: usize) -> Result<(), String> {
        match id {
            5302..=5304 => self.tab = id - 5302,
            5306 => self.advanced_open = !self.advanced_open,
            5307 => self.target_open = !self.target_open,
            5305 => {
                let list=unsafe{child(h,HOST_LIST)};
                let selected=unsafe{SendMessageW(list,LB_GETCURSEL,0,0)} as usize;
                let ko=ui_language::korean();
                let mut menu=Vec::new();
                if let Some((addr,label))=self.hosts.get(selected){
                    let name=label.split('\t').next().unwrap_or("");
                    menu.push((0,format!("{}   {addr}",if ko{"주소 복사"}else{"Copy address"})));
                    menu.push((5251,format!("{name}   ·   {}",if ko{"선택 칸에 연결"}else{"Connect to selected pane"})));
                    for (id,label) in [(5223,"Rename…"),(5224,"Favorite"),(5241,"Wake PC"),(5242,"Set Wake-on-LAN address…"),(5225,"Unregister…")]{
                        menu.push((id,ui_language::command(id,label).into()));
                    }
                }
                menu.push((1,(if ko{"목록 필터…"}else{"Filter…"}).to_owned()));
                menu.push((5229,ui_language::command(5229,"Discover hosts").into()));
                menu.push((5230,ui_language::command(5230,"Discovered hosts…").into()));
                let labels=menu.iter().map(|(_,label)|label.clone()).collect::<Vec<_>>();
                let i=choose_menu_item(h,&labels)?;
                if i<=0{return Ok(());}
                match menu[i as usize-1].0 {
                    0=>unsafe{
                        // A local EDIT supplies Windows' native Unicode Copy operation.
                        let address=self.hosts[selected].0.to_string();
                        let edit=CreateWindowExW(0,wide("EDIT").as_ptr(),wide(&address).as_ptr(),WS_CHILD,0,0,0,0,h,null_mut(),GetModuleHandleW(null()),null());
                        if edit.is_null(){return Err("Copy unavailable".into());}
                        SendMessageW(edit,0x00b1,0,-1);
                        SendMessageW(edit,WM_COPY,0,0);
                        DestroyWindow(edit);
                    },
                    1=>{
                        let labels=["All hosts","Favorites","Connected","Online","Offline","Discovered"].map(|s|ui_language::label(s).to_owned());
                        let i=choose_menu_item(h,&labels)?;
                        if i>0 {unsafe{SendMessageW(child(h,FILTER),CB_SETCURSEL,(i-1) as usize,0);}}
                    }
                    id=>unsafe{PostMessageW(h,WM_COMMAND,id,0);},
                }
            }
            5273..=5275 => {
                return settings_ui::edit_option(
                    h,
                    self.tab != 1,
                    Some(["resolution", "fps", "bitrate"][id - 5273]),
                );
            }
            5308..=5310 => {
                let key = ["resolution", "fps", "bitrate"][id - 5308];
                let val = APP.with_borrow(|s| {
                    let a = s.as_ref().unwrap();
                    let p = a.doc["panes"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["id"] == a.active)
                        .unwrap();
                    if p["overrides"].get(key).is_some() {
                        None
                    } else {
                        let opts =
                            stream_settings::StreamSettings::from_options(&a.doc["defaults"]);
                        Some(match key {
                            "resolution" => format!("{}x{}", opts.width, opts.height),
                            "fps" => opts.fps.to_string(),
                            _ => opts.bitrate.to_string(),
                        })
                    }
                });
                self.set_option(key, val)?;
            }
            5311..=5315 => {
                let rate = if id == 5315 {
                    unsafe {
                        SendDlgItemMessageW(h, 5315, WM_USER /* TBM_GETPOS */, 0, 0).clamp(1, 150)
                            as u32
                    }
                } else {
                    [5, 10, 20, 50][id - 5311]
                };
                self.set_option("bitrate", Some((rate * 1000).to_string()))?;
            }
            _ => return Ok(()),
        }
        self.bounds = Default::default();
        Ok(())
    }
    pub fn manage(&mut self, h: HWND, cmd: usize) -> Result<(), String> {
        let address = if cmd == 5222 {
            let Some(value) = dialog::prompt(
                h,
                "Register host",
                "Host name or IP address and optional port",
                "",
            )?
            else {
                return Ok(());
            };
            resolve_entered_address(&value, 49589)?
        } else {
            let addr = unsafe {
                self.hosts
                    .get(SendMessageW(child(h, HOST_LIST), LB_GETCURSEL, 0, 0) as usize)
                    .map(|p| p.0)
            };
            // Menu commands are also available when the narrow window hides the sidebar.
            if unsafe { IsWindowVisible(child(h, HOST_LIST)) } != 0 {
                addr.ok_or("Select a registered host first")?
            } else {
                let entries = APP.with_borrow(|s| registry(&s.as_ref().unwrap().doc));
                let choices: Vec<_> = entries.keys().cloned().collect();
                if choices.is_empty() {
                    return Err("Register a host first".into());
                }
                let i = choose_menu_item(h, &choices)?;
                if i <= 0 {
                    return Ok(());
                }
                parse_address(&choices[i as usize - 1], 49589)?
            }
        };
        Self::manage_address(h, cmd, address)
    }
    pub(super) fn manage_address(h: HWND, cmd: usize, address: SocketAddr) -> Result<(), String> {
        let key = address.to_string();
        let mut hosts = APP.with_borrow(|s| registry(&s.as_ref().unwrap().doc));
        if cmd == 5251 {
            APP.with_borrow_mut(|s| set_host(s.as_mut().unwrap(), address))?;
            let direct = APP.with_borrow(|s| {
                s.as_ref().unwrap().doc["applicationPreferences"][&key]["direct"]
                    .as_u64()
                    .is_some()
            });
            return host_command(h, if direct { 5204 } else { 5252 });
        }
        if cmd == 5221 {
            return APP.with_borrow_mut(|s| set_host(s.as_mut().unwrap(), address));
        }
        let record = hosts
            .entry(key.clone())
            .or_insert_with(|| serde_json::json!({}));
        if !record.is_object() {
            return Err("Invalid host registry record".into());
        }
        match cmd {
            5241 | 5242 => {
                let existing = record["wakeMac"].as_str().unwrap_or("");
                let mac = if cmd == 5242 || existing.is_empty() {
                    let Some(text) =
                        dialog::prompt(h, "Wake-on-LAN", "Host Ethernet MAC address", existing)?
                    else {
                        return Ok(());
                    };
                    text
                } else {
                    existing.into()
                };
                let bytes = hex::decode(mac.trim().replace([':', '-'], ""))
                    .map_err(|_| "Enter six hexadecimal byte pairs")?;
                if bytes.len() != 6 || bytes[0] & 1 != 0 || bytes.iter().all(|v| *v == 0) {
                    return Err("Enter a unicast Ethernet MAC address".into());
                }
                if cmd == 5241 {
                    let socket =
                        std::net::UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
                    socket.set_broadcast(true).map_err(|e| e.to_string())?;
                    let mut packet = vec![255; 6];
                    for _ in 0..16 {
                        packet.extend_from_slice(&bytes);
                    }
                    socket
                        .send_to(&packet, "255.255.255.255:9")
                        .map_err(|e| e.to_string())?;
                }
                record["wakeMac"] = hex::encode(bytes).into();
            }
            5243 => {
                let dir = APP.with_borrow(|s| -> Result<_, String> {
                    let a = s.as_ref().unwrap();
                    if a.pending_pair.is_some()
                        || a.streams
                            .keys()
                            .any(|id| stream_address(a, id) == Ok(address))
                    {
                        return Err(
                            "Disconnect this host and finish pairing before removing trust".into(),
                        );
                    }
                    Ok(a.identity.clone())
                })?;
                if unsafe {
                    MessageBoxW(h,wide(&ui_language::label("Remove this client's saved certificate trust for {address}? You will need to pair again. Sunshine manages host-side revocation separately.").replace("{address}", &address.to_string())).as_ptr(),wide(ui_language::label("Remove saved pairing")).as_ptr(),ui_language::message_style(MB_YESNO|MB_DEFBUTTON2))
                } == IDYES
                {
                    control::forget_trust(&dir, address).map_err(|e| e.to_string())?;
                    APP.with_borrow_mut(|s| {
                        s.as_mut().unwrap().msg = "Removed local pairing trust.".into()
                    });
                }
                return Ok(());
            }
            5222 => {}
            5223 => {
                let Some(name) = dialog::prompt(
                    h,
                    "Rename host",
                    "Display name",
                    record["name"].as_str().unwrap_or(""),
                )?
                else {
                    return Ok(());
                };
                record["name"] = name.trim().into();
            }
            5224 => record["favorite"] = (record["favorite"] != true).into(),
            5225 => {
                if unsafe {
                    MessageBoxW(h,wide(&ui_language::label("Remove {address} from the registry? Its pairing and pane assignments are retained.").replace("{address}", &address.to_string())).as_ptr(),wide(ui_language::label("Unregister host")).as_ptr(),ui_language::message_style(MB_YESNO|MB_DEFBUTTON2))
                } != IDYES
                {
                    return Ok(());
                }
                hosts.remove(&key);
            }
            _ => return Err("Unknown registry command".into()),
        }
        APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            a.doc["registeredHosts"] = hosts.into();
            a.msg = "Host registry updated. Press S to save.".into();
        });
        Ok(())
    }
}

#[cfg(test)]
mod margin_tests {
    #[test]
    fn destroyed_window_has_no_sidebar_margins() {
        assert_eq!(super::margins(0, 0, 0, false, 0), (0, 0));
        // The visible wide host list includes a 6 px gap before the first pane.
        assert_eq!(super::visible_margins(1184,761,96,false,[true,false]),(232,0));
        assert_eq!(super::visible_margins(1776,1142,144,false,[true,false]),(348,0));
        assert_eq!(super::margins(1280, 720, 96, false, 0), (160, 272));
        assert_eq!(super::margins(880, 360, 96, false, 0), (160, 272));
        // Scales with DPI; hidden when fullscreen or too short.
        assert_eq!(super::margins(1920, 1080, 144, false, 0), (240, 408));
        assert_eq!(super::margins(1280, 720, 96, true, 0), (0, 0));
        assert_eq!(super::margins(1280, 359, 96, false, 0), (0, 0));
        // Medium: hosts column only. Narrow: one compact panel takes the full width.
        assert_eq!(super::margins(879, 720, 96, false, 0), (176, 0));
        assert_eq!(super::margins(640, 720, 96, false, 0), (176, 0));
        assert_eq!(super::margins(500, 720, 96, false, 1), (500, 0));
        assert_eq!(super::margins(500, 720, 96, false, 2), (0, 500));
        assert_eq!(super::margins(500, 720, 96, false, 0), (0, 0));
    }
}
