// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! macOS platform services: VideoToolbox hardware decoding and caffeinate idle inhibition.
use super::Hardware;
pub use super::unix::{
    AUDIO_REQUIRED, FFMPEG, IDENTITY_FILE, animations_enabled, discord, display_hdr, files,
    flush_compositor, notify_window, protect, pump_pad_messages, quiet, read_gamepad,
    rumble_gamepad,
};
use std::process::{Child, Command, Stdio};

/// VideoToolbox hardware decoder; sessions fall back to software decoding if unavailable.
pub const HARDWARE: &[Hardware] = &[Hardware {
    name: "videotoolbox",
    args: &[
        "-hwaccel",
        "videotoolbox",
        "-hwaccel_output_format",
        "videotoolbox_vld",
    ],
}];

/// Prevent display and idle sleep during active sessions using built-in caffeinate.
#[derive(Default)]
pub struct KeepAwake(Option<Child>);
impl KeepAwake {
    pub fn set(&mut self, awake: bool) {
        if awake == self.0.is_some() {
            return;
        }
        if awake {
            self.0 = Command::new("caffeinate")
                .args(["-di"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok();
        } else {
            self.stop();
        }
    }
    fn stop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
impl Drop for KeepAwake {
    fn drop(&mut self) {
        self.stop();
    }
}
