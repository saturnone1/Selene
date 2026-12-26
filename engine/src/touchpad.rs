// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Per-pane relative touch gestures. Coordinates in the input protocol are normalized to 1280x720.
use crate::input::Input;
use std::collections::BTreeMap;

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
}
