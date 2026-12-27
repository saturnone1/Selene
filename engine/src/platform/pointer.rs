// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Relative pointer capture outside Windows. Same contract as `qt_mouse.rs`.
use moonlight_workspace::playback::Surface;
use std::sync::Arc;

pub struct Capture;
impl Capture {
    pub fn start(_window: usize, _surface: &Arc<Surface>) -> Result<Self, String> {
        Err("Relative mouse is not available on this system".into())
    }
    pub fn valid(&self) -> bool {
        false
    }
    pub fn count(&self) -> u64 {
        0
    }
}
