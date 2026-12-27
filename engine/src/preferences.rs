// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
pub const OPTIONS: &[(&str, &str, &[&str])] = &[
    (
        "resolution",
        "Resolution",
        &["1280x720", "1920x1080", "2560x1440", "3840x2160"],
    ),
    (
        "video-codec",
        "Video codec",
        &["auto", "H.264", "HEVC", "AV1"],
    ),
    ("hdr", "HDR output (SDR renderer)", &["false"]),
    (
        "yuv444",
        "Full chroma resolution (4:4:4)",
        &["true", "false"],
    ),
    ("fps", "Frame rate", &["24", "30", "60", "90", "120", "144"]),
    (
        "bitrate",
        "Video bitrate (kbps)",
        &["8000", "15000", "20000", "30000", "50000", "100000"],
    ),
    (
        "packet-size",
        "Packet size (bytes)",
        &["1024", "1200", "1392"],
    ),
    (
        "video-decoder",
        "Video decoder",
        &["auto", "hardware", "software"],
    ),
    (
        "host-display-changes",
        "Allow host display changes",
        &["true", "false"],
    ),
    (
        "keep-awake",
        "Keep display awake during streaming",
        &["true", "false"],
    ),
    (
        "vsync",
        "Synchronize workspace paints with the desktop compositor",
        &["true", "false"],
    ),
    (
        "frame-pacing",
        "Pace decoded frames at the requested rate",
        &["true", "false"],
    ),
    (
        "audio-config",
        "Speaker configuration",
        &["stereo", "5.1", "7.1"],
    ),
    ("audio-on-host", "Play audio on host", &["true", "false"]),
    (
        "performance-overlay",
        "Stream statistics",
        &["true", "false"],
    ),
    (
        "mouse-buttons-swap",
        "Swap left and right mouse buttons",
        &["true", "false"],
    ),
    (
        "reverse-scroll-direction",
        "Reverse scroll direction",
        &["true", "false"],
    ),
    ("video-fit", "Video fit", &["auto", "contain", "cover", "stretch"]),
];
pub const BEHAVIOR: &[&str] = &[
    "Audio policy",
    "Connect on open",
    "Reconnect after a dropped stream",
    "Reconnect delay",
    "Keep hidden streams connected",
    "Fullscreen focus follows mouse",
    "Discover LAN hosts automatically",
    "Discovery interval (seconds)",
    "Stream inactivity timeout (seconds)",
    "Mute when workspace is in background",
    "Workspace launch window",
    "Management host key",
    "Keep input on the same pane while keys are held",
    "Quit the selected host app on explicit disconnect",
    "Show connection quality warnings",
    "Show configuration warnings on startup",
    "Check the host control port after connection failures",
    "Workspace language (next launch)",
    "Use touch as a trackpad on the captured pane",
    "Enable XInput controllers for the selected pane",
    "Keep controller 1 connected",
    "Swap A/B and X/Y controller buttons",
    "Hold Start to toggle controller mouse mode",
    "Send gamepad input while workspace is in background",
    "Windows key and Alt+Tab routing",
    "Show selected streaming app in Discord Rich Presence",
    "Unlock bitrate limit (Experimental)",
    "Use absolute mouse coordinates (desktop mode)",
    "Address resolution timeout (ms)",
    "Additional address resolution attempts",
    "Host ready retry delay (ms)",
    "Stream process shutdown grace (ms)",
];
pub fn behavior_choice(selection: usize) -> (&'static str, &'static [&'static str]) {
    match selection {
        1 => ("audioPolicy", &["selected", "all", "muted"]),
        2 => ("connectOnOpen", &["true", "false"]),
        3 => ("autoReconnect", &["true", "false"]),
        4 => ("reconnectDelaySeconds", &["1", "2", "5", "10", "30", "60"]),
        5 => ("presetKeepConnections", &["true", "false"]),
        6 => ("focusFollowsMouse", &["true", "false"]),
        7 => ("discoverOnLan", &["true", "false"]),
        8 => (
            "discoveryIntervalSeconds",
            &["15", "30", "60", "120", "300"],
        ),
        9 => (
            "connectionTimeoutSeconds",
            &["1", "3", "5", "8", "15", "30", "60"],
        ),
        10 => ("muteInBackground", &["true", "false"]),
        11 => (
            "launchWindow",
            &["windowed", "borderless", "maximized", "fullscreen"],
        ),
        28 => ("absoluteMouseMode", &["true", "false"]),
        27 => ("unlockBitrate", &["true", "false"]),
        26 => ("richPresence", &["true", "false"]),
        25 => ("systemKeys", &["remote", "fullscreen", "local"]),
        20 => ("controllerInput", &["true", "false"]),
        21 => ("forceGamepad", &["true", "false"]),
        22 => ("swapGamepadButtons", &["true", "false"]),
        23 => ("gamepadMouse", &["true", "false"]),
        24 => ("backgroundGamepad", &["true", "false"]),
        19 => ("touchTrackpad", &["true", "false"]),
        18 => ("language", crate::languages::NAMES),
        15 => ("connectionWarnings", &["true", "false"]),
        16 => ("configurationWarnings", &["true", "false"]),
        17 => ("detectBlockedConnections", &["true", "false"]),
        13 => ("holdTargetWhileKeysDown", &["true", "false"]),
        14 => ("quitAppAfter", &["true", "false"]),
        _ => (
            "hostKey",
            &[
                "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "F13",
                "F14", "F15", "F16", "F17", "F18", "F19", "F20", "F21", "F22", "F23", "F24",
            ],
        ),
    }
}

/// Workspace chrome is local to the profile, separate from the shared layout.
pub fn read_panels(path: &std::path::Path) -> [bool; 2] {
    std::fs::read(path.with_added_extension("panels.json")).ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
}
pub fn save_panels(path: &std::path::Path, panels: [bool; 2]) -> Result<(),String> {
    std::fs::write(path.with_added_extension("panels.json"),serde_json::to_vec(&panels).unwrap())
        .map_err(|e| e.to_string())
}
