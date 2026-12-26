// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Shared graphite studio for the standalone workspace and the hosted Iced surface.
//! Video, overlays and pointer transforms all use one sample of Motion.
use super::*;
use std::{
    collections::BTreeMap,
    time::{SystemTime, UNIX_EPOCH},
};
const BG: u32 = 0x121416;
const CARD: u32 = 0x242729;
const DIM: u32 = 0xa9b0b6;
const INK: u32 = 0xf5f6f7;
const LIME: u32 = 0xc5fa54;
const LINE: u32 = 0x3b3e40;
const SEARCH: i32 = 5618;
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    #[default]
    Preview,
    Devices,
    Plan,
    Wall,
}
use Page::*;
#[derive(Clone, PartialEq, Eq, Debug)]
enum Act {
    Go(Page),
    Step(i32),
    Select(String),
    Host(String),
    Manage,
    Input(bool, String, Option<u64>),
    TogglePanes,
    Cmd(usize),
    Asym,
    Menu,
    Resume(String),
    Add,
}
#[derive(Default)]
pub struct Studio {
    pub target: String,
    pressed: Option<Act>,
    pub enabled: bool,
    pub requests: u64,
    pub add: bool,
    pub page: Page,
    hits: RefCell<Vec<(Rect, Act)>>,
    focus: Option<usize>,
    query: String,
    offset: usize,
    history: BTreeMap<String, u64>,
    seen: BTreeMap<String, u64>,
    pub error: String,
}
fn history_path(path: &std::path::Path) -> PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(".connections.json");
    p.into()
}
pub fn init(path: &std::path::Path, enabled: bool) -> Studio {
    Studio {
        enabled,
        history: std::fs::read(history_path(path))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default(),
        ..Default::default()
    }
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn age(t: u64) -> String {
    let secs = now().saturating_sub(t);
    match secs {
        0..=59 => "방금 전".into(),
        60..=3599 => format!("{}분 전", secs / 60),
        3600..=86399 => format!("{}시간 전", secs / 3600),
        _ => format!("{}일 전", secs / 86400),
    }
}
pub fn record(a: &mut App) {
    let mut changed = false;
    for (id, p) in &a.streams {
        if a.studio.seen.get(id) == Some(&p.generation)
            || !p.surface.interactive()
            || p.surface
                .presented
                .load(std::sync::atomic::Ordering::Acquire)
                == 0
        {
            continue;
        }
        a.studio.seen.insert(id.clone(), p.generation);
        a.studio.history.insert(p.address.to_string(), now());
        changed = true;
    }
    if changed {
        let path = history_path(&a.path);
        if let Err(e) = (|| -> std::io::Result<()> {
            let mut tmp = tempfile::NamedTempFile::new_in(
                path.parent().unwrap_or(std::path::Path::new(".")),
            )?;
            serde_json::to_writer(&mut tmp, &a.studio.history)?;
            tmp.persist(path)?;
            Ok(())
        })() {
            a.studio.error = format!("최근 접속 기록 저장 실패 · {e}");
        }
    }
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect {
        x,
        y,
        w: w.max(0),
        h: h.max(0),
    }
}
fn win(r: Rect) -> RECT {
    RECT {
        left: r.x,
        top: r.y,
        right: r.x + r.w,
        bottom: r.y + r.h,
    }
}
fn bounds(h: HWND) -> (i32, i32, i32) {
    unsafe {
        let mut r = RECT::default();
        GetClientRect(h, &mut r);
        (r.right, r.bottom, GetDpiForWindow(h).max(96) as i32)
    }
}
fn unit(h: HWND) -> impl Fn(i32) -> i32 {
    let (w, ht, dpi) = bounds(h);
    let k = (dpi as f32 / 96.)
        .min(w as f32 / 930.)
        .min(ht as f32 / 610.)
        .max(0.55);
    move |n| (n as f32 * k).round() as i32
}
fn title_h(h: HWND) -> i32 {
    36 * unsafe { GetDpiForWindow(h) } as i32 / 96
}
pub fn grid(h: HWND, a: &App, inset: bool) -> Scene {
    let (w, ht, _) = bounds(h);
    let u = unit(h);
    let mut s = Scene::default();
    match a.studio.page {
        Preview => {
            s.panes.push((
                a.active.clone(),
                rect(
                    u(29),
                    u(69) - title_h(h),
                    w - u(58),
                    ht - u(245) + title_h(h),
                ),
            ));
        }
        Wall => {
            s = a
                .view
                .scene(&a.doc, rect(u(18), u(62), w - u(36), ht - u(137)), u(44));
            if inset {
                for (_, r) in &mut s.panes {
                    *r = rect(
                        r.x + u(5),
                        r.y + u(5) - title_h(h),
                        r.w - u(10),
                        r.h - u(46) + title_h(h),
                    );
                }
            }
        }
        _ => {}
    }
    s
}
fn live(a: &App, id: &str) -> bool {
    a.streams.get(id).is_some_and(|p| p.surface.interactive())
}
fn addr(a: &App, id: &str) -> String {
    stream_address(a, id)
        .map(|x| x.to_string())
        .unwrap_or_default()
}
fn name(a: &App, id: &str) -> String {
    let key = addr(a, id);
    let p = a.doc["panes"]
        .as_array()
        .and_then(|ps| ps.iter().find(|p| p["id"] == id));
    a.doc["registeredHosts"][&key]["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| p?["name"].as_str().filter(|s| !s.is_empty()))
        .unwrap_or(if key.is_empty() { "빈 칸" } else { &key })
        .into()
}
fn task(a: &App, key: &str) -> String {
    let assigned = a.doc["panes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|p| p["id"].as_str().is_some_and(|id| addr(a, id) == key))
        .and_then(|p| p["target"].get("app").or_else(|| p.get("app")));
    let raw = assigned.and_then(Value::as_str).unwrap_or("");
    let running = key
        .parse::<std::net::SocketAddr>()
        .ok()
        .and_then(|ip| a.running_apps.get(&ip))
        .copied()
        .filter(|v| *v > 0)
        .map(u64::from);
    let app = running
        .or_else(|| assigned.and_then(Value::as_u64))
        .or_else(|| raw.parse().ok())
        .or(a.doc["applicationPreferences"][key]["direct"].as_u64());
    a.doc["cachedApplications"][key]
        .as_array()
        .and_then(|apps| apps.iter().find(|p| app.is_some() && p[0].as_u64() == app))
        .and_then(|v| v[1].as_str())
        .unwrap_or(raw)
        .into()
}
struct Ui<'a> {
    a: &'a App,
    dc: HDC,
}
impl Ui<'_> {
    fn card(&self, r: Rect, c: u32, edge: u32, round: i32) {
        if r.w > 0 && r.h > 0 {
            library::rounded(
                self.dc,
                win(r),
                library::rgb(c),
                library::rgb(edge),
                round,
                if edge == LIME { 2 } else { 1 },
            );
        }
    }
    fn label(&self, r: Rect, s: &str, c: u32, font: HFONT, center: bool) {
        if r.w <= 0 || r.h <= 0 {
            return;
        }
        unsafe {
            let dc = self.dc;
            let old = SelectObject(dc, font);
            SetTextColor(dc, library::rgb(c));
            DrawTextW(
                dc,
                wide(s).as_ptr(),
                -1,
                &mut win(r),
                DT_VCENTER
                    | DT_SINGLELINE
                    | DT_END_ELLIPSIS
                    | DT_NOPREFIX
                    | if center { DT_CENTER } else { 0 },
            );
            SelectObject(dc, old);
        }
    }
    fn hit(&self, r: Rect, act: Act) {
        let mut list = self.a.studio.hits.borrow_mut();
        if self.a.studio.focus == Some(list.len()) {
            unsafe {
                DrawFocusRect(self.dc, &win(r));
            }
        }
        list.push((r, act));
    }
    fn btn(&self, r: Rect, s: &str, act: Act, on: bool) {
        self.card(
            r,
            if on { LIME } else { CARD },
            if on { LIME } else { LINE },
            r.h,
        );
        self.label(r, s, if on { BG } else { INK }, appearance::font(), true);
        self.hit(r, act);
    }
    fn pic(&self, id: &str, r: Rect, main: bool, paint: bool) {
        if r.w <= 0 || r.h <= 0 {
            return;
        }
        let Some(p) = self.a.streams.get(id).filter(|p| !p.surface.disconnected()) else {
            self.card(r, 0x1b1e20, 0x1b1e20, 8);
            self.label(
                r,
                if addr(self.a, id).is_empty() {
                    "PC 선택"
                } else {
                    "연결 안 됨"
                },
                DIM,
                appearance::small(),
                true,
            );
            return;
        };
        unsafe {
            let save = SaveDC(self.dc);
            IntersectClipRect(self.dc, r.x, r.y, r.x + r.w, r.y + r.h);
            if main {
                draw_stream(self.dc, r, &mut win(r), p, true, paint);
            } else if let Some(image) = p.surface.picture.lock().unwrap().clone() {
                let mut info: BITMAPINFO = zeroed();
                info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                info.bmiHeader.biWidth = p.surface.settings.width;
                info.bmiHeader.biHeight = -p.surface.settings.height;
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 32;
                let dst = picture_rect(r, &p.surface);
                // Average source pixels when shrinking the live thumbnails. The
                // main stream keeps its configured presentation and brightness.
                SetStretchBltMode(self.dc, HALFTONE);
                SetBrushOrgEx(self.dc, 0, 0, null_mut());
                StretchDIBits(
                    self.dc,
                    dst.x,
                    dst.y,
                    dst.w,
                    dst.h,
                    0,
                    0,
                    p.surface.settings.width,
                    p.surface.settings.height,
                    image.as_ptr().cast(),
                    &info,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );
            }
            RestoreDC(self.dc, save);
        }
    }
}
fn hosts(a: &App) -> Vec<(String, String, String, u64)> {
    let mut items: Vec<_> = sidebar::registry(&a.doc)
        .into_iter()
        .map(|(key, v)| {
            let t = a.studio.history.get(&key).copied().unwrap_or(0);
            let label = v["name"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or(&key)
                .to_owned();
            let job = task(a, &key);
            (key, label, job, t)
        })
        .collect();
    items.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.1.cmp(&b.1)));
    items
}
fn search_box(h: HWND) -> Rect {
    let (w, _, _) = bounds(h);
    let u = unit(h);
    rect(w - u(438), u(95), u(398), u(34))
}
pub fn draw(h: HWND, out: HDC, a: &App, paint: bool) {
    let (w, ht, _) = bounds(h);
    if w < 40 || ht < 40 {
        return;
    }
    let u = unit(h);
    unsafe {
        // A single blit commits the frame, caption, selection and tool strip together.
        let dc = CreateCompatibleDC(out);
        if dc.is_null() {
            return;
        }
        let bmp = CreateCompatibleBitmap(out, w, ht);
        if bmp.is_null() {
            DeleteDC(dc);
            return;
        }
        let prev = SelectObject(dc, bmp);
        SetBkMode(dc, TRANSPARENT as i32);
        let ui = Ui { a, dc };
        let card = |r, c, e, d| ui.card(r, c, e, d);
        let label = |r, s: &str, c, f, center| ui.label(r, s, c, f, center);
        let btn = |r, s: &str, act, on| ui.btn(r, s, act, on);
        let small = w < u(1100);
        let make = |size: i32, weight: i32, base: HFONT| {
            let mut desc = LOGFONTW::default();
            GetObjectW(
                base,
                std::mem::size_of::<LOGFONTW>() as i32,
                (&mut desc as *mut LOGFONTW).cast(),
            );
            if small {
                desc.lfHeight = -u(size).max(12);
            }
            desc.lfWeight = weight;
            CreateFontIndirectW(&desc)
        };
        let f = make(17, 500, appearance::font());
        let sm = make(15, 400, appearance::small());
        let big = make(22, 650, appearance::heading());
        let page = a.studio.page;
        let ids = leaves(&a.doc["layout"]);
        let current = &a.active;
        let at = ids.iter().position(|id| id == current).unwrap_or(0);
        let sending = a.capture_input.is_some();
        let online = a
            .streams
            .values()
            .filter(|p| p.surface.interactive())
            .count();
        let active = name(a, current);
        let items = if matches!(page, Devices | Plan) {
            hosts(a)
        } else {
            Vec::new()
        };
        let total = ids.len();
        let go = if total == 1 {
            "단일 화면 열기".to_owned()
        } else {
            format!("▦    {total}분할 열기")
        };
        a.studio.hits.borrow_mut().clear();
        card(rect(0, 0, w, ht), BG, BG, 0);
        if page != Wall {
            card(rect(u(30), u(21), u(26), u(26)), LIME, LIME, u(13));
            card(rect(u(39), u(15), u(23), u(23)), BG, BG, u(12));
            label(rect(u(66), 0, u(155), u(67)), "Moonlight", INK, big, false);
            label(
                rect(u(211), 0, u(212), u(67)),
                match page {
                    Preview => "/     스튜디오 프리뷰",
                    Devices => "/     기기 관리",
                    _ => "/     공간 배치",
                },
                DIM,
                sm,
                false,
            );
            ui.hit(rect(0, 0, u(389), u(65)), Act::Go(Preview));
        } else {
            btn(
                rect(u(22), u(12), u(132), u(38)),
                "←   프리뷰",
                Act::Go(Preview),
                false,
            );
            let count = leaves(a.view.layout(&a.doc)).len();
            label(
                rect(w / 2 - u(100), 0, u(200), u(62)),
                &format!("▦   {count}분할"),
                INK,
                big,
                true,
            );
            if total > 2 {
                btn(
                    rect(u(165), u(12), u(108), u(38)),
                    if count == 2 {
                        "4칸 복귀"
                    } else {
                        "2칸 보기"
                    },
                    Act::TogglePanes,
                    false,
                );
            }
        }
        let mut x = w - u(456);
        for (txt, p) in [("프리뷰", Preview), ("기기", Devices), ("공간 배치", Plan)] {
            if page != p && !(page == Wall && p == Preview) {
                btn(rect(x, u(14), u(98), u(36)), txt, Act::Go(p), false);
                x += u(106);
            }
        }
        btn(rect(x, u(14), u(65), u(36)), "•••", Act::Menu, false);
        label(
            rect(w - u(168), 0, u(151), u(64)),
            &format!("●   연결 {online}대"),
            if online > 0 { LIME } else { DIM },
            f,
            true,
        );
        match page {
            Preview => {
                let box0 = content_rect(h, grid(h, a, true).panes[0].1);
                let empty = addr(a, current).is_empty() && sidebar::registry(&a.doc).is_empty();
                if live(a, current) {
                    ui.pic(current, box0, true, paint);
                    let task = task(a, &addr(a, current));
                    let title = if task.is_empty() {
                        active.clone()
                    } else {
                        format!("{active}     /     {task}")
                    };
                    let tw = (title.chars().count() as i32 * 14 + 36).min(460);
                    card(rect(u(51), u(87), u(tw), u(46)), BG, BG, 12);
                    label(
                        rect(u(63), u(87), u(tw - 24), u(46)),
                        &title,
                        INK,
                        big,
                        false,
                    );
                    if let Some(p) = a.streams.get(current) {
                        let s = &p.surface.settings;
                        let b = rect(w - u(238), u(92), u(184), u(34));
                        card(b, BG, BG, 18);
                        label(
                            b,
                            &format!("{} × {}   ·   {} FPS 설정", s.width, s.height, s.fps),
                            DIM,
                            sm,
                            true,
                        );
                    }
                } else {
                    card(box0, 0x1c1f21, CARD, 12);
                    let mid = box0.y + box0.h / 2;
                    let pending = a
                        .streams
                        .get(current)
                        .is_some_and(|p| !p.finished() && !p.surface.disconnected());
                    label(
                        rect(0, mid - u(92), w, u(50)),
                        if empty {
                            "첫 PC를 추가하세요"
                        } else if pending {
                            "첫 영상을 기다리는 중"
                        } else {
                            &active
                        },
                        INK,
                        big,
                        true,
                    );
                    label(
                        rect(0, mid - u(42), w, u(40)),
                        if empty {
                            "Sunshine을 실행한 PC를 찾거나 주소를 직접 입력하세요."
                        } else {
                            "영상이 연결되면 이곳에서 바로 볼 수 있습니다."
                        },
                        DIM,
                        f,
                        true,
                    );
                    if !pending {
                        btn(
                            rect(w / 2 - u(100), mid + u(12), u(200), u(49)),
                            if empty {
                                "+   PC 추가"
                            } else {
                                "PC 선택 및 연결"
                            },
                            if empty { Act::Add } else { Act::Manage },
                            true,
                        );
                    }
                }
                let y = box0.y + box0.h - u(92);
                if !empty {
                    card(rect(w / 2 - u(194), y, u(388), u(68)), BG, LINE, u(34));
                    btn(
                        rect(w / 2 - u(184), y + u(10), u(49), u(48)),
                        "←",
                        Act::Step(-1),
                        false,
                    );
                    label(
                        rect(w / 2 - u(135), y, u(91), u(68)),
                        &format!("{:02}   /   {total:02}", at + 1),
                        DIM,
                        sm,
                        true,
                    );
                    btn(
                        rect(w / 2 - u(44), y + u(10), u(49), u(48)),
                        "→",
                        Act::Step(1),
                        false,
                    );
                    btn(
                        rect(w / 2 + u(15), y + u(9), u(167), u(50)),
                        &go,
                        Act::Go(Wall),
                        true,
                    );
                }
                let chunk = if w >= u(970) { 4 } else { 3 };
                let first = at / chunk * chunk;
                let cell = (w - u(46)) / chunk as i32;
                for (j, id) in ids.iter().skip(first).take(chunk).enumerate() {
                    let r = rect(u(29) + j as i32 * cell, ht - u(158), cell - u(11), u(94));
                    let z = (r.w / 2).min(u(138));
                    card(r, CARD, if id == current { LIME } else { CARD }, u(9));
                    ui.pic(id, rect(r.x + u(9), r.y + u(9), z, u(76)), false, paint);
                    let tx = r.x + z + u(20);
                    let width = r.w - z - u(26);
                    label(
                        rect(tx, r.y + u(14), width, u(33)),
                        &name(a, id),
                        INK,
                        f,
                        false,
                    );
                    let job = task(a, &addr(a, id));
                    label(
                        rect(tx, r.y + u(47), width, u(29)),
                        if job.is_empty() {
                            if live(a, id) {
                                "보기"
                            } else {
                                "연결 대기"
                            }
                        } else {
                            &job
                        },
                        DIM,
                        sm,
                        false,
                    );
                    ui.hit(r, Act::Select(id.clone()));
                }
                if empty {
                    btn(
                        rect(u(35) + cell, ht - u(142), u(205), u(53)),
                        "같은 네트워크에서 찾기",
                        Act::Manage,
                        false,
                    );
                }
            }
            Wall => {
                for (id, r) in grid(h, a, true).panes {
                    let frame = content_rect(h, r);
                    if frame.h <= 0 || frame.w < 36 {
                        continue;
                    }
                    let sel = &id == current;
                    let on = sel && sending;
                    let col = if on { LIME } else { CARD };
                    let outline = rect(frame.x - 2, frame.y - 2, frame.w + 4, frame.h + u(36) + 3);
                    card(outline, col, if sel { LIME } else { CARD }, u(7));
                    ui.pic(&id, frame, true, paint);
                    let title = rect(frame.x, frame.y + frame.h, frame.w, u(36));
                    let job = task(a, &addr(a, &id));
                    label(
                        rect(title.x + u(12), title.y, title.w - u(145), title.h),
                        &format!("{}    {}", name(a, &id), job),
                        if on { BG } else { INK },
                        f,
                        false,
                    );
                    label(
                        rect(title.x + title.w - u(119), title.y, u(115), title.h),
                        if on {
                            "●   입력 중"
                        } else if sel {
                            "◉   선택"
                        } else {
                            "◉   보기"
                        },
                        if on {
                            BG
                        } else if sel {
                            LIME
                        } else {
                            DIM
                        },
                        sm,
                        true,
                    );
                    ui.hit(outline, Act::Select(id));
                }
            }
            Devices | Plan => {
                let plan = page == Plan;
                let x = if plan { w - u(375) } else { u(42) };
                let right = w - u(42);
                if plan {
                    let area = rect(u(31), u(92), x - u(58), ht - u(236));
                    for (id, r) in scene(&a.doc["layout"], area, u(42)).panes {
                        let j = ids.iter().position(|v| v == &id).unwrap_or(0);
                        let active = &id == current;
                        let r = rect(r.x + 3, r.y + 3, r.w - 6, r.h - 6);
                        card(
                            r,
                            if active { 0x2d3522 } else { CARD },
                            if active { LIME } else { LINE },
                            8,
                        );
                        label(
                            rect(r.x + u(18), r.y + u(6), r.w - u(30), u(42)),
                            &format!("{:02}   {}", j + 1, name(a, &id)),
                            if active { LIME } else { INK },
                            big,
                            false,
                        );
                        if r.h > u(113) {
                            ui.pic(
                                &id,
                                rect(r.x + u(19), r.y + u(54), r.w - u(38), r.h - u(95)),
                                false,
                                paint,
                            );
                        }
                        label(
                            rect(r.x + u(18), r.y + r.h - u(37), r.w - u(24), u(32)),
                            &task(a, &addr(a, &id)),
                            DIM,
                            sm,
                            false,
                        );
                        ui.hit(r, Act::Select(id));
                    }
                    let y = ht - u(128);
                    for (j, (txt, act)) in [
                        ("비대칭", Act::Asym),
                        ("균등", Act::Cmd(5233)),
                        ("4칸 구성", Act::Cmd(5206)),
                        ("저장", Act::Cmd(5210)),
                        ("불러오기", Act::Cmd(5211)),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let width = (x - u(42)) / 5;
                        btn(
                            rect(u(31) + j as i32 * width, y, width - u(7), u(40)),
                            txt,
                            act,
                            false,
                        );
                    }
                    label(
                        rect(x, u(94), right - x, u(47)),
                        "공간 배치",
                        INK,
                        big,
                        false,
                    );
                    label(
                        rect(x, u(145), right - x, u(60)),
                        &format!("{:02}번 칸에 배정할 PC   ·   선택하면 교환", at + 1),
                        LIME,
                        f,
                        false,
                    );
                } else {
                    label(
                        rect(x, u(84), u(384), u(60)),
                        "기기 라이브러리",
                        INK,
                        big,
                        false,
                    );
                    let field = search_box(h);
                    card(
                        rect(field.x - 8, field.y - 6, field.w + 16, field.h + 12),
                        CARD,
                        LINE,
                        9,
                    );
                    label(
                        rect(x, u(149), u(560), u(43)),
                        &format!("최근 PC   {:02}       /       최근 접속순 ↓", items.len()),
                        DIM,
                        sm,
                        false,
                    );
                    label(
                        rect(field.x, u(148), field.w, u(38)),
                        "PC 이름 또는 작업 검색     /",
                        DIM,
                        sm,
                        false,
                    );
                }
                let stride = u(if plan { 76 } else { 92 }).min(((ht - u(355)) / 4).max(u(64)));
                let start = u(202);
                let limit = ((ht - u(153) - start) / stride).max(1) as usize;
                let q = a.studio.query.trim().to_lowercase();
                let filtered: Vec<_> = items
                    .iter()
                    .filter(|(k, n, j, _)| {
                        plan || format!("{k} {n} {j}").to_lowercase().contains(&q)
                    })
                    .collect();
                let offset = a.studio.offset.min(filtered.len().saturating_sub(limit));
                if filtered.is_empty() {
                    label(
                        rect(x, start, right - x, u(100)),
                        if items.is_empty() {
                            "등록한 PC가 없습니다."
                        } else {
                            "검색 결과가 없습니다."
                        },
                        DIM,
                        f,
                        true,
                    );
                }
                for (row, (key, n, job, t)) in
                    filtered.into_iter().skip(offset).take(limit).enumerate()
                {
                    let id = ids.iter().find(|id| addr(a, id) == *key);
                    let y = start + row as i32 * stride;
                    let r = rect(x, y, right - x, stride - 3);
                    let sel = id == Some(current);
                    let connected = id.is_some_and(|i| live(a, i));
                    card(rect(x, y, right - x, 1), LINE, LINE, 0);
                    let xx = if plan { x } else { x + u(51) };
                    if !plan {
                        label(
                            rect(x, y, u(46), r.h),
                            &format!("{:02}", row + offset + 1),
                            DIM,
                            sm,
                            false,
                        );
                    }
                    let pw = u(if plan { 91 } else { 125 });
                    if let Some(id) = id {
                        ui.pic(id, rect(xx, y + u(10), pw, r.h - u(20)), false, paint);
                    } else {
                        card(rect(xx, y + u(10), pw, r.h - u(20)), CARD, LINE, 5);
                    }
                    let tx = xx + pw + u(16);
                    if plan {
                        label(
                            rect(tx, y + u(7), right - tx - u(109), u(34)),
                            n,
                            if sel { LIME } else { INK },
                            f,
                            false,
                        );
                        label(
                            rect(tx, y + u(40), right - tx - u(109), u(25)),
                            job,
                            DIM,
                            sm,
                            false,
                        );
                        let slot = id
                            .and_then(|id| ids.iter().position(|v| v == id))
                            .map(|j| format!("{:02} ↔ {:02} 교환", at + 1, j + 1))
                            .unwrap_or_else(|| "배정".into());
                        label(
                            rect(right - u(112), y, u(112), r.h),
                            if sel { "현재 배정" } else { &slot },
                            if sel { LIME } else { DIM },
                            sm,
                            true,
                        );
                        ui.hit(r, Act::Host(key.clone()));
                    } else {
                        label(
                            rect(tx, y, u(188), r.h),
                            n,
                            if sel { LIME } else { INK },
                            big,
                            false,
                        );
                        label(
                            rect(tx + u(192), y, (right - tx - u(632)).max(0), r.h),
                            job,
                            DIM,
                            f,
                            false,
                        );
                        let up = key
                            .parse()
                            .ok()
                            .and_then(|ip: std::net::SocketAddr| a.host_states.get(&ip).copied());
                        label(
                            rect(right - u(434), y, u(124), r.h),
                            if connected {
                                "●   연결됨"
                            } else if up == Some(true) {
                                "●   온라인"
                            } else if up == Some(false) {
                                "오프라인"
                            } else {
                                "확인 전"
                            },
                            if connected || up == Some(true) {
                                LIME
                            } else {
                                DIM
                            },
                            sm,
                            false,
                        );
                        let time = if *t == 0 {
                            "기록 없음".to_string()
                        } else {
                            age(*t)
                        };
                        label(rect(right - u(299), y, u(103), r.h), &time, DIM, sm, false);
                        btn(
                            rect(right - u(190), y + (r.h - u(37)) / 2, u(84), u(37)),
                            "관리",
                            Act::Host(key.clone()),
                            false,
                        );
                        btn(
                            rect(right - u(99), y + (r.h - u(37)) / 2, u(97), u(37)),
                            if connected {
                                "프리뷰"
                            } else if *t > 0 {
                                "재개"
                            } else {
                                "연결"
                            },
                            Act::Resume(key.clone()),
                            false,
                        );
                        ui.hit(
                            rect(x, y, right - u(196) - x, r.h),
                            Act::Resume(key.clone()),
                        );
                    }
                }
                btn(
                    rect(x, ht - u(133), u(119), u(44)),
                    "+ PC 추가",
                    Act::Add,
                    false,
                );
                btn(
                    rect(right - u(198), ht - u(133), u(198), u(44)),
                    if plan {
                        "이 배치로 열기  ↗"
                    } else {
                        &go
                    },
                    Act::Go(Wall),
                    true,
                );
            }
        }
        let yy = ht - u(58);
        if page == Wall {
            card(
                rect(w / 2 - u(278), yy - u(5), u(556), u(59)),
                CARD,
                LINE,
                u(30),
            );
        }
        let start = if page == Wall { w / 2 - u(253) } else { u(30) };
        let end = if page == Wall {
            w / 2 + u(260)
        } else {
            w - u(30)
        };
        let status = if sending {
            format!("●   {active} 입력 중")
        } else if !a.studio.error.is_empty() {
            a.studio.error.clone()
        } else if live(a, current) {
            format!("●   {active} 보기")
        } else {
            format!("○   {active}   ·   연결 대기")
        };
        label(
            rect(start, yy, end - start - u(235), u(44)),
            &status,
            if sending || live(a, current) {
                LIME
            } else {
                DIM
            },
            f,
            false,
        );
        if page == Preview && !addr(a, current).is_empty() {
            label(
                rect(end - u(414), yy, u(177), u(44)),
                &format!("{active} 선택"),
                INK,
                sm,
                true,
            );
        }
        for (j, (s, enable)) in [
            (
                "입력 시작",
                !sending && live(a, current) && matches!(page, Preview | Wall),
            ),
            ("입력 해제", sending),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(end - u(210) + j as i32 * u(110), yy, u(100), u(43));
            if enable {
                btn(
                    r,
                    s,
                    Act::Input(
                        j == 0,
                        current.clone(),
                        a.streams.get(current).map(|p| p.generation),
                    ),
                    true,
                );
            } else {
                card(r, BG, LINE, u(22));
                label(r, s, DIM, sm, true);
            }
        }
        BitBlt(out, 0, 0, w, ht, dc, 0, 0, SRCCOPY);
        for font in [f, sm, big] {
            DeleteObject(font);
        }
        SelectObject(dc, prev);
        DeleteObject(bmp);
        DeleteDC(dc);
    }
}
fn action(h: HWND, a: &mut App, act: Act) -> Result<(), String> {
    a.studio.focus = None;
    a.studio.error.clear();
    if !matches!(act, Act::Input(..)) {
        release_input(a);
    }
    let command = |cmd| unsafe {
        PostMessageW(h, WM_APP + 116, cmd, 0);
    };
    let resume = matches!(act, Act::Resume(_));
    match act {
        Act::Go(p) => {
            a.studio.target.clear();
            a.studio.page = p;
            a.studio.offset = 0;
            if matches!(p, Plan | Preview) {
                a.view.temporary = None;
            }
        }
        Act::Step(step) => {
            let ids = leaves(&a.doc["layout"]);
            let j = ids.iter().position(|k| k == &a.active).unwrap_or(0);
            a.active = ids[(j as i32 + step).rem_euclid(ids.len() as i32) as usize].clone();
        }
        Act::Select(id) => {
            if leaves(&a.doc["layout"]).contains(&id) {
                a.active = id;
            }
        }
        Act::Input(true, id, generation) => {
            // A reconnect between press and release must never arm a replacement session.
            if id != a.active
                || generation.is_none()
                || generation != a.streams.get(&id).map(|p| p.generation)
            {
                return Ok(());
            }
            if matches!(a.studio.page, Preview | Wall) {
                start_remote_input(h, a)?;
            }
        }
        Act::Input(false, ..) => release_input(a),
        Act::TogglePanes => {
            a.studio.page = Wall;
            // Resolve each queued click against the current layout, even before the next paint.
            command(5279);
        }
        Act::Menu => {
            if a.embedded {
                a.menu_requests += 1
            } else {
                command(5300)
            }
        }
        Act::Cmd(n) => command(n),
        Act::Manage | Act::Add => {
            if act == Act::Add {
                a.studio.target.clear();
            }
            a.studio.add = act == Act::Add;
            if a.embedded {
                a.studio.requests += 1;
            } else {
                command(5269);
            }
        }
        Act::Asym => {
            if a.doc["layout"]["children"]
                .as_array()
                .is_none_or(|c| c.len() != 2)
            {
                return Err("먼저 4칸 구성을 선택하세요.".into());
            }
            a.doc["layout"]["sizes"] = serde_json::json!([59, 41]);
            for (j, c) in a.doc["layout"]["children"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .enumerate()
            {
                if c["children"].as_array().is_some_and(|v| v.len() == 2) {
                    c["sizes"] = if j == 0 {
                        serde_json::json!([58, 42])
                    } else {
                        serde_json::json!([41, 59])
                    };
                }
            }
        }
        Act::Host(key) | Act::Resume(key) => {
            let existing = leaves(&a.doc["layout"])
                .into_iter()
                .find(|id| addr(a, id) == key);
            if a.studio.page == Plan {
                if let Some(id) = existing {
                    if id != a.active {
                        swap(&mut a.doc["layout"], &a.active, &id);
                        a.active = id;
                    }
                } else {
                    set_host(a, key.parse().map_err(|_| "주소를 확인하세요")?)?;
                }
            } else {
                if let Some(id) = existing {
                    a.active = id;
                }
                if resume && addr(a, &a.active) == key {
                    if !live(a, &a.active) && a.streams.get(&a.active).is_none_or(|p| p.finished())
                    {
                        let id = a.active.clone();
                        connect_stream(a, &id)?;
                    }
                    a.studio.page = Preview;
                } else {
                    a.studio.target = key;
                    return action(h, a, Act::Manage);
                }
            }
        }
    }
    Ok(())
}
pub fn sync(h: HWND, a: &mut App, visible: bool) {
    record(a);
    unsafe {
        let field = GetDlgItem(h, SEARCH);
        let show = visible && a.studio.enabled && a.studio.page == Devices;
        if !show {
            if IsWindowVisible(field) != 0 {
                ShowWindow(field, SW_HIDE);
            }
            return;
        }
        let r = search_box(h);
        let mut old = RECT::default();
        GetWindowRect(field, &mut old);
        let mut p = POINT {
            x: old.left,
            y: old.top,
        };
        ScreenToClient(h, &mut p);
        if IsWindowVisible(field) == 0 || p.x != r.x || p.y != r.y || old.right - old.left != r.w {
            SetWindowPos(
                field,
                HWND_TOP,
                r.x,
                r.y,
                r.w,
                r.h,
                SWP_SHOWWINDOW | SWP_NOACTIVATE,
            );
        }
        let mut text = [0u16; 257];
        let n = GetWindowTextW(field, text.as_mut_ptr(), 257);
        let q = String::from_utf16_lossy(&text[..n as usize]);
        if a.studio.query != q {
            a.studio.query = q;
            a.studio.offset = 0;
            a.studio.focus = None;
            InvalidateRect(h, null(), 0);
        }
    }
}
pub fn create(h: HWND) {
    unsafe {
        let f = CreateWindowExW(
            0,
            wide("EDIT").as_ptr(),
            wide("").as_ptr(),
            WS_CHILD | ES_AUTOHSCROLL as u32 | WS_TABSTOP,
            0,
            0,
            1,
            1,
            h,
            SEARCH as HMENU,
            GetModuleHandleW(null()),
            null(),
        );
        SendMessageW(f, WM_SETFONT, appearance::font() as usize, 0);
        SendMessageW(f, 0x00c5, 256, 0);
    }
}
pub fn message(h: HWND, m: &MSG) -> bool {
    unsafe {
        let field = GetDlgItem(h, SEARCH);
        if m.hwnd != h && m.hwnd != field {
            return false;
        }
        if !matches!(
            m.message,
            WM_LBUTTONDOWN | WM_LBUTTONUP | WM_KEYDOWN | WM_MOUSEWHEEL
        ) {
            return false;
        }
        let mut focus = false;
        let mut search = false;
        let consumed = APP.with_borrow_mut(|s| {
            let a = s.as_mut().unwrap();
            if !a.studio.enabled {
                return false;
            }
            let p = a.studio.page;
            let k = m.wParam as u16;
            let sending = a.capture_input.is_some();
            if a.ime && m.message == WM_KEYDOWN {
                return false;
            }
            if m.hwnd == field
                && !(m.message == WM_KEYDOWN && matches!(k, VK_ESCAPE | VK_TAB | VK_RETURN))
            {
                return false;
            }
            let act = match m.message {
                WM_MOUSEWHEEL if matches!(p, Plan | Devices) => {
                    let last = sidebar::registry(&a.doc).len().saturating_sub(1);
                    if (m.wParam >> 16) as i16 > 0 {
                        a.studio.offset = a.studio.offset.saturating_sub(1)
                    } else {
                        a.studio.offset = (a.studio.offset + 1).min(last)
                    };
                    None
                }
                WM_LBUTTONDOWN | WM_LBUTTONUP => {
                    let x = m.lParam as i16 as i32;
                    let y = (m.lParam >> 16) as i16 as i32;
                    let found = a
                        .studio
                        .hits
                        .borrow()
                        .iter()
                        .find(|(r, _)| r.contains(x, y))
                        .map(|v| v.1.clone());
                    if sending && !matches!(found, Some(Act::Input(false, ..))) {
                        // Consume local chrome, including the floating tools over the image.
                        // Only the captured picture is eligible for remote pointer input.
                        if matches!(found, Some(Act::Select(ref id)) if *id==a.active)
                            || found.is_none()
                        {
                            if geometry(h, a).panes.iter().any(|(id, r)| {
                                *id == a.active && content_rect(h, *r).contains(x, y)
                            }) {
                                return false;
                            }
                        }
                        a.studio.pressed = None;
                        return true;
                    }
                    if m.message == WM_LBUTTONUP {
                        let pressed = a.studio.pressed.take();
                        if pressed.is_none() {
                            return !sending;
                        }
                        if found != pressed {
                            return true;
                        }
                        found
                    } else {
                        a.studio.pressed = found;
                        focus = true;
                        None
                    }
                }
                WM_KEYDOWN if !sending && m.lParam & (1 << 30) == 0 => {
                    if m.hwnd == field {
                        focus = true;
                    }
                    match k {
                        VK_ESCAPE if m.hwnd == field => None,
                        VK_ESCAPE if p != Preview => Some(Act::Go(Preview)),
                        VK_F4 if a.embedded => Some(Act::Menu),
                        VK_F4 | 191 if p == Devices || (!a.embedded && k == VK_F4) => {
                            a.studio.page = Devices;
                            search = true;
                            return true;
                        }
                        VK_F2 if a.embedded => Some(Act::Go(Devices)),
                        VK_F3 if a.embedded => Some(Act::Go(Wall)),
                        VK_PRIOR | VK_NEXT if matches!(p, Devices | Plan) => {
                            let last = sidebar::registry(&a.doc).len().saturating_sub(1);
                            a.studio.offset = if k == VK_PRIOR {
                                a.studio.offset.saturating_sub(1)
                            } else {
                                (a.studio.offset + 1).min(last)
                            };
                            None
                        }
                        VK_LEFT | VK_RIGHT if p == Preview => {
                            Some(Act::Step(if k == VK_LEFT { -1 } else { 1 }))
                        }
                        VK_TAB => {
                            focus = true;
                            let len = a.studio.hits.borrow().len();
                            if len > 0 {
                                let back =
                                    GetKeyState(VK_SHIFT as i32) < 0 || m.lParam & (1 << 25) != 0;
                                a.studio.focus = Some(a.studio.focus.map_or(
                                    if back { len - 1 } else { 0 },
                                    |j| {
                                        if back {
                                            (j + len - 1) % len
                                        } else {
                                            (j + 1) % len
                                        }
                                    },
                                ));
                            }
                            None
                        }
                        VK_RETURN | VK_SPACE if a.studio.focus.is_some() => a
                            .studio
                            .hits
                            .borrow()
                            .get(a.studio.focus.unwrap())
                            .map(|v| v.1.clone()),
                        VK_RETURN if m.hwnd == field => a
                            .studio
                            .hits
                            .borrow()
                            .iter()
                            .find(|v| matches!(v.1, Act::Resume(_)))
                            .map(|v| v.1.clone()),
                        VK_F9 if !matches!(p, Wall | Preview) => return true,
                        _ => return false,
                    }
                }
                _ => return false,
            };
            if let Some(act) = act {
                if let Err(e) = action(h, a, act) {
                    a.studio.error = e;
                }
            }
            true
        });
        if search {
            APP.with_borrow_mut(|s| sync(h, s.as_mut().unwrap(), true));
            SetFocus(field);
        } else if focus {
            SetFocus(h);
        }
        if consumed {
            InvalidateRect(h, null(), 0);
        }
        consumed
    }
}
