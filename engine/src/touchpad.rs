// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Native multi-touch packets (`SS_TOUCH_PACKET`) and fallback per-pane relative touch gestures.
//! Relative mouse coordinates in the input protocol are normalized to 1280x720.
use crate::input::Input;
use std::collections::BTreeMap;

/// `x-ss-general.featureFlags` bit advertising native pen and touch support (`LI_FF_PEN_TOUCH_EVENTS`).
pub const HOST_PEN_TOUCH: u32 = 0x01;
pub const TOUCH_MAGIC: u32 = 0x55000002;
pub const CTRL_CHANNEL_TOUCH: u8 = 5;
pub const TOUCH_EVENT_HOVER: u8 = 0x00;
pub const TOUCH_EVENT_DOWN: u8 = 0x01;
pub const TOUCH_EVENT_UP: u8 = 0x02;
pub const TOUCH_EVENT_MOVE: u8 = 0x03;
pub const TOUCH_EVENT_CANCEL: u8 = 0x04;
pub const TOUCH_EVENT_CANCEL_ALL: u8 = 0x07;
pub const TOUCH_ROT_UNKNOWN: u16 = 0xffff;

/// One native multi-touch contact event for Sunshine's `SS_TOUCH_PACKET`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchPoint {
    pub event: u8,
    pub pointer_id: u32,
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
    pub major: f32,
    pub minor: f32,
    pub rotation: u16,
}
impl TouchPoint {
    pub fn cancel_all() -> Self {
        Self {
            event: TOUCH_EVENT_CANCEL_ALL,
            pointer_id: 0,
            x: 0.0,
            y: 0.0,
            pressure: 0.0,
            major: 0.0,
            minor: 0.0,
            rotation: TOUCH_ROT_UNKNOWN,
        }
    }
    /// Message magic, ENet channel, 28-byte payload, and whether the packet must be sent reliably.
    pub fn wire(self) -> (u32, u8, Vec<u8>, bool) {
        let mut body = Vec::with_capacity(28);
        body.push(self.event);
        body.push(0);
        body.extend(self.rotation.to_le_bytes());
        body.extend(self.pointer_id.to_le_bytes());
        let clamp01 = |v: f32| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
        for v in [
            clamp01(self.x),
            clamp01(self.y),
            clamp01(self.pressure),
            clamp01(self.major),
            clamp01(self.minor),
        ] {
            body.extend(v.to_le_bytes());
        }
        let reliable = !matches!(self.event, TOUCH_EVENT_HOVER | TOUCH_EVENT_MOVE);
        (TOUCH_MAGIC, CTRL_CHANNEL_TOUCH, body, reliable)
    }
}

/// Convert item-local contact coordinates and ellipse diameters inside the video image into
/// normalized `[0.0, 1.0]` values for `SS_TOUCH_PACKET`.
pub fn normalize_contact(
    x: f32,
    y: f32,
    ellipse_w: f32,
    ellipse_h: f32,
    video_w: f32,
    video_h: f32,
) -> (f32, f32, f32, f32) {
    let w = video_w.max(1.0);
    let h = video_h.max(1.0);
    let span = w.max(h);
    let nx = if x.is_finite() { (x / w).clamp(0.0, 1.0) } else { 0.0 };
    let ny = if y.is_finite() { (y / h).clamp(0.0, 1.0) } else { 0.0 };
    let ew = if ellipse_w.is_finite() && ellipse_w > 0.0 { ellipse_w } else { 0.0 };
    let eh = if ellipse_h.is_finite() && ellipse_h > 0.0 { ellipse_h } else { 0.0 };
    let major = (ew.max(eh) / span).clamp(0.0, 1.0);
    let minor = (ew.min(eh) / span).clamp(0.0, 1.0);
    (nx, ny, major, minor)
}

pub struct Pad {
    contacts: BTreeMap<u32, (i32, i32)>,
    pos: (i32, i32),
    traveled: u32,
    secondary: bool,
    scroll: i32,
}
impl Default for Pad {
    fn default() -> Self {
        Self {
            contacts: BTreeMap::new(),
            pos: (640, 360),
            traveled: 0,
            secondary: false,
            scroll: 0,
        }
    }
}
impl Pad {
    pub fn begin(&mut self, id: u32, point: (i32, i32)) {
        if self.contacts.is_empty() {
            self.traveled = 0;
            self.secondary = false;
            self.scroll = 0;
        }
        self.contacts.insert(id, point);
        self.secondary |= self.contacts.len() > 1;
    }
    pub fn motion(&mut self, id: u32, point: (i32, i32), size: (i32, i32)) -> Option<Input> {
        let count = self.contacts.len();
        let old = self.contacts.get_mut(&id)?;
        let (dx, dy) = (point.0 - old.0, point.1 - old.1);
        *old = point;
        self.traveled = self
            .traveled
            .saturating_add(dx.unsigned_abs())
            .saturating_add(dy.unsigned_abs());
        if count > 1 {
            self.scroll += dy;
            let ticks = self.scroll / 32;
            self.scroll %= 32;
            return (ticks != 0)
                .then(|| Input::Wheel((ticks * 120).clamp(-32767, 32767) as i16, false));
        }
        if self.secondary || (dx == 0 && dy == 0) {
            return None;
        }
        self.pos.0 = (self.pos.0 + dx * 1280 / size.0.max(1)).clamp(0, 1279);
        self.pos.1 = (self.pos.1 + dy * 720 / size.1.max(1)).clamp(0, 719);
        Some(Input::Position(self.pos.0 as i16, self.pos.1 as i16))
    }
    pub fn end(&mut self, id: u32) -> Option<u8> {
        self.contacts.remove(&id)?;
        (self.contacts.is_empty() && self.traveled <= 6).then_some(if self.secondary {
            3
        } else {
            1
        })
    }
    pub fn cancel(&mut self, id: u32) {
        self.contacts.remove(&id);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relative_motion_tap_and_two_finger_scroll_are_distinct() {
        let mut p = Pad::default();
        p.begin(1, (0, 0));
        assert!(matches!(
            p.motion(1, (10, 0), (640, 360)),
            Some(Input::Position(660, 360))
        ));
        assert_eq!(p.end(1), None);
        p.begin(2, (10, 10));
        assert_eq!(p.end(2), Some(1));
        p.begin(1, (0, 0));
        p.begin(2, (20, 20));
        assert_eq!(p.end(2), None);
        assert_eq!(p.end(1), Some(3));
        p.begin(1, (0, 0));
        p.begin(2, (20, 20));
        assert!(matches!(
            p.motion(2, (20, 52), (640, 360)),
            Some(Input::Wheel(120, false))
        ));
        assert_eq!(p.end(2), None);
        assert_eq!(p.end(1), None);
    }

    #[test]
    fn native_touch_wire_format_and_normalization_match_protocol() {
        let pt = TouchPoint {
            event: TOUCH_EVENT_DOWN,
            pointer_id: 7,
            x: 0.25,
            y: 0.75,
            pressure: 0.6,
            major: 0.04,
            minor: 0.02,
            rotation: 45,
        };
        let (magic, chan, body, reliable) = pt.wire();
        assert_eq!((magic, chan, reliable), (TOUCH_MAGIC, CTRL_CHANNEL_TOUCH, true));
        assert_eq!(body.len(), 28);
        assert_eq!(body[0], TOUCH_EVENT_DOWN);
        assert_eq!(body[1], 0);
        assert_eq!(u16::from_le_bytes([body[2], body[3]]), 45);
        assert_eq!(u32::from_le_bytes(body[4..8].try_into().unwrap()), 7);
        assert_eq!(f32::from_le_bytes(body[8..12].try_into().unwrap()), 0.25);
        assert_eq!(f32::from_le_bytes(body[12..16].try_into().unwrap()), 0.75);
        assert_eq!(f32::from_le_bytes(body[16..20].try_into().unwrap()), 0.6);
        assert_eq!(f32::from_le_bytes(body[20..24].try_into().unwrap()), 0.04);
        assert_eq!(f32::from_le_bytes(body[24..28].try_into().unwrap()), 0.02);

        let (_, _, _, move_reliable) = TouchPoint { event: TOUCH_EVENT_MOVE, ..pt }.wire();
        assert!(!move_reliable);

        let (_, _, cancel_body, cancel_reliable) = TouchPoint::cancel_all().wire();
        assert!(cancel_reliable);
        assert_eq!(cancel_body[0], TOUCH_EVENT_CANCEL_ALL);
        assert_eq!(u16::from_le_bytes([cancel_body[2], cancel_body[3]]), TOUCH_ROT_UNKNOWN);

        // Scaled / letterboxed video area normalization and clamping
        let (nx, ny, major, minor) = normalize_contact(400.0, 225.0, 24.0, 16.0, 800.0, 450.0);
        assert_eq!((nx, ny), (0.5, 0.5));
        assert!((major - 0.03).abs() < 1e-6);
        assert!((minor - 0.02).abs() < 1e-6);

        let (cx, cy, _, _) = normalize_contact(-10.0, 999.0, f32::NAN, -5.0, 800.0, 450.0);
        assert_eq!((cx, cy), (0.0, 1.0));
    }
}
