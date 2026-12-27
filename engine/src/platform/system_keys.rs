// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! System shortcut capture outside Windows. Same contract as `qt_system_keys.rs`.
use moonlight_workspace::playback::Surface;
use std::sync::Arc;

pub struct Capture;
impl Capture {
    pub fn start(
        _window: usize,
        _policy: &str,
        _fullscreen: bool,
        _surface: &Arc<Surface>,
    ) -> Result<Option<Self>, String> {
        Ok(None)
    }
}
