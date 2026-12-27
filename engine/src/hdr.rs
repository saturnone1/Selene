// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! HDR10 support shared by negotiation, control metadata and the decoded-picture path.
//!
//! The 10-bit PQ/BT.2020 picture goes to the workspace window untouched (`pack_yuv10`). Its shader
//! converts it for an scRGB swap chain on a monitor in HDR mode, and tone maps it on any other.
//! `tone_map` is the same conversion on the CPU, for a window that has not got the shader.

/// Mastering display metadata sent by Sunshine with the HDR mode control message.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Metadata {
    pub primaries: [(u16, u16); 3],
    pub white_point: (u16, u16),
    pub max_display_luminance: u16,
    pub min_display_luminance: u16,
    pub max_content_light: u16,
    pub max_frame_average_light: u16,
    pub max_full_frame_luminance: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mode {
    pub enabled: bool,
    pub metadata: Option<Metadata>,
}

/// Control message type used by Sunshine for HDR mode changes.
pub const CONTROL_HDR_MODE: u16 = 0x010e;

/// Parse the payload of a host HDR-mode control message: enable byte plus 13 LE u16 fields.
pub fn parse_mode(payload: &[u8]) -> Option<Mode> {
    let enabled = *payload.first()? != 0;
    let words = &payload[1..];
    let metadata = (words.len() >= 26).then(|| {
        let w = |i: usize| u16::from_le_bytes([words[i * 2], words[i * 2 + 1]]);
        Metadata {
            primaries: [(w(0), w(1)), (w(2), w(3)), (w(4), w(5))],
            white_point: (w(6), w(7)),
            max_display_luminance: w(8),
            min_display_luminance: w(9),
            max_content_light: w(10),
            max_frame_average_light: w(11),
            max_full_frame_luminance: w(12),
        }
    });
    Some(Mode { enabled, metadata })
}

impl Metadata {
    /// Brightest luminance in nits that the tone map should preserve.
    pub fn peak_nits(&self) -> f32 {
        let v = if self.max_content_light > 0 {
            self.max_content_light
        } else {
            self.max_display_luminance
        };
        if v == 0 {
            1000.0
        } else {
            f32::from(v).clamp(203.0, 10000.0)
        }
    }
}

/// Byte length of one 10-bit planar frame (`yuv420p10le` or `yuv444p10le`).
pub fn frame_bytes(width: usize, height: usize, full_chroma: bool) -> usize {
    let luma = width * height;
    2 * if full_chroma {
        luma * 3
    } else {
        luma + 2 * width.div_ceil(2) * height.div_ceil(2)
    }
}

/// Whether the workspace windows take packed pictures now. Set by the user interface, which owns the
/// windows; its shader shows them in HDR or tone maps them. Otherwise `tone_map` does that here.
pub static OUTPUT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Run `line` for every row of `out`, on a few threads: one thread is too slow for 1080p60.
fn rows(out: &mut [u8], stride: usize, line: impl Fn(usize, &mut [u8]) + Sync) {
    if stride == 0 {
        return;
    }
    let workers = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 8));
    let share = (out.len() / stride).div_ceil(workers).max(16);
    let line = &line;
    std::thread::scope(|scope| {
        for (part, block) in out.chunks_mut(share * stride).enumerate() {
            scope.spawn(move || {
                for (i, row) in block.chunks_mut(stride).enumerate() {
                    line(part * share + i, row);
                }
            });
        }
    });
}

/// Pack a 10-bit planar frame into one little-endian word per pixel: Y, Cb and Cr in bits 0, 10
/// and 20, the top two bits set. Nothing is rounded; the window's shader does the colour maths.
pub fn pack_yuv10(src: &[u8], width: usize, height: usize, full_chroma: bool) -> Option<Vec<u8>> {
    if src.len() != frame_bytes(width, height, full_chroma) {
        return None;
    }
    let (cw, ch, shift) = if full_chroma {
        (width, height, 0)
    } else {
        (width.div_ceil(2), height.div_ceil(2), 1)
    };
    let (luma, rest) = src.split_at(width * height * 2);
    let (cb, cr) = rest.split_at(cw * ch * 2);
    let mut out = vec![0u8; width * height * 4];
    let word = |row: &[u8], i: usize| u32::from(u16::from_le_bytes([row[i * 2], row[i * 2 + 1]]) & 0x3ff);
    rows(&mut out, width * 4, |y, line| {
        let c = (y >> shift) * cw * 2;
        let (luma, cb, cr) = (&luma[y * width * 2..][..width * 2], &cb[c..][..cw * 2], &cr[c..][..cw * 2]);
        for (x, pixel) in line.chunks_exact_mut(4).enumerate() {
            let v = word(luma, x) | word(cb, x >> shift) << 10 | word(cr, x >> shift) << 20 | 3 << 30;
            pixel.copy_from_slice(&v.to_le_bytes());
        }
    });
    Some(out)
}

fn pq_to_nits(e: f32) -> f32 {
    const M1: f32 = 2610.0 / 16384.0;
    const M2: f32 = 2523.0 / 4096.0 * 128.0;
    const C1: f32 = 3424.0 / 4096.0;
    const C2: f32 = 2413.0 / 4096.0 * 32.0;
    const C3: f32 = 2392.0 / 4096.0 * 32.0;
    let p = e.clamp(0.0, 1.0).powf(1.0 / M2);
    10000.0 * ((p - C1).max(0.0) / (C2 - C3 * p)).powf(1.0 / M1)
}

fn srgb(l: f32) -> u8 {
    let l = l.clamp(0.0, 1.0);
    let v = if l <= 0.003_130_8 {
        l * 12.92
    } else {
        1.055 * l.powf(1.0 / 2.4) - 0.055
    };
    (v * 255.0 + 0.5) as u8
}

/// Convert one limited-range BT.2020 PQ frame to BGRA8. SDR white is 203 nits and highlights
/// roll off with an extended Reinhard curve on the brightest channel so hue is preserved.
pub fn tone_map(
    src: &[u8],
    width: usize,
    height: usize,
    full_chroma: bool,
    peak: f32,
) -> Option<Vec<u8>> {
    if src.len() != frame_bytes(width, height, full_chroma) {
        return None;
    }
    let sample = |plane: &[u8], i: usize| {
        f32::from(u16::from_le_bytes([plane[i * 2], plane[i * 2 + 1]]) & 0x3ff)
    };
    let (cw, ch) = if full_chroma {
        (width, height)
    } else {
        (width.div_ceil(2), height.div_ceil(2))
    };
    let (y_plane, rest) = src.split_at(width * height * 2);
    let (u_plane, v_plane) = rest.split_at(cw * ch * 2);
    let pq: Vec<f32> = (0..1024).map(|c| pq_to_nits(c as f32 / 1023.0)).collect();
    let oetf: Vec<u8> = (0..4096).map(|i| srgb(i as f32 / 4095.0)).collect();
    let white = peak.max(203.0) / 203.0;
    let lut = |e: f32| pq[(e.clamp(0.0, 1.0) * 1023.0 + 0.5) as usize] / 203.0;
    let mut out = vec![255u8; width * height * 4];
    rows(&mut out, width * 4, |y, line| {
        for x in 0..width {
            let (cx, cy) = if full_chroma { (x, y) } else { (x / 2, y / 2) };
            let yy = (sample(y_plane, y * width + x) - 64.0) / 876.0;
            let cb = (sample(u_plane, cy * cw + cx) - 512.0) / 896.0;
            let cr = (sample(v_plane, cy * cw + cx) - 512.0) / 896.0;
            let r = yy + 1.4746 * cr;
            let b = yy + 1.8814 * cb;
            let g = (yy - 0.2627 * r - 0.0593 * b) / 0.6780;
            let (r, g, b) = (lut(r), lut(g), lut(b));
            let m = r.max(g).max(b);
            let k = if m > 0.0 {
                m * (1.0 + m / (white * white)) / (1.0 + m) / m
            } else {
                1.0
            };
            let (r, g, b) = (r * k, g * k, b * k);
            // BT.2020 to BT.709 primaries in linear light.
            let lr = 1.6605 * r - 0.5876 * g - 0.0728 * b;
            let lg = -0.1246 * r + 1.1329 * g - 0.0083 * b;
            let lb = -0.0182 * r - 0.1006 * g + 1.1187 * b;
            let at = |v: f32| oetf[(v.clamp(0.0, 1.0) * 4095.0 + 0.5) as usize];
            let o = x * 4;
            line[o] = at(lb);
            line[o + 1] = at(lg);
            line[o + 2] = at(lr);
        }
    });
    Some(out)
}

/// 10-bit limited-range BT.709 frame to BGRA8 for a host that reports HDR mode off.
pub fn sdr_10bit_to_bgra(
    src: &[u8],
    width: usize,
    height: usize,
    full_chroma: bool,
) -> Option<Vec<u8>> {
    if src.len() != frame_bytes(width, height, full_chroma) {
        return None;
    }
    let sample = |plane: &[u8], i: usize| {
        f32::from(u16::from_le_bytes([plane[i * 2], plane[i * 2 + 1]]) & 0x3ff)
    };
    let (cw, ch) = if full_chroma {
        (width, height)
    } else {
        (width.div_ceil(2), height.div_ceil(2))
    };
    let (y_plane, rest) = src.split_at(width * height * 2);
    let (u_plane, v_plane) = rest.split_at(cw * ch * 2);
    let mut out = vec![255u8; width * height * 4];
    rows(&mut out, width * 4, |y, line| {
        for x in 0..width {
            let (cx, cy) = if full_chroma { (x, y) } else { (x / 2, y / 2) };
            let yy = (sample(y_plane, y * width + x) - 64.0) / 876.0;
            let cb = (sample(u_plane, cy * cw + cx) - 512.0) / 896.0;
            let cr = (sample(v_plane, cy * cw + cx) - 512.0) / 896.0;
            let r = yy + 1.5748 * cr;
            let b = yy + 1.8556 * cb;
            let g = (yy - 0.2126 * r - 0.0722 * b) / 0.7152;
            let o = x * 4;
            line[o] = (b.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            line[o + 1] = (g.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            line[o + 2] = (r.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    });
    Some(out)
}

/// Convert one limited-range BT.2020 PQ frame to packed `R10G10B10A2` (little-endian words) without
/// tone mapping, for an HDR10 swap chain whose color space is `RGB_FULL_G2084_NONE_P2020`.
pub fn to_r10g10b10a2_pq(
    src: &[u8],
    width: usize,
    height: usize,
    full_chroma: bool,
) -> Option<Vec<u8>> {
    if src.len() != frame_bytes(width, height, full_chroma) {
        return None;
    }
    let sample = |plane: &[u8], i: usize| {
        f32::from(u16::from_le_bytes([plane[i * 2], plane[i * 2 + 1]]) & 0x3ff)
    };
    let (cw, ch) = if full_chroma {
        (width, height)
    } else {
        (width.div_ceil(2), height.div_ceil(2))
    };
    let (y_plane, rest) = src.split_at(width * height * 2);
    let (u_plane, v_plane) = rest.split_at(cw * ch * 2);
    let mut out = Vec::with_capacity(width * height * 4);
    let code = |v: f32| (v.clamp(0.0, 1.0) * 1023.0 + 0.5) as u32;
    for y in 0..height {
        for x in 0..width {
            let (cx, cy) = if full_chroma { (x, y) } else { (x / 2, y / 2) };
            let yy = (sample(y_plane, y * width + x) - 64.0) / 876.0;
            let cb = (sample(u_plane, cy * cw + cx) - 512.0) / 896.0;
            let cr = (sample(v_plane, cy * cw + cx) - 512.0) / 896.0;
            let r = yy + 1.4746 * cr;
            let b = yy + 1.8814 * cb;
            let g = (yy - 0.2627 * r - 0.0593 * b) / 0.6780;
            let word = code(r) | code(g) << 10 | code(b) << 20 | 3 << 30;
            out.extend(word.to_le_bytes());
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(w: usize, h: usize, y: u16, c: u16) -> Vec<u8> {
        let n = w * h;
        let cn = w.div_ceil(2) * h.div_ceil(2);
        let mut v = Vec::new();
        for _ in 0..n {
            v.extend(y.to_le_bytes());
        }
        for _ in 0..cn * 2 {
            v.extend(c.to_le_bytes());
        }
        v
    }

    #[test]
    fn parses_mode_and_tolerates_short_metadata() {
        let mut p = vec![1u8];
        for i in 1..=13u16 {
            p.extend(i.to_le_bytes());
        }
        let m = parse_mode(&p).unwrap();
        assert!(m.enabled);
        let md = m.metadata.unwrap();
        assert_eq!(md.primaries[2], (5, 6));
        assert_eq!(md.white_point, (7, 8));
        assert_eq!(
            (md.max_content_light, md.max_full_frame_luminance),
            (11, 13)
        );
        assert_eq!(
            parse_mode(&[0]).unwrap(),
            Mode {
                enabled: false,
                metadata: None
            }
        );
        assert!(parse_mode(&[]).is_none());
    }

    #[test]
    fn peak_prefers_content_light_then_display_then_default() {
        let mut m = Metadata {
            max_display_luminance: 4000,
            ..Default::default()
        };
        assert_eq!(m.peak_nits(), 4000.0);
        m.max_content_light = 1000;
        assert_eq!(m.peak_nits(), 1000.0);
        assert_eq!(Metadata::default().peak_nits(), 1000.0);
    }

    #[test]
    fn sdr_fallback_keeps_gamma_encoded_levels() {
        let mid = sdr_10bit_to_bgra(&frame(2, 2, 502, 512), 2, 2, false).unwrap();
        assert!((i32::from(mid[0]) - 128).abs() <= 2 && mid[0] == mid[2]);
        assert!(sdr_10bit_to_bgra(&[0; 3], 2, 2, false).is_none());
    }

    #[test]
    fn hdr10_swapchain_pack_keeps_pq_codes() {
        let w = to_r10g10b10a2_pq(&frame(2, 2, 940, 512), 2, 2, false).unwrap();
        let word = u32::from_le_bytes(w[..4].try_into().unwrap());
        assert_eq!(
            (word & 0x3ff, word >> 10 & 0x3ff, word >> 20 & 0x3ff),
            (1023, 1023, 1023)
        );
        assert_eq!(word >> 30, 3);
        let b = to_r10g10b10a2_pq(&frame(2, 2, 64, 512), 2, 2, false).unwrap();
        assert_eq!(
            u32::from_le_bytes(b[..4].try_into().unwrap()) & 0x3fff_ffff,
            0
        );
        assert!(to_r10g10b10a2_pq(&[0; 3], 2, 2, false).is_none());
    }

    #[test]
    fn gpu_pack_keeps_every_ten_bit_code_in_place() {
        for (full, w, h) in [(false, 5, 35), (true, 4, 40)] {
            let n = frame_bytes(w, h, full) / 2;
            let src: Vec<u8> = (0..n).flat_map(|i| ((i * 7 % 1024) as u16).to_le_bytes()).collect();
            let at = |i: usize| (i * 7 % 1024) as u32;
            let (cw, ch, s) = if full { (w, h, 0) } else { (w.div_ceil(2), h.div_ceil(2), 1) };
            let out = pack_yuv10(&src, w, h, full).unwrap();
            for y in 0..h {
                for x in 0..w {
                    let word = u32::from_le_bytes(out[(y * w + x) * 4..][..4].try_into().unwrap());
                    let c = w * h + (y >> s) * cw + (x >> s);
                    let want = (at(y * w + x), at(c), at(c + cw * ch), 3);
                    assert_eq!((word & 0x3ff, word >> 10 & 0x3ff, word >> 20 & 0x3ff, word >> 30), want);
                }
            }
        }
        assert!(pack_yuv10(&[0; 3], 2, 2, false).is_none());
    }

    /// `cargo test --release conversion_speed -- --ignored --nocapture`
    #[test]
    #[ignore = "timing only"]
    fn conversion_speed() {
        for (w, h) in [(1920, 1080), (3840, 2160)] {
            let src = frame(w, h, 502, 512);
            let ms = |f: &dyn Fn()| {
                let start = std::time::Instant::now();
                (0..10).for_each(|_| f());
                start.elapsed().as_secs_f64() * 100.0
            };
            let pack = ms(&|| drop(pack_yuv10(&src, w, h, false).unwrap()));
            let tone = ms(&|| drop(tone_map(&src, w, h, false, 1000.0).unwrap()));
            eprintln!("{w}x{h}: pack {pack:.1} ms, tone map {tone:.1} ms");
        }
    }

    #[test]
    fn pq_reference_points() {
        assert!(pq_to_nits(0.0) < 1e-3);
        assert!((pq_to_nits(1.0) - 10000.0).abs() < 1.0);
        // 10-bit code 513 (~203 nit reference white is about 0.58 PQ).
        assert!((pq_to_nits(0.5807) - 203.0).abs() < 5.0);
    }

    #[test]
    fn tone_map_rejects_wrong_length_and_maps_black_white_neutral() {
        assert!(tone_map(&[0; 10], 4, 4, false, 1000.0).is_none());
        let black = tone_map(&frame(4, 4, 64, 512), 4, 4, false, 1000.0).unwrap();
        assert_eq!(&black[..4], &[0, 0, 0, 255]);
        let white = tone_map(&frame(4, 4, 940, 512), 4, 4, false, 1000.0).unwrap();
        assert!(white[0] > 200 && white[0] == white[1] && white[1] == white[2]);
        let ref_white = tone_map(&frame(4, 4, 502, 512), 4, 4, false, 1000.0).unwrap();
        assert!(ref_white[0] > 150 && ref_white[0] < white[0]);
        let full = frame_bytes(4, 4, true);
        assert_eq!(
            tone_map(&vec![0; full], 4, 4, true, 1000.0).unwrap().len(),
            64
        );
    }
}
