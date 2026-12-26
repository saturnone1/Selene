// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use super::*;

struct Style {
    key: (String, String, i32, i32),
    colors: [u32; 10],
    brushes: [HBRUSH; 3],
    font: HFONT,
    heading: HFONT,
    small: HFONT,
    symbol: HFONT,
}
impl Drop for Style {
    fn drop(&mut self) {
        unsafe {
            for brush in self.brushes {
                if !brush.is_null() {
                    DeleteObject(brush);
                }
            }
            DeleteObject(self.heading);
            DeleteObject(self.small);
            DeleteObject(self.symbol);
            if !self.font.is_null() {
                DeleteObject(self.font);
            }
        }
    }
}
thread_local! {static STYLE:RefCell<Option<Style>>=const{RefCell::new(None)};}
pub fn sync(h: HWND, doc: &Value) {
    let value = &doc["appearance"];
    let theme = value["theme"].as_str().unwrap_or("dark");
    let family = value["font"].as_str().unwrap_or("noto-sans-kr");
    let size = value["fontSize"].as_i64().unwrap_or(16).clamp(12, 20) as i32;
    let dpi = unsafe { GetDpiForWindow(h) } as i32;
    let key = (theme.to_owned(), family.to_owned(), size, dpi);
    if STYLE.with_borrow(|s| s.as_ref().is_some_and(|s| s.key == key)) {
        return;
    }
    unsafe {
        // COLORREF stores the red byte first.
        static FONTS: std::sync::Once = std::sync::Once::new();
        FONTS.call_once(|| {
            for font in [
                include_bytes!("../../app/res/fonts/Pretendard-Regular.otf").as_slice(),
                include_bytes!("../../app/res/fonts/Pretendard-SemiBold.otf").as_slice(),
                include_bytes!("../../app/res/fonts/NotoSansKR.ttf").as_slice(),
            ] {
                let mut count = 0;
                AddFontMemResourceEx(font.as_ptr().cast(), font.len() as u32, null(), &mut count);
            }
        });
        let dark = theme == "dark" || (theme == "system" && GetSysColor(COLOR_WINDOW) & 255 < 100);
        let colors = if dark {
            [
                0x242729, 0x34383a, 0xc5fa54, 0xf5f6f7, 0x1e2022, 0x121416, 0x3b3e40, 0xa9b0b6,
                0x899495, 0x384526,
            ]
        } else {
            [
                0xffffff, 0xe8eef7, 0x075f68, 0x192a3e, 0xffffff, 0xf6f8fa, 0xcdd7e5, 0x4b5e76,
                0x7e8fa7, 0xdaf1ec,
            ]
        }
        .map(|v| ((v & 255) << 16) | (v & 0xff00) | (v >> 16));
        let face = match family {
            "noto-sans-kr" => "Noto Sans KR",
            "pretendard" => "Pretendard",
            _ => "Segoe UI",
        };
        let font = CreateFontW(
            -((size * dpi + 48) / 96),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide(face).as_ptr(),
        );
        let style = Style {
            key,
            colors,
            brushes: [
                CreateSolidBrush(colors[0]),
                CreateSolidBrush(colors[1]),
                CreateSolidBrush(colors[2]),
            ],
            small: CreateFontW(-((size-2)*dpi/96),0,0,0,400,0,0,0,1,0,0,5,0,wide(face).as_ptr()),
            symbol: CreateFontW(-(16*dpi/96),0,0,0,400,0,0,0,1,0,0,5,0,wide("Segoe MDL2 Assets").as_ptr()),
            heading: CreateFontW(
                -((size + 6) * dpi / 96),
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                wide(face).as_ptr(),
            ),
            font,
        };
        // Replace each control's font before releasing its previous GDI handle.
        let mut ctl = GetWindow(h, GW_CHILD);
        while !ctl.is_null() {
            if GetDlgCtrlID(ctl) > 0 {
                SendMessageW(ctl, WM_SETFONT, font as usize, 1);
            }
            ctl = GetWindow(ctl, GW_HWNDNEXT);
        }
        STYLE.with_borrow_mut(|s| *s = Some(style));
        InvalidateRect(h, null(), 1);
    }
}
pub fn brush(index: usize) -> HBRUSH {
    STYLE.with_borrow(|s| {
        s.as_ref()
            .map(|s| s.brushes[index])
            .filter(|v| !v.is_null())
            .unwrap_or_else(|| unsafe {
                GetSysColorBrush([COLOR_WINDOW, COLOR_BTNFACE, COLOR_HIGHLIGHT][index])
            })
    })
}
pub fn color(index: usize) -> u32 {
    STYLE.with_borrow(|s| {
        s.as_ref()
            .map(|s| s.colors[index])
            .unwrap_or_else(|| unsafe {
                GetSysColor(
                    [
                        COLOR_WINDOW,
                        COLOR_BTNFACE,
                        COLOR_HIGHLIGHT,
                        COLOR_WINDOWTEXT,
                        COLOR_HIGHLIGHTTEXT,
                        COLOR_WINDOW,
                        COLOR_WINDOWFRAME,
                        COLOR_GRAYTEXT,
                        COLOR_WINDOWFRAME,
                        COLOR_BTNFACE,
                    ][index],
                )
            })
    })
}
pub fn font() -> HFONT {
    STYLE.with_borrow(|s| {
        s.as_ref()
            .map(|s| s.font)
            .filter(|f| !f.is_null())
            .unwrap_or_else(|| unsafe { GetStockObject(DEFAULT_GUI_FONT) })
    })
}

pub fn heading() -> HFONT {
    STYLE.with_borrow(|s| {
        s.as_ref()
            .map(|s| s.heading)
            .unwrap_or_else(|| unsafe { GetStockObject(DEFAULT_GUI_FONT) })
    })
}

pub fn small()->HFONT {
    STYLE.with_borrow(|s|s.as_ref().map(|s|s.small)).unwrap_or_else(font)
}
pub fn navigation(dc:HDC,mut r:RECT,workspace:bool,active:bool,label:&str,focus:bool) {
    unsafe {
        let dpi=GetDeviceCaps(dc,LOGPIXELSX as i32).max(96);
        let scale=|n|n*dpi/96;
        let surface=if active {9}else{0};
        library::rounded(dc,r,color(surface),color(if focus{2}else{surface}),scale(6),if focus{2}else{1});
        let old=SelectObject(dc,STYLE.with_borrow(|s|s.as_ref().map(|s|s.symbol)).unwrap_or_else(font));
        SetBkMode(dc,TRANSPARENT as i32);
        SetTextColor(dc,color(3));
        r.left+=scale(10);
        DrawTextW(dc,wide(if workspace {"\u{e80a}"}else{"\u{e7f4}"}).as_ptr(),-1,&mut r,DT_VCENTER|DT_SINGLELINE);
        SelectObject(dc,font());
        r.left+=scale(22);
        DrawTextW(dc,wide(label).as_ptr(),-1,&mut r,DT_VCENTER|DT_SINGLELINE|DT_END_ELLIPSIS|DT_NOPREFIX);
        SelectObject(dc,old);
    }
}

pub fn symbol_font()->HFONT {
    STYLE.with_borrow(|s|s.as_ref().map(|s|s.symbol)).unwrap_or_else(font)
}
