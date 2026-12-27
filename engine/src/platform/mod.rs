// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Everything the engine needs from the operating system. The rest of the
//! engine calls these items only; each target supplies the same set.
//!
//! - `quiet`: start a child process without a console window
//! - `FFMPEG`, `HARDWARE`: decoder executable and hardware decoders in order of preference
//! - `protect`, `IDENTITY_FILE`: client key at rest
//! - `read_gamepad`: controller state in XInput layout
//! - `KeepAwake`, `flush_compositor`, `notify_window`, `animations_enabled`: display services
//! - `display_hdr`: HDR mode, SDR white and peak of the monitor that shows a window
//! - `files`: no-clobber publication and guarded sources for transfers
//! - `discord`: the local Discord IPC endpoint
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(unix)]
mod unix;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(all(unix, not(any(target_os = "linux", target_os = "macos"))))]
pub use unix::*;

/// The monitor that shows a window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Display {
    /// The desktop is composited in HDR10 on it now.
    pub hdr: bool,
    /// Luminance the system gives to SDR white, in nits.
    pub white: f32,
    /// Peak luminance the monitor reports, in nits; zero when unknown.
    pub peak: f32,
}

/// One FFmpeg hardware decoder. Frames stay on the GPU until `hwdownload`.
pub struct Hardware {
    pub name: &'static str,
    pub args: &'static [&'static str],
}
