// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use super::*;
use std::net::SocketAddr;
use windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT;

const HOSTS: i32 = 101;
const APPS: i32 = 102;
const CONNECT: i32 = 103;
const ADD: i32 = 104;
const SETTINGS: i32 = 105;
const WORKSPACE: i32 = 106;
const FOUR: i32 = 107;
const FIND_PC:i32=120;
const LAST_PC:i32=121;
const ADDRESS:i32=118;
const DISCOVER:i32=119;
const RESUME_LAYOUT:i32=117;
const PRESETS: i32 = 108;
const TRANSFER: i32 = 109;
const PAIR: i32 = 110;
const SPLIT: i32 = 111;
const REFRESH: i32 = 112;
const EVENT: u32 = WM_APP + 180;
const LABELS: &[(i32, &str)] = &[
    (LAST_PC,"Resume PC"),
    (DISCOVER,"Discover hosts"),
    (ADD, "Add PC"),
    (SETTINGS, "Settings"),
    (WORKSPACE, "Workspace"),
    (CONNECT, "Connect"),
    (PAIR, "Pair with PIN"),
    (REFRESH, "Refresh apps"),
    (FOUR, "Four panes"),
    (SPLIT, "Split pane"),
    (PRESETS, "Presets"),
    (RESUME_LAYOUT,"Resume"),
    (TRANSFER, "Transfer"),
];
fn tr(s: &str) -> &str {
    ui_language::label(s)
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
fn fill(dc: HDC, r: RECT, color: u32) {
    unsafe {
        let b = CreateSolidBrush(color);
        FillRect(dc, &r, b);
        DeleteObject(b);
    }
}
fn icon(dc: HDC, r: RECT, mask: &[u8; 1024], fg: u32, bg: u32) {
    let mut pixels = [0u32; 1024];
    for (px, a) in pixels.iter_mut().zip(mask) {
        let c = |shift: u32| {
            ((((fg >> shift) & 255) * u32::from(*a)
                + ((bg >> shift) & 255) * (255 - u32::from(*a)))
                / 255) as u32
        };
        *px = (c(0) << 16) | (c(8) << 8) | c(16);
    }
    unsafe {
        let mut info = BITMAPINFO::default();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = 32;
        info.bmiHeader.biHeight = -32;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        SetStretchBltMode(dc, HALFTONE);
        StretchDIBits(
            dc,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            0,
            0,
            32,
            32,
            pixels.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}
pub(super) fn rounded(dc: HDC, r: RECT, color: u32, border: u32, radius: i32, stroke: i32) {
    unsafe {
        let b = CreateSolidBrush(color);
        let p = CreatePen(PS_SOLID, stroke.max(1), border);
        let old_b = SelectObject(dc, b);
        let old_p = SelectObject(dc, p);
        RoundRect(dc, r.left, r.top, r.right, r.bottom, radius * 2, radius * 2);
        SelectObject(dc, old_p);
        SelectObject(dc, old_b);
        DeleteObject(b);
        DeleteObject(p);
    }
}
pub(super) fn rgb(n: u32) -> u32 {
    ((n & 255) << 16) | (n & 0xff00) | (n >> 16)
}
#[derive(Clone, PartialEq)]
struct Host {
    addr: SocketAddr,
    name: String,
    state: &'static str,
    paired: bool,
    wakeable: bool,
    running: u32,
    connected: bool,
    active_app: Option<String>,
}
fn active_application(a:&App,addr:SocketAddr) -> Option<String> {
    let player = a.streams.get(&a.active).filter(|p| p.address==addr && p.surface.interactive())?;
    player.surface.app_title.get().cloned().or_else(|| {
        let pane = a.doc["panes"].as_array()?.iter().find(|p|p["id"]==a.active)?;
        pane["target"]["app"].as_str().or(pane["app"].as_str()).map(str::to_owned)
    })
}
struct View {
    hosts: Vec<Host>,
    rows:Vec<usize>,
    recent:Option<(String,String)>,
    cached: bool,
    apps: Vec<(u32, String)>,
    host: usize,
    app: usize,
    covers: Option<dialog::Covers>,
    fonts: [HFONT; 3],
    family: String,
    font_size: i32,
    dpi: i32,
    light: bool,
    width: i32,
    height: i32,
    side: i32,
    top: i32,
    destination: usize,
    layout: serde_json::Value,
    names: Vec<String>,
    has_presets: bool,
    quick_preset:Option<(String,String)>,
    notice: String,
}
impl View {
    fn scale(&self, n: i32) -> i32 {
        n * self.dpi / 96
    }
    fn palette(&self) -> [u32; 8] {
        if self.light {
            [
                0xf6f8fa, 0xffffff, 0xeaf1f2, 0xdaf1ec, 0x075f68, 0x16253d, 0x445b78, 0xc7d3e6,
            ]
        } else {
            [
                0x121416, 0x242729, 0x2a3032, 0x364126, 0xc5fa54, 0xffffff, 0xc4cecd, 0x3b4143,
            ]
        }
        .map(rgb)
    }
    fn label(&self, dc: HDC, r: RECT, t: &str, font: usize, color: u32, flags: u32) {
        unsafe {
            let old = SelectObject(dc, self.fonts[font]);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, color);
            let mut r = r;
            DrawTextW(
                dc,
                wide(t).as_ptr(),
                -1,
                &mut r,
                flags | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
            SelectObject(dc, old);
        }
    }
    fn set_fonts(&mut self, dpi: i32) {
        if self.dpi == dpi {
            return;
        }
        self.dpi = dpi;
        for (i, (size, weight)) in [(15, 400), (17, 400), (29, 500)].into_iter().enumerate() {
            unsafe {
                if !self.fonts[i].is_null() {
                    DeleteObject(self.fonts[i]);
                }
                self.fonts[i] = CreateFontW(
                    -self.scale(size + self.font_size - 15),
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    5,
                    0,
                    wide(&self.family).as_ptr(),
                );
            }
        }
    }
    fn can_browse(&self) -> bool {
        self.hosts
            .get(self.host)
            .is_some_and(|h| self.cached || (h.state == "Online" && h.paired))
    }
    fn primary(&self) -> &'static str {
        match self.hosts.get(self.host) {
            None => "Add PC",
            Some(h) if h.active_app.as_deref().is_some_and(|app| self.apps.get(self.app)
                .is_some_and(|(id,name)| name==app || app.parse::<u32>()==Ok(*id))) => "Return to workspace",
            Some(h) if h.state != "Online" && h.wakeable => "Wake PC",
            Some(h) if h.state != "Online" => "View details",
            Some(h) if !h.paired => "Pair",
            Some(_) if self.apps.is_empty() => "Refresh apps",
            Some(h) if self.apps.get(self.app).is_some_and(|a| a.0 == h.running) => "Resume",
            _ => "Connect",
        }
    }
    fn action_label(&self) -> String {
        let action = self.primary();
        if action == "Return to workspace" && ui_language::korean() {
            let name = self.names.get(self.destination - 1).map(String::as_str).unwrap_or("");
            let short = if name.chars().count() > 10 {
                format!("{}…", name.chars().take(9).collect::<String>())
            } else { name.to_owned() };
            return format!("{:02}  {short} 복귀", self.destination);
        }
        tr(action).to_owned()
    }
    fn state_label(h: &Host) -> &str {
        if h.connected { return tr("Connected"); }
        match h.state {
            "Online" if !h.paired => tr("Pairing required"),
            "Online" if h.running != 0 => tr("In use"),
            "Online" => tr("Available"),
            "Status unknown" if ui_language::korean() => "상태 미확인",
            "Status unknown" => tr("Status unknown"),
            s => tr(s),
        }
    }
    fn measure(&mut self, h: HWND) {
        unsafe {
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            self.set_fonts(GetDpiForWindow(h).max(96) as i32);
            let w = r.right * 96 / self.dpi;
            let ht = r.bottom * 96 / self.dpi;
            self.width = w;
            self.height = ht;
            let small = w < 660;
            self.side = if small {
                0
            } else {
                (w * 26 / 100).clamp(224, 296)
            };
            self.top = if small {
                40 + ((ht - 40) * 39 / 100).clamp(0, 180)
            } else {
                52
            };
        }
    }
    fn map_height(&self) -> i32 {
        if self.side == 0 || self.height < 500 || self.hosts.is_empty() || self.names.is_empty() {
            0
        } else if self.names.len()==1 {104} else {(self.height-408).clamp(125,238)}
    }
    fn map_cells(&self) -> Vec<(String, Rect)> {
        let height = self.map_height();
        if height == 0 { return Vec::new(); }
        scene(&self.layout, Rect {
            x:self.side+32, y:194, w:self.width-self.side-64,h:height
        }, 36).panes
    }
    fn arrange(&self, h: HWND) {
        unsafe {
            let w = self.width;
            let ht = self.height;
            let small = self.side == 0;

            let place = |id, x, y, width: i32, height: i32| {
                SetWindowPos(
                    GetDlgItem(h, id),
                    null_mut(),
                    self.scale(x),
                    self.scale(y),
                    self.scale(width.max(0)),
                    self.scale(height.max(0)),
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
                );
            };
            for (id, right, width) in [(WORKSPACE, 8, 106), (SETTINGS, 120, 42), (ADD, 168, 42)] {
                if id==WORKSPACE && !small {place(id,230,10,106,34);}else{place(id,w-right-width,if small{0}else{7},width,40);}
            }
            let empty=self.hosts.is_empty();
            let ko=ui_language::korean();
            let wide_list=!empty && !small;
            let width=self.side-28;
            let mut list_y=154;
            if !small {
                place(ADD,self.side-100,72,94,32);
                place(FIND_PC,22,109,width,40);
                SendDlgItemMessageW(h,FIND_PC,WM_SETFONT,self.fonts[0] as usize,1);
                SendDlgItemMessageW(h,FIND_PC,0x00d3,3,(10<<16)|10);
                if self.recent.is_some(){place(LAST_PC,22,list_y,width,34);list_y+=40;}
                if self.quick_preset.is_some(){place(RESUME_LAYOUT,22,list_y,width,34);list_y+=40;}
            }
            ShowWindow(GetDlgItem(h,FIND_PC),if wide_list {SW_SHOW}else{SW_HIDE});
            ShowWindow(GetDlgItem(h,LAST_PC),if wide_list && self.recent.is_some(){SW_SHOW}else{SW_HIDE});
            ShowWindow(GetDlgItem(h,RESUME_LAYOUT),if wide_list && self.quick_preset.is_some(){SW_SHOW}else{SW_HIDE});
            place(HOSTS,if small{8}else{22},if small{76}else{list_y},if small {w-16}else{width},if small{self.top-78}else{ht-list_y-22});
            SetWindowTextW(GetDlgItem(h,ADD),wide(if ko {"+ PC 추가"}else{"+ Add PC"}).as_ptr());
            let margin = if small { 12 } else { 32 };
            let x = self.side + margin;
            let detail = self.top + margin;
            let form_w=(w-x-margin).clamp(60,472);
            let form_x=if small {x}else{x+12};
            let form_y=((ht-226)/2).max(detail);
            for id in [ADDRESS,DISCOVER] {ShowWindow(GetDlgItem(h,id),if empty {SW_SHOW}else{SW_HIDE});}
            ShowWindow(GetDlgItem(h,HOSTS),if empty {SW_HIDE}else{SW_SHOW});
            EnableWindow(GetDlgItem(h,CONNECT),i32::from(!empty || !sidebar::text_of(GetDlgItem(h,ADDRESS)).trim().is_empty()));
            ShowWindow(GetDlgItem(h,APPS),if empty || !self.can_browse(){SW_HIDE}else{SW_SHOW});
            if empty {
                place(ADDRESS,form_x,form_y+if small{150}else{172},form_w,54);
                SendDlgItemMessageW(h,ADDRESS,WM_SETFONT,self.fonts[1] as usize,1);
                SendDlgItemMessageW(h,ADDRESS,0x00d3,3,(12<<16)|12);
                place(CONNECT,form_x,form_y+if small{216}else{240},form_w,47);
                if small {place(DISCOVER,form_x,form_y+277,form_w,42);}else{place(DISCOVER,22,109,width,40);}
            }else{
                let action_w=if small {(w-24).min(250)}else{230};
                place(CONNECT,if small{x}else{w-margin-action_w},if small{detail+40}else{detail},action_w,44);
                let start=if self.map_height()>0 {194+self.map_height()+60}else{detail+139};
                place(APPS,x,start,w-x-margin,(ht-start-margin).max(0));
            }
            place(PRESETS,w-220,10,144,34);
            if !small {place(SETTINGS,w-54,10,40,34);}
            ShowWindow(GetDlgItem(h, PRESETS), if self.has_presets && !small { SW_SHOW } else { SW_HIDE });
            for id in [FOUR, SPLIT, TRANSFER, PAIR, REFRESH] {
                ShowWindow(GetDlgItem(h, id), SW_HIDE);
            }
            SendDlgItemMessageW(h, HOSTS, LB_SETITEMHEIGHT, 0, self.scale(72) as isize);
            SendDlgItemMessageW(h, APPS, LB_SETITEMHEIGHT, 0, self.scale(54) as isize);
            InvalidateRect(h, null(), 1);
        }
    }
    fn art(&self, dc: HDC, r: RECT, id: u32) {
        if let Some(bmp) = self.covers.as_ref().and_then(|c| c.bitmap(id)) {
            unsafe {
                let mut b = BITMAP::default();
                if GetObjectW(
                    bmp,
                    size_of::<BITMAP>() as i32,
                    (&mut b as *mut BITMAP).cast(),
                ) > 0
                {
                    let sc = ((r.right - r.left) as f64 / b.bmWidth.max(1) as f64)
                        .min((r.bottom - r.top) as f64 / b.bmHeight.max(1) as f64);
                    let w = (b.bmWidth as f64 * sc) as i32;
                    let h = (b.bmHeight as f64 * sc) as i32;
                    let mem = CreateCompatibleDC(dc);
                    let old = SelectObject(mem, bmp);
                    SetStretchBltMode(dc, HALFTONE);
                    StretchBlt(
                        dc,
                        r.left + (r.right - r.left - w) / 2,
                        r.top + (r.bottom - r.top - h) / 2,
                        w,
                        h,
                        mem,
                        0,
                        0,
                        b.bmWidth,
                        b.bmHeight,
                        SRCCOPY,
                    );
                    SelectObject(mem, old);
                    DeleteDC(mem);
                    return;
                }
            }
        }
        // Sunshine's distributed default covers are available before a peer has supplied box art.
        let stock = self.apps.iter().find(|a| a.0 == id).and_then(|a| {
            match a.1.to_ascii_lowercase().as_str() {
                "desktop" => Some(include_bytes!("workbench-art/desktop.bmp").as_slice()),
                "steam" => Some(include_bytes!("workbench-art/steam.bmp").as_slice()),
                _ => None,
            }
        });
        if let Some(bmp) = stock {
            unsafe {
                let mut info = BITMAPINFO::default();
                info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                info.bmiHeader.biWidth = 96;
                info.bmiHeader.biHeight = 128;
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 24;
                SetStretchBltMode(dc, HALFTONE);
                StretchDIBits(
                    dc,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    0,
                    0,
                    96,
                    128,
                    bmp[54..].as_ptr().cast(),
                    &info,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );
            }
            return;
        }
    }

    fn paint(&self, dc: HDC) {
        let p = self.palette();
        let s = |n| self.scale(n);
        let area = |x, y, w, h| rect(s(x), s(y), s(w), s(h));
        let w = self.width;
        let ht = self.height;
        let side = self.side;
        let small = side == 0;
        fill(dc, area(0, 0, w, ht), p[0]);
        fill(dc, area(0, 0, w, if small {40} else {52}), p[0]);
        fill(
            dc,
            area(
                0,
                if small {40} else {52},
                if small { w } else { side },
                if small { self.top - 40 } else { ht - 40 },
            ),
            p[1],
        );
        let mid = DT_SINGLELINE | DT_VCENTER;
        unsafe {
            SetBkMode(dc,TRANSPARENT as i32);
            let old=SelectObject(dc,appearance::heading());
            SetTextColor(dc,appearance::color(3));
            let mut r=area(8,0,if small {w-230}else{109},if small {40}else{52});
            DrawTextW(dc,wide("Moonlight").as_ptr(),-1,&mut r,mid|DT_END_ELLIPSIS);
            SelectObject(dc,old);
        }
        if !small {
            appearance::navigation(dc,area(118,10,104,34),false,true,if ui_language::korean() {"PC 연결"}else{"Connect"},false);
        }
        self.label(
            dc,
            area(22, if small {47} else {72}, if small { w } else { side } - 124, 30),
            if ui_language::korean() {"내 PC"}else{"Computers"},
            1,
            p[5],
            mid,
        );
        let margin = if small { 12 } else { 32 };
        let x = side + margin;
        let y = self.top + margin;
        let width = w - x - margin;
        let ko=ui_language::korean();
        let Some(host) = self.hosts.get(self.host) else {
            if !small {
                fill(dc,area(side+20,60,w-side-28,ht-68),p[1]);
                self.label(dc,area(22,172,side-36,30),if ko{"등록한 PC가 없습니다."}else{"No registered computers."},0,p[6],mid);
                if ht>445 {
                    fill(dc,area(22,ht-205,side-28,183),rgb(0x16191b));
                    for (i,label) in (if ko {["연결 순서","01    PC 추가","02    PIN으로 페어링","03    앱 선택"]}else{["Connection steps","01    Add PC","02    Pair using a PIN","03    Choose app"]}).iter().enumerate() {
                        self.label(dc,area(44,ht-187+i as i32*39,side-60,30),label,1,if i==1 {rgb(0xc5fa54)}else{rgb(0xe6eef5)},mid);
                    }
                }
            }
            let fw=width.clamp(60,472);
            let fx=if small{x}else{x+12};
            let fy=((ht-226)/2).max(y);
            self.label(dc,area(fx,fy,fw,26),if ko{"PC 연결"}else{"Connect"},1,p[4],mid);
            self.label(dc,area(fx,fy+if small{32}else{41},fw,42),if ko{"어떤 PC에 연결할까요?"}else{"Connect a computer"},2,p[5],mid);
            self.label(dc,area(fx,fy+if small{78}else{85},fw,33),if ko{"상대 PC에서 Sunshine을 실행하고 주소를 입력하세요."}else{"Start Sunshine and enter the remote PC address."},0,p[6],mid);
            self.label(dc,area(fx,fy+if small{117}else{134},fw,28),if ko{"IP 주소 또는 호스트 이름"}else{"IP address or host name"},0,p[5],mid);
            return;
        };
        self.label(dc,area(x,y,(width-if small{0}else{242}).max(90),36),&host.name,2,p[5],mid);
        if !small {self.label(dc,area(x,y+40,width,26),&format!("{}    ·    {}",Self::state_label(host),host.addr),0,p[6],mid);}
        if self.map_height()>0 {
            self.label(dc,area(x,155,width,33),if ko{"현재 작업대"}else{"Current workspace"},1,p[5],mid);
            for (i,(_,cell)) in self.map_cells().iter().enumerate(){
                if cell.w<22 || cell.h<26 {continue;}
                let selected=self.destination==i+1;
                let bg=rgb(if selected {0x374522}else{0x242729});
                rounded(dc,area(cell.x+2,cell.y+2,cell.w-4,cell.h-4),bg,if selected {rgb(0xc5fa54)}else{bg},s(8),s(2));
                if cell.h>62{
                    self.label(dc,area(cell.x+18,cell.y+11,cell.w-33,25),&format!("{:02}",i+1),0,rgb(0xb6c8d7),mid);
                    if selected {self.label(dc,area(cell.x+12,cell.y+11,cell.w-32,25),if ko{"◉  선택"}else{"◉  Selected"},0,rgb(0xc5fa54),mid|DT_RIGHT);}
                }
                self.label(dc,area(cell.x+18,cell.y+cell.h-44,cell.w-36,34),&self.names[i],1,rgb(0xffffff),mid);
            }
        }
        let start=if self.map_height()>0 {194+self.map_height()+15}else{y+94};
        self.label(dc,area(x,start,width,36),if ko{"실행할 앱"}else{"Applications"},1,p[5],mid);
    }

    fn draw_item(&self, dis: &DRAWITEMSTRUCT) {
        let id = dis.CtlID as i32;
        let mut r = dis.rcItem;
        let p = self.palette();
        let dc = dis.hDC;
        let center = DT_SINGLELINE | DT_VCENTER;
        let s = |n| self.scale(n);
        if id == HOSTS || id == APPS {
            let index = dis.itemID as usize;
            let sel = dis.itemState & 1 != 0;
            let background = if id == HOSTS { p[1] } else { p[0] };
            fill(dc, r, background);
            let row_bg = if sel { p[3] } else { background };
            if sel {
                let mut card = r;
                card.bottom -= s(2);
                let focused = unsafe { GetFocus() == dis.hwndItem };
                rounded(
                    dc,
                    card,
                    row_bg,
                    if focused { p[4] } else { row_bg },
                    s(5),
                    if focused { s(2) } else { 1 },
                );
            }
            if dis.itemID == u32::MAX {
                return;
            }
            let y = r.top;
            let ht = r.bottom - r.top;
            let l = r.left;
            if id == HOSTS {
                if let Some(host) = self.rows.get(index).and_then(|i|self.hosts.get(*i)) {
                    icon(
                        dc,
                        rect(l + s(12), y + (ht - s(23)) / 2, s(23), s(23)),
                        include_bytes!("workbench-art/host.mask"),
                        if sel { p[5] } else { p[6] },
                        row_bg,
                    );
                    r.left += s(42);
                    r.bottom = y + ht / 2 + s(4);
                    self.label(dc, r, &host.name, 1, p[5], center);
                    r.top = r.bottom - s(3);
                    r.bottom = y + ht;
                    self.label(dc, r, Self::state_label(host), 0, p[6], center);
                }
            } else if let Some((appid, name)) = self.apps.get(index) {
                self.art(
                    dc,
                    rect(l + s(9), y + s(4), (ht - s(8)) * 3 / 4, ht - s(8)),
                    *appid,
                );
                r.left += s(58);
                r.right -= s(32);
                self.label(dc, r, name, 0, p[5], center);
                if sel {
                    icon(
                        dc,
                        rect(dis.rcItem.right - s(30), y + (ht - s(18)) / 2, s(18), s(18)),
                        include_bytes!("workbench-art/selected.mask"),
                        p[5],
                        row_bg,
                    );
                }
            }
        } else if let Some((_, name)) = LABELS.iter().find(|v| v.0 == id) {
            let action = self.action_label();
            let primary = id == CONNECT;
            let enabled = dis.itemState & 4 == 0;
            let pressed = dis.itemState & 1 != 0;
            let focused = unsafe { GetFocus() == dis.hwndItem };
            if id==WORKSPACE && self.side!=0 {
                fill(dc,r,p[0]);
                appearance::navigation(dc,r,true,false,if ui_language::korean(){"작업대"}else{"Workspace  Esc"},focused);
                return;
            }
            let bg = if primary { p[0] } else { p[2] };
            fill(dc, r, bg);
            let button = if primary && !enabled {if self.light {rgb(0x83aeb0)}else{p[3]}}else if primary && enabled {
                p[4]
            } else if pressed {
                p[3]
            } else {
                bg
            };
            rounded(
                dc,
                r,
                button,
                if focused || dis.itemState & 16 != 0 {
                    p[5]
                } else {
                    button
                },
                s(5),
                if focused { s(2) } else { 1 },
            );
            if matches!(id,ADD|LAST_PC|RESUME_LAYOUT|DISCOVER){
                let ko=ui_language::korean();
                let label=match id{
                    ADD=>if ko{"+ PC 추가"}else{"+ Add PC"},
                    LAST_PC=>self.recent.as_ref().map(|p|p.1.as_str()).unwrap_or(""),
                    RESUME_LAYOUT=>self.quick_preset.as_ref().map(|p|p.1.as_str()).unwrap_or(""),
                    _=>if ko{"같은 네트워크에서 찾기"}else{"Find on local network"}
                };
                if !focused && !pressed && id!=DISCOVER {fill(dc,r,p[1]);}
                r.left+=s(8);
                self.label(dc,r,label,0,p[5],DT_SINGLELINE|DT_VCENTER);
                return;
            }
            if id == SETTINGS {
                let dim = s(22);
                let x = (r.left + r.right - dim) / 2;
                let y = (r.top + r.bottom - dim) / 2;
                icon(
                    dc,
                    rect(x, y, dim, dim),
                    if id == ADD {
                        include_bytes!("workbench-art/add.mask")
                    } else {
                        include_bytes!("workbench-art/settings.mask")
                    },
                    p[5],
                    button,
                );
                return;
            }
            self.label(
                dc,
                r,
                if id==DISCOVER && ui_language::korean() {"같은 네트워크에서 찾기"}else if id==RESUME_LAYOUT {self.quick_preset.as_ref().map(|p|p.1.as_str()).unwrap_or("")}else if primary { &action } else if id == PRESETS && ui_language::korean() { "저장한 배치" } else if id == WORKSPACE && ui_language::korean() {
                    "작업대"
                } else if id == SPLIT && self.width < 450 {
                    tr("Split")
                } else {
                    tr(name)
                },
                1,
                if !enabled {
                    if primary && self.light {rgb(0xffffff)}else{p[6]}
                } else if primary {
                    if self.light {
                        rgb(0xffffff)
                    } else {
                        rgb(0x14332f)
                    }
                } else {
                    p[5]
                },
                center | DT_CENTER,
            );
        }
    }
}
impl Drop for View {
    fn drop(&mut self) {
        unsafe {
            for f in self.fonts {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
        }
    }
}
thread_local! {static VIEW:RefCell<Option<View>>=const{RefCell::new(None)};}
pub struct Library {
    hwnd: HWND,
    owner: HWND,
    workspace_menu: HMENU,
    menu: HMENU,
    refresh: Option<(
        SocketAddr,
        std::sync::mpsc::Receiver<Result<Vec<(u32, String)>, String>>,
    )>,
    seen: (i32, i32),
    identity: PathBuf,
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        match m {
            WM_INITDIALOG => 1,
            WM_LBUTTONUP => {
                VIEW.with_borrow(|v| {
                    if let Some(v) = v {
                        let x = (l as i16 as i32) * 96 / v.dpi;
                        let y = ((l >> 16) as i16 as i32) * 96 / v.dpi;
                        if let Some(i) = v.map_cells().iter().position(|(_, r)| r.contains(x,y)) {
                            PostMessageW(GetParent(h), EVENT, 116, i as isize);
                        }
                    }
                });
                1
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                VIEW.with_borrow(|v| {
                    if let Some(v) = v {
                        v.paint(dc)
                    }
                });
                EndPaint(h, &ps);
                1
            }
            WM_PRINTCLIENT => {
                VIEW.with_borrow(|v| {
                    if let Some(v) = v {
                        v.paint(w as HDC)
                    }
                });
                1
            }
            WM_DRAWITEM => {
                if l != 0 {
                    VIEW.with_borrow(|v| {
                        if let Some(v) = v {
                            v.draw_item(&*(l as *const DRAWITEMSTRUCT))
                        }
                    });
                }
                1
            }
            WM_CTLCOLOREDIT => {
                let dc=w as HDC;
                let bg=appearance::color(5);
                SetTextColor(dc,appearance::color(3));
                SetBkColor(dc,bg);
                SetDCBrushColor(dc,bg);
                GetStockObject(DC_BRUSH) as isize
            }
            WM_CTLCOLORLISTBOX => {
                let b = VIEW
                    .with_borrow(|v| {
                        v.as_ref().map(|v| {
                            v.palette()[if GetDlgCtrlID(l as HWND) == HOSTS {
                                1
                            } else {
                                0
                            }]
                        })
                    })
                    .unwrap_or(0);
                SetDCBrushColor(w as HDC, b);
                GetStockObject(DC_BRUSH) as isize
            }
            WM_CONTEXTMENU => {
                let ctl = w as HWND;
                let id = GetDlgCtrlID(ctl);
                if id == HOSTS || id == APPS {
                    if l != -1 {
                        let mut pt = POINT {
                            x: l as i16 as i32,
                            y: (l >> 16) as i16 as i32,
                        };
                        ScreenToClient(ctl, &mut pt);
                        let idx = SendMessageW(
                            ctl,
                            LB_ITEMFROMPOINT,
                            0,
                            ((pt.y << 16) | (pt.x & 0xffff)) as isize,
                        );
                        if idx >> 16 == 0 {
                            SendMessageW(ctl, LB_SETCURSEL, idx as usize, 0);
                            PostMessageW(
                                GetParent(h),
                                EVENT,
                                (LBN_SELCHANGE as usize) << 16 | id as usize,
                                0,
                            );
                        }
                    }
                    PostMessageW(GetParent(h), EVENT, 113, 0);
                    return 1;
                }
                0
            }
            WM_COMMAND => {
                PostMessageW(GetParent(h), EVENT, w, l);
                1
            }
            _ => 0,
        }
    }
}
impl Library {
    pub fn create(owner: HWND) -> Result<Self, String> {
        let mut controls = vec![];
        for id in [HOSTS, APPS] {
            controls.push((
                0x83,
                id as u16,
                0,
                0,
                1,
                1,
                WS_TABSTOP
                    | WS_VSCROLL
                    | LBS_NOTIFY as u32
                    | LBS_OWNERDRAWFIXED as u32
                    | LBS_HASSTRINGS as u32
                    | LBS_NOINTEGRALHEIGHT as u32,
                "",
            ));
        }
        controls.push((0x81,FIND_PC as u16,0,0,1,1,WS_TABSTOP|WS_BORDER|ES_AUTOHSCROLL as u32,""));
        controls.push((0x81,ADDRESS as u16,0,0,1,1,WS_TABSTOP|WS_BORDER|ES_AUTOHSCROLL as u32,""));
        for &(id, label) in LABELS {
            controls.push((
                0x80,
                id as u16,
                0,
                0,
                1,
                1,
                WS_TABSTOP | BS_OWNERDRAW as u32,
                label,
            ));
        }
        let mut tpl = dialog::template("Host and application library", 480, 320, &controls);
        tpl[0] =
            WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN | DS_CONTROL as u32 | DS_SETFONT as u32;
        let hwnd = unsafe {
            CreateDialogIndirectParamW(
                GetModuleHandleW(null()),
                tpl.as_ptr().cast(),
                owner,
                Some(proc),
                0,
            )
        };
        if hwnd.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        unsafe{windows_sys::Win32::UI::Shell::SetWindowSubclass(GetDlgItem(hwnd,FIND_PC),Some(sidebar::search_hint),1,0);}
        VIEW.with_borrow_mut(|v| {
            *v = Some(View {
                hosts: vec![],
                rows:vec![],recent:None,
                cached: false,
                apps: vec![],
                host: 0,
                app: 0,
                covers: None,
                dpi: 0,
                fonts: [null_mut(); 3],
                family: String::from("Segoe UI"),
                font_size: 15,
                width: 0,
                height: 0,
                side: 0,
                top: 0,
                light: false,
                destination: 1,
                layout: serde_json::Value::Null,
                names: vec![],
                has_presets: false,
                quick_preset:None,
                notice: String::new(),
            })
        });
        Ok(Self {
            hwnd,
            owner,
            workspace_menu: unsafe {
                let m = GetMenu(owner);
                SetMenu(owner, null_mut());
                m
            },
            menu: null_mut(),
            refresh: None,
            seen: (0, 0),
            identity: APP.with_borrow(|s| s.as_ref().unwrap().identity.clone()),
        })
    }
    fn list(&self, id: i32, labels: Vec<String>, index: usize) {
        unsafe {
            let ctl = GetDlgItem(self.hwnd, id);
            SendMessageW(ctl, LB_RESETCONTENT, 0, 0);
            for label in labels {
                SendMessageW(ctl, LB_ADDSTRING, 0, wide(&label).as_ptr() as isize);
            }
            SendMessageW(ctl, LB_SETCURSEL, index, 0);
        }
    }
    fn filter_hosts(&self){
        let q=unsafe{sidebar::text_of(GetDlgItem(self.hwnd,FIND_PC))}.trim().to_lowercase();
        let (labels,index)=VIEW.with_borrow_mut(|v|{
            let v=v.as_mut().unwrap();
            v.rows=v.hosts.iter().enumerate().filter(|(_,host)|host.name.to_lowercase().contains(&q)||host.addr.to_string().contains(&q)).map(|(i,_)|i).collect();
            let index=v.rows.iter().position(|i|*i==v.host).unwrap_or(usize::MAX);
            (v.rows.iter().map(|i|v.hosts[*i].name.clone()).collect(),index)
        });
        self.list(HOSTS,labels,index);
    }
    fn load_apps(&self) {
        let (rows, sel) = VIEW.with_borrow_mut(|v| {
            let v = v.as_mut().unwrap();
            v.apps.clear();
            v.app = 0;
            v.covers = None;
            if let Some(host) = v.hosts.get(v.host) {
                let key = host.addr.to_string();
                APP.with_borrow(|s| {
                    let a = s.as_ref().unwrap();
                    let hidden = a.doc["applicationPreferences"][&key]["hidden"].as_array();
                    let pane = a.doc["panes"]
                        .as_array()
                        .and_then(|ps| ps.iter().find(|p| p["id"] == a.active));
                    let selected = pane
                        .filter(|_| stream_address(a, &a.active).ok() == Some(host.addr))
                        .and_then(|p| p["target"]["app"].as_str().or(p["app"].as_str()))
                        .and_then(|x| x.parse::<u32>().ok().or_else(|| {
                            a.doc["cachedApplications"][&key].as_array()?.iter().find(|r| r[1]==x)?[0].as_u64()?.try_into().ok()
                        }))
                        .or_else(|| {
                            a.doc["applicationPreferences"][&key]["direct"]
                                .as_u64()
                                .and_then(|i| i.try_into().ok())
                        });
                    for row in a.doc["cachedApplications"][&key]
                        .as_array()
                        .into_iter()
                        .flatten()
                    {
                        if let (Some(id), Some(name)) = (
                            row[0].as_u64().and_then(|i| u32::try_from(i).ok()),
                            row[1].as_str(),
                        ) {
                            if hidden
                                .is_some_and(|h| h.iter().any(|i| i.as_u64() == Some(id.into())))
                            {
                                continue;
                            }
                            if selected == Some(id) {
                                v.app = v.apps.len();
                            }
                            v.apps.push((id, name.to_owned()));
                        }
                    }
                });
                let covers =
                    dialog::Covers::new(host.addr, self.identity.clone(), host.state != "Online");
                covers.request(v.apps.iter().map(|a| a.0).collect());
                v.covers = Some(covers);
            }
            (
                v.apps.iter().map(|a| a.1.clone()).collect::<Vec<_>>(),
                v.app,
            )
        });
        let empty = rows.is_empty();
        self.list(APPS, rows, sel);
        unsafe {
            ShowWindow(
                GetDlgItem(self.hwnd, APPS),
                if empty { SW_HIDE } else { SW_SHOW },
            );
            let (browse, caption) = VIEW.with_borrow(|v| {
                let v = v.as_ref().unwrap();
                (
                    v.can_browse(),
                    v.action_label(),
                )
            });
            ShowWindow(
                GetDlgItem(self.hwnd, APPS),
                if browse && !empty { SW_SHOW } else { SW_HIDE },
            );
            SetWindowTextW(GetDlgItem(self.hwnd, CONNECT), wide(&caption).as_ptr());
            ShowWindow(GetDlgItem(self.hwnd, CONNECT), SW_SHOW);
            EnableWindow(GetDlgItem(self.hwnd, CONNECT), i32::from(VIEW.with_borrow(|v|!v.as_ref().unwrap().hosts.is_empty()) || !sidebar::text_of(GetDlgItem(self.hwnd,ADDRESS)).trim().is_empty()));
            InvalidateRect(self.hwnd, null(), 0);
        }
    }
    pub fn visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd) != 0 }
    }
    pub fn open(&mut self, h: HWND) {
        if self.visible() {
            return;
        }
        unsafe {
            self.menu = GetMenu(h);
            SetMenu(h, null_mut());
        }

        APP.with_borrow_mut(|s| release_input(s.as_mut().unwrap()));
        let (hosts, sel, light, family, size) = APP.with_borrow(|s| {
            let a = s.as_ref().unwrap();
            let mut hosts = Vec::new();
            let mut inventory = sidebar::registry(&a.doc);
            for (name, addr) in &a.found_hosts {
                inventory
                    .entry(addr.to_string())
                    .or_insert_with(|| serde_json::json!({"name":name}));
            }
            for (key, host) in inventory {
                if let Ok(addr) = key.parse() {
                    hosts.push(Host {
                        addr,
                        name: host["name"]
                            .as_str()
                            .filter(|n| !n.is_empty())
                            .unwrap_or(&key)
                            .to_string(),
                        paired: control::has_saved_pairing(&a.identity, addr),
                        wakeable: host["wakeMac"].as_str().is_some_and(|m| !m.is_empty()),
                        running: a.running_apps.get(&addr).copied().unwrap_or(0),
                        connected: a.streams.values().any(|p| p.address==addr && p.surface.interactive()),
                        active_app: active_application(a,addr),
                        state: match a.host_states.get(&addr) {
                            _ if a.streams.values().any(|p| p.address == addr && p.surface.interactive()) => "Online",
                            Some(true) => "Online",
                            Some(false) => "Offline",
                            None => "Status unknown",
                        },
                    });
                }
            }
            hosts.sort_by_cached_key(|host| host.name.to_lowercase());
            let sel = hosts
                .iter()
                .position(|x| Some(x.addr) == a.studio.target.parse().ok().or_else(||stream_address(a, &a.active).ok()))
                .unwrap_or(0);
            (
                hosts,
                sel,
                appearance::color(0) == 0xffffff,
                match a.doc["appearance"]["font"].as_str() {
                    Some("pretendard") => "Pretendard",
                    Some("noto-sans-kr") => "Noto Sans KR",
                    _ => "Segoe UI",
                },
                a.doc["appearance"]["fontSize"]
                    .as_i64()
                    .unwrap_or(15)
                    .clamp(12, 20) as i32,
            )
        });
        let addresses: Vec<_> = hosts.iter().map(|host| host.addr).collect();
        APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            if a.background_discovery {
                refresh_hosts(a, &addresses);
            }
        });
        let recent=APP.with_borrow(|s|{
            let a=s.as_ref()?;
            let id=a.saved["activePane"].as_str()?;
            let pane=a.saved["panes"].as_array()?.iter().find(|p|p["id"]==id)?;
            let key=pane["target"]["host"].as_str().or(pane["host"].as_str())?;
            if kind(pane)!="stream" || !a.doc["panes"].as_array()?.contains(pane) || !leaves(&a.doc["layout"]).iter().any(|k|k==id){return None;}
            let name=a.doc["registeredHosts"].get(key)?["name"].as_str().filter(|s|!s.is_empty()).unwrap_or(key);
            Some((id.to_string(),format!("{}   {name}   ›",if ui_language::korean(){"마지막 PC 재개"}else{"Resume PC"})))
        });
        let quick_preset=APP.with_borrow(|s|{
            let a=s.as_ref()?;
            let p=a.doc["presets"].as_array()?.first()?;
            Some((p["id"].as_str()?.to_owned(),format!("{}   {}   ›",if ui_language::korean(){"배치 열기"}else{"Open layout"},p["name"].as_str()?)))
        });
        let (destination, layout, labels, has_presets) = APP.with_borrow(|s| {
            let a = s.as_ref().unwrap();
            let order = leaves(&a.doc["layout"]);
            let labels = order.iter().map(|id| {
                let pane = a.doc["panes"].as_array().and_then(|ps|ps.iter().find(|p|p["id"] == *id));
                pane.and_then(|p| p["name"].as_str().filter(|s| !s.is_empty()).or_else(|| {
                    let addr = p["target"]["host"].as_str().or(p["host"].as_str())?;
                    Some(a.doc["registeredHosts"][addr]["name"].as_str().filter(|n|!n.is_empty()).unwrap_or(addr))
                })).unwrap_or("—").to_owned()
            }).collect();
            (order.iter().position(|k| k == &a.active).unwrap_or(0) + 1, a.doc["layout"].clone(), labels, a.doc["presets"].as_array().is_some_and(|v|!v.is_empty()))
        });
        let (previous, top) = VIEW.with_borrow(|v| {
            let v = v.as_ref().unwrap();
            (v.hosts.get(v.host).map(|h| h.addr), unsafe {
                SendDlgItemMessageW(self.hwnd, HOSTS, LB_GETTOPINDEX, 0, 0)
            })
        });
        let sel = previous.and_then(|addr| hosts.iter().position(|h| h.addr == addr)).unwrap_or(sel);

        VIEW.with_borrow_mut(|v| {
            let v = v.as_mut().unwrap();
            v.hosts = hosts;
            v.host = sel;
            v.destination = destination;
            v.names = labels;
            v.has_presets = has_presets;
            v.quick_preset=quick_preset;
            v.recent=recent;
            v.layout = layout;
            v.light = light;
            v.cached = false;
            if v.family != family || v.font_size != size {
                v.family = family.into();
                v.font_size = size;
                v.dpi = 0;
            }
            v.notice.clear();
        });
        self.filter_hosts();
        if previous.is_some() && top >= 0 {
            unsafe { SendDlgItemMessageW(self.hwnd, HOSTS, LB_SETTOPINDEX, top as usize, 0); }
        }
        self.load_apps();
        self.resize(h, true);
        unsafe {
            ShowWindow(self.hwnd, SW_SHOW);
            SetFocus(GetDlgItem(
                self.hwnd,
                if VIEW.with_borrow(|v| v.as_ref().unwrap().hosts.is_empty()) {
                    ADDRESS
                } else {
                    HOSTS
                },
            ));
            SetTimer(self.hwnd, 2, 240, None);
        }
    }
    fn resize(&mut self, h: HWND, force: bool) {
        unsafe {
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            if force || self.seen != (r.right, r.bottom) {
                self.seen = (r.right, r.bottom);
                SetWindowPos(self.hwnd, HWND_TOP, 0, 0, r.right, r.bottom, SWP_NOACTIVATE);
                VIEW.with_borrow_mut(|state| state.as_mut().unwrap().measure(self.hwnd));
                // SetWindowPos may request WM_DRAWITEM and WM_CTLCOLORLISTBOX synchronously.
                VIEW.with_borrow(|state| state.as_ref().unwrap().arrange(self.hwnd));
                RedrawWindow(
                    self.hwnd,
                    null(),
                    null_mut(),
                    RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW,
                );
            }
        }
    }
    fn close(&mut self) {
        unsafe {
            KillTimer(self.hwnd, 2);
            ShowWindow(self.hwnd, SW_HIDE);
            if !self.menu.is_null() {
                SetMenu(self.owner, self.menu);
                self.menu = null_mut();
            }
            SetFocus(self.owner);
            InvalidateRect(self.owner, null(), 0);
        }
    }
    fn assign(&self, app: bool) -> Result<(), String> {
        let (host, sel) = VIEW.with_borrow(|v| {
            let v = v.as_ref().unwrap();
            (
                v.hosts.get(v.host).map(|x| x.addr),
                v.apps.get(v.app).cloned(),
            )
        });
        APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            set_host(a, host.ok_or("Select a host first.")?)?;
            if app {
                let (id, _) = sel.ok_or("Select an application first.")?;
                let p = a.doc["panes"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|p| p["id"] == a.active)
                    .unwrap();
                p.as_object_mut().unwrap().remove("chooseApplication");
                p["app"] = id.to_string().into();
                if p["target"].is_object() {
                    p["target"]["app"] = p["app"].clone();
                }
            }
            Ok(())
        })
    }
    pub fn workspace_action(&mut self, id: usize) -> Result<(), String> {
        if id == 5301 {
            return self.act(SETTINGS);
        }
        if id == 5300 {
            let mut routes = vec![
                (5276, "Zoom selected pane"),
                (5277, "Two panes"),
                (5278, "Restore layout"),
                (5254, "Hosts"),
                (5255, "Pane settings"),
                (5270, "Edit layout"),
                (5271, "Presets"),
                (5215, "Connect all panes"),
                (5269, "Host and application library"),
                (5249, "Toggle inspector"),
                (5272, "Transfer"),
                (5260, "Toggle screen-only view"),
                (5265, "Fullscreen"),
                (0, "Management menu"),
            ];
            routes.insert(3,(1,"Rename pane    F2"));
            if unsafe{IsWindowVisible(GetDlgItem(self.owner,5405))}!=0 {routes.insert(5,(2,"Search PCs    F4"));}
            let labels=routes.iter().copied().map(|(id,s)| if ui_language::korean() {
                match id {
                    1=>"칸 이름 변경    F2",2=>"PC 검색    F4",5276=>"선택 칸 확대",5277=>"두 칸 보기",5278=>"원래 배치로 복귀",
                    5254=>"PC 목록 열기 / 접기",5255=>"칸 상세 열기 / 접기",5270=>"배치 편집",
                    5271=>"저장한 배치",5215=>"모든 화면 연결",5269=>"PC 연결    F3",
                    5265=>"전체화면    F11",0=>"관리 메뉴",_=>ui_language::command(id,tr(s))
                }
            }else{tr(s)}).collect::<Vec<_>>();
            let i=dialog_template::search_commands(self.owner,&labels,ui_language::korean(),ui_language::rtl())?;
            if i > 0 {
                let cmd = routes[i as usize - 1].0;
                unsafe {
                    if cmd==1 || cmd==2 {
                        PostMessageW(self.owner,WM_KEYDOWN,if cmd==1{VK_F2}else{VK_F4} as usize,1);
                    } else if cmd == 0 {
                        let m = if GetMenu(self.owner).is_null() {
                            self.workspace_menu
                        } else {
                            null_mut()
                        };
                        SetMenu(self.owner, m);
                        DrawMenuBar(self.owner);
                    } else {
                        PostMessageW(self.owner, WM_COMMAND, cmd, 0);
                    }
                }
            }
            return Ok(());
        }
        if id == 5270 {
            let layout = [
                (5212, "Single pane"),
                (5213, "Two side by side"),
                (5214, "Main and two secondary panes"),
                (5206, "Four-pane grid"),
                (0, "Split horizontally"),
                (0, "Split vertically"),
                (5231, "Independent row widths"),
                (5232, "Independent column heights"),
                (5253, "Set selected divider ratio…"),
                (5234, "Restore hidden pane…"),
                (5233, "Balance dividers"),
            ];
            let choice = choose_menu_item(
                self.owner,
                &layout
                    .iter()
                    .map(|(id, s)| ui_language::command(*id, tr(s)).to_owned())
                    .collect::<Vec<_>>(),
            )?;
            if choice > 0 {
                let cmd = layout[choice as usize - 1].0;
                unsafe {
                    if cmd == 0 {
                        PostMessageW(
                            self.owner,
                            WM_KEYDOWN,
                            if choice == 5 { 'H' } else { 'V' } as usize,
                            0,
                        );
                    } else {
                        PostMessageW(self.owner, WM_COMMAND, cmd, 0);
                    }
                }
            }
            Ok(())
        } else {
            self.act(if id == 5271 { PRESETS } else { TRANSFER })
        }
    }
    fn act(&mut self, id: i32) -> Result<(), String> {
        let h = self.owner;
        let was_open = self.visible();
        let popup = if was_open { self.hwnd } else { h };
        let cmd = match id {
            LAST_PC=>{
                let id=VIEW.with_borrow(|v|v.as_ref()?.recent.as_ref().map(|p|p.0.clone())).ok_or("Missing PC")?;
                APP.with_borrow_mut(|s|->Result<usize,String>{
                    let a=s.as_mut().unwrap();
                    let addr=stream_address(a,&id)?;
                    if !leaves(&a.doc["layout"]).contains(&id){return Err("Missing pane".into());}
                    release_input(a);
                    a.active=id;
                    if !leaves(a.view.layout(&a.doc)).contains(&a.active){a.view.temporary=None;}
                    Ok(if a.streams.get(&a.active).is_some_and(|p|!p.surface.disconnected()){0}else if control::has_saved_pairing(&a.identity,addr){5204}else{5202})
                })?
            }
            RESUME_LAYOUT=>{
                let id=VIEW.with_borrow(|v|v.as_ref()?.quick_preset.as_ref().map(|p|p.0.clone())).ok_or("Preset removed")?;
                APP.with_borrow_mut(|s|->Result<(),String>{
                    let a=s.as_mut().unwrap();
                    a.active=load_named_preset(&mut a.doc,&a.active,&id)?;
                    reconcile(a);
                    Ok(())
                })?;
                0
            }
            DISCOVER=>5229,
            WORKSPACE => 0,
            ADD if VIEW.with_borrow(|v|v.as_ref().unwrap().hosts.is_empty())=>{unsafe{SetFocus(GetDlgItem(self.hwnd,ADDRESS));}return Ok(());},
            ADD => 5222,
            SETTINGS => {
                let settings = [
                    (5226, "Common stream defaults…"),
                    (5227, "Selected pane settings…"),
                    (5228, "Workspace behavior…"),
                    (5246, "Color theme…"),
                    (5247, "Interface font…"),
                    (5248, "Text size…"),
                ];
                let c = choose_menu_item(
                    popup,
                    &settings
                        .iter()
                        .map(|(id, label)| ui_language::command(*id, label).to_owned())
                        .collect::<Vec<_>>(),
                )?;
                if c <= 0 {
                    return Ok(());
                }
                settings[c as usize - 1].0
            }
            FOUR => 5206,
            PRESETS => {
                let c = choose_menu_item(
                    popup,
                    &[
                        "Load named preset",
                        "Save named preset",
                        "Rename preset",
                        "Delete preset",
                    ]
                    .map(|s| tr(s).to_string()),
                )?;
                if c <= 0 {
                    return Ok(());
                }
                [5211, 5210, 5235, 5236][c as usize - 1]
            }
            SPLIT => {
                let c = choose_menu_item(
                    popup,
                    &["Split horizontally", "Split vertically"].map(|s| tr(s).to_string()),
                )?;
                if c <= 0 {
                    return Ok(());
                }
                self.close();
                unsafe {
                    PostMessageW(h, WM_KEYDOWN, if c == 1 { 'H' } else { 'V' } as usize, 0);
                }
                return Ok(());
            }
            TRANSFER => {
                let labels = [
                    "Send text",
                    "Receive text",
                    "Copy file to pane",
                    "Copy file from pane",
                    "Move file to pane",
                    "Move file from pane",
                ];
                let c = choose_menu_item(popup, &labels.map(|s| tr(s).to_string()))?;
                if c <= 0 {
                    return Ok(());
                }
                [5103, 5104, 5101, 5102, 5106, 5107][c as usize - 1]
            }
            113 => {
                let host = VIEW
                    .with_borrow(|v| {
                        let v = v.as_ref().unwrap();
                        v.hosts.get(v.host).cloned()
                    })
                    .ok_or("Select a host")?;
                let commands = [
                    (114, "View details"),
                    (115, "View cached applications…"),
                    (REFRESH, "Refresh apps"),
                    (PAIR, "Pair with PIN"),
                    (5241, "Wake PC"),
                    (5223, "Rename…"),
                    (5225, "Unregister…"),
                ];
                let c =
                    choose_menu_item(self.hwnd, &commands.map(|(_, name)| tr(name).to_string()))?;
                if c <= 0 {
                    return Ok(());
                }
                match commands[c as usize - 1].0 {
                    114 => unsafe {
                        MessageBoxW(
                            self.hwnd,
                            wide(&format!(
                                "{}\n{}\n{}",
                                host.name,
                                host.addr,
                                View::state_label(&host)
                            ))
                            .as_ptr(),
                            wide(tr("View details")).as_ptr(),
                            MB_OK,
                        );
                    },
                    115 => {
                        VIEW.with_borrow_mut(|v| v.as_mut().unwrap().cached = true);
                        self.load_apps();
                    }
                    cmd @ (5223 | 5225 | 5241) => {
                        sidebar::Sidebar::manage_address(self.hwnd, cmd as usize, host.addr)?;
                        self.close();
                        self.open(h);
                    }
                    other => return self.act(other),
                }
                return Ok(());
            }
            REFRESH => {
                if self.refresh.is_some() {
                    return Ok(());
                }
                let address = VIEW
                    .with_borrow(|v| {
                        let v = v.as_ref().unwrap();
                        v.hosts.get(v.host).map(|h| h.addr)
                    })
                    .ok_or("Select a host first.")?;
                let dir = self.identity.clone();
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    let _ =
                        tx.send(control::applications(address, &dir).map_err(|e| e.to_string()));
                });
                self.refresh = Some((address, rx));
                unsafe {
                    EnableWindow(GetDlgItem(self.hwnd, REFRESH), 0);
                }
                return Ok(());
            }
            CONNECT => {
                let (primary, host) = VIEW.with_borrow(|v| {
                    let v = v.as_ref().unwrap();
                    (v.primary(), v.hosts.get(v.host).cloned())
                });
                if host.is_none() {
                    let mut buf=[0u16;512];
                    let len=unsafe{GetDlgItemTextW(self.hwnd,ADDRESS,buf.as_mut_ptr(),512)};
                    let value=String::from_utf16_lossy(&buf[..len as usize]);
                    if value.trim().is_empty(){unsafe{SetFocus(GetDlgItem(self.hwnd,ADDRESS));}return Ok(());}
                    let address=resolve_entered_address(value.trim(),49589)?;
                    sidebar::Sidebar::manage_address(h,5222,address)?;
                    self.close();
                    self.open(h);
                    return Ok(());
                }
                let host = host.ok_or("Select a host")?;
                match primary {
                    "Return to workspace" => {
                        self.close();
                        return Ok(());
                    }
                    "View details" => {
                        unsafe {
                            MessageBoxW(
                                self.hwnd,
                                wide(&format!(
                                    "{}\n{}\n{}",
                                    host.name,
                                    host.addr,
                                    View::state_label(&host)
                                ))
                                .as_ptr(),
                                wide(tr("View details")).as_ptr(),
                                MB_OK,
                            );
                        }
                        return Ok(());
                    }
                    "Wake PC" => return sidebar::Sidebar::manage_address(h, 5241, host.addr),
                    "Refresh apps" => return self.act(REFRESH),
                    "Pair" => return self.act(PAIR),
                    _ => {}
                }
                self.assign(true)?;
                5204
            }
            PAIR => {
                self.assign(false)?;
                5202
            }
            _ => return Ok(()),
        };
        self.close();
        if cmd != 0 {
            unsafe {
                PostMessageW(h, WM_COMMAND, cmd, 0);
                // Both use the same posted command queue as the native menu.
                if was_open && (id == ADD || id == SETTINGS) {
                    PostMessageW(h, WM_COMMAND, 5269, 0);
                }
            }
        }
        Ok(())
    }
    pub fn message(&mut self, h: HWND, m: &MSG) -> bool {
        unsafe {
            if IsWindowVisible(self.hwnd) == 0 {
                return false;
            }
            if m.hwnd == h && m.message == WM_APP + 181 {
                self.resize(h, false);
                return true;
            }
            if m.hwnd == h && m.message == EVENT {
                let id = (m.wParam as u16) as i32;
                let notification = m.wParam >> 16;
                if id==ADDRESS && notification==EN_CHANGE as usize{
                    EnableWindow(GetDlgItem(self.hwnd,CONNECT),i32::from(!sidebar::text_of(GetDlgItem(self.hwnd,ADDRESS)).trim().is_empty()));
                    return true;
                }
                if id==FIND_PC && notification==EN_CHANGE as usize{
                    self.filter_hosts();
                    return true;
                }
                if id == 116 && self.visible() {
                    let cell = VIEW.with_borrow(|v| v.as_ref()?.map_cells().get(m.lParam as usize).cloned());
                    if let Some((key,_)) = cell {
                        APP.with_borrow_mut(|s| {
                            let a = s.as_mut().unwrap();
                            if leaves(&a.doc["layout"]).contains(&key) {
                                release_input(a);
                                a.active = key;
                            }
                        });
                        self.open(h);
                    }
                    return true;
                }
                if [HOSTS, APPS].contains(&id) && notification == LBN_SELCHANGE as usize {
                    let i = SendDlgItemMessageW(self.hwnd, id, LB_GETCURSEL, 0, 0) as usize;
                    VIEW.with_borrow_mut(|v| {
                        let v = v.as_mut().unwrap();
                        if id == HOSTS {
                            v.cached = false;
                            if let Some(host)=v.rows.get(i){v.host=*host;}
                        } else {
                            v.app = i
                        }
                    });
                    if id == HOSTS {
                        self.load_apps();
                        self.resize(h, true);
                    }
                    self.resize(h, true);
                } else if id == 113
                    || [APPS, HOSTS].contains(&id) && notification == LBN_DBLCLK as usize
                    || LABELS.iter().any(|v| v.0 == id)
                {
                    if let Err(e) = self.act(if [APPS, HOSTS].contains(&id) {
                        CONNECT
                    } else {
                        id
                    }) {
                        MessageBoxW(
                            self.hwnd,
                            wide(&e).as_ptr(),
                            wide(tr("Applications")).as_ptr(),
                            MB_OK | MB_ICONINFORMATION,
                        );
                    }
                }
                return true;
            }
            if m.hwnd == self.hwnd && m.message == WM_TIMER {
                if let Some((addr, result)) = self
                    .refresh
                    .as_ref()
                    .and_then(|(addr, rx)| rx.try_recv().ok().map(|r| (*addr, r)))
                {
                    self.refresh = None;
                    EnableWindow(GetDlgItem(self.hwnd, REFRESH), 1);
                    match result {
                        Ok(apps) => {
                            APP.with_borrow_mut(|s| {
                                s.as_mut().unwrap().doc["cachedApplications"][addr.to_string()] =
                                    serde_json::json!(apps)
                            });
                            self.load_apps();
                        }
                        Err(e) => {
                            MessageBoxW(
                                self.hwnd,
                                wide(&e).as_ptr(),
                                wide(tr("Refresh apps")).as_ptr(),
                                MB_ICONINFORMATION | MB_OK,
                            );
                        }
                    }
                }
                let changed = VIEW.with_borrow_mut(|v| {
                    let v = v.as_mut().unwrap();
                    let mut changed = false;
                    APP.with_borrow(|s| {
                        let a = s.as_ref().unwrap();
                        for host in &mut v.hosts {
                            let connected = a.streams.values().any(|p| p.address == host.addr && p.surface.interactive());
                            let app = active_application(a,host.addr);
                            if host.connected != connected || host.active_app != app {
                                host.connected = connected;
                                host.active_app = app;
                                changed = true;
                            }
                            if let Some(on) = connected.then_some(true).or_else(|| a.host_states.get(&host.addr).copied()) {
                                let state = if on { "Online" } else { "Offline" };
                                if host.state != state {
                                    host.state = state;
                                    changed = true;
                                }
                            }
                        }
                    });
                    changed
                });
                if changed {
                    self.load_apps();
                    self.resize(h, true);
                    InvalidateRect(GetDlgItem(self.hwnd, HOSTS), null(), 0);
                }

                self.resize(h, false);
                let artwork = VIEW.with_borrow_mut(|v| {
                    v.as_mut()
                        .unwrap()
                        .covers
                        .as_mut()
                        .is_some_and(|c| c.poll(self.hwnd))
                });
                if artwork || changed {
                    InvalidateRect(self.hwnd, null(), 0);
                    InvalidateRect(GetDlgItem(self.hwnd, APPS), null(), 0);
                }
                return true;
            }
            if m.hwnd == h && m.message == WM_APP + 116 {
                self.close();
                return false;
            }
            if m.hwnd == self.hwnd || IsChild(self.hwnd, m.hwnd) != 0 {
                if m.message == WM_KEYDOWN {
                    if m.wParam == VK_ESCAPE as usize || m.wParam == VK_F3 as usize {
                        self.close();
                        return true;
                    }
                    let focus = GetDlgCtrlID(m.hwnd);
                    if m.wParam==VK_F4 as usize && IsWindowVisible(GetDlgItem(self.hwnd,FIND_PC))!=0 {
                        SetFocus(GetDlgItem(self.hwnd,FIND_PC));return true;
                    }
                    if focus==FIND_PC && matches!(m.wParam as u16,VK_DOWN|VK_RETURN){
                        let list=GetDlgItem(self.hwnd,HOSTS);
                        if SendMessageW(list,LB_GETCOUNT,0,0)>0 {
                            SendMessageW(list,LB_SETCURSEL,0,0);
                            PostMessageW(h,EVENT,(LBN_SELCHANGE as usize)<<16|HOSTS as usize,0);
                            SetFocus(list);
                        }
                        return true;
                    }
                    if m.wParam==VK_TAB as usize {
                        let order=[ADD,FIND_PC,LAST_PC,RESUME_LAYOUT,HOSTS,CONNECT,APPS,PRESETS,SETTINGS,WORKSPACE,ADDRESS,DISCOVER];
                        let shown=order.into_iter().filter(|id|{
                            let ctl=GetDlgItem(self.hwnd,*id);
                            IsWindowVisible(ctl)!=0 && IsWindowEnabled(ctl)!=0
                        }).collect::<Vec<_>>();
                        if let Some(pos)=shown.iter().position(|id|*id==focus){
                            let step=if GetKeyState(VK_SHIFT as i32)<0 {shown.len()-1}else{1};
                            SetFocus(GetDlgItem(self.hwnd,shown[(pos+step)%shown.len()]));
                            return true;
                        }
                    }
                    if m.wParam == VK_RIGHT as usize && focus == HOSTS {
                        SetFocus(GetDlgItem(self.hwnd, CONNECT));
                        return true;
                    }
                    if m.wParam == VK_LEFT as usize && [CONNECT, APPS].contains(&focus) {
                        SetFocus(GetDlgItem(self.hwnd, HOSTS));
                        return true;
                    }
                    if m.wParam == VK_DOWN as usize
                        && focus == CONNECT
                        && IsWindowVisible(GetDlgItem(self.hwnd, APPS)) != 0
                    {
                        SetFocus(GetDlgItem(self.hwnd, APPS));
                        return true;
                    }
                    if m.wParam == VK_APPS as usize
                        || (m.wParam == VK_F10 as usize && GetKeyState(VK_SHIFT as i32) < 0)
                    {
                        PostMessageW(h, EVENT, 113, 0);
                        return true;
                    }
                    if m.wParam == b'N' as usize && GetKeyState(VK_CONTROL as i32) < 0 {
                        PostMessageW(h, EVENT, ADD as usize, 0);
                        return true;
                    }
                    if m.wParam == VK_RETURN as usize {
                        let id = GetDlgCtrlID(m.hwnd);
                        PostMessageW(
                            h,
                            EVENT,
                            if [HOSTS, APPS, ADDRESS].contains(&id) {
                                CONNECT
                            } else {
                                id
                            } as usize,
                            0,
                        );
                        return true;
                    }
                }
                if IsDialogMessageW(self.hwnd, m) != 0 {
                    return true;
                }
            }
            false
        }
    }
}
