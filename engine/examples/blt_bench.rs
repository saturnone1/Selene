// Dev-only: cost of the stream paint (StretchDIBits) at common sizes and modes.
use std::{mem::zeroed, time::Instant};
use windows_sys::Win32::Graphics::Gdi::*;
fn main() {
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let dc = CreateCompatibleDC(screen);
        for (sw, sh, dw, dh) in [(1920, 1080, 1200, 675), (1920, 1080, 1920, 1080), (1920, 1080, 2400, 1350), (1280, 720, 1200, 675)] {
            let bmp = CreateCompatibleBitmap(screen, 2600, 1500);
            SelectObject(dc, bmp as _);
            let img = vec![0x80u8; (sw * sh * 4) as usize];
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = sw;
            info.bmiHeader.biHeight = -sh;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            for (name, mode) in [("COLORONCOLOR", COLORONCOLOR), ("HALFTONE", HALFTONE)] {
                SetStretchBltMode(dc, mode as i32);
                SetBrushOrgEx(dc, 0, 0, std::ptr::null_mut());
                let n = 60;
                let t = Instant::now();
                for _ in 0..n {
                    StretchDIBits(dc, 0, 0, dw, dh, 0, 0, sw, sh, img.as_ptr().cast(), &info, DIB_RGB_COLORS, SRCCOPY);
                }
                println!("{sw}x{sh} -> {dw}x{dh} {name}: {:.2} ms/frame", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
            }
            DeleteObject(bmp as _);
        }
    }
}
