// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct StreamSettings {
    pub shutdown_grace_ms: u32,
    pub width: i32,
    pub height: i32,
    pub fps: u32,
    pub bitrate: u32,
    pub packet: u32,
    pub host_audio: bool,
    pub fit: String,
    pub decoder: String,
    pub swap_buttons: bool,
    pub reverse_scroll: bool,
    pub overlay: bool,
    pub keep_awake: bool,
    pub host_display: bool,
    pub controller: bool,
    pub force_gamepad: bool,
    pub channels: u8,
    pub codec: String,
    pub yuv444: bool,
    pub hdr: bool,
    pub vsync: bool,
    pub frame_pacing: bool,
}

impl Default for StreamSettings {
    fn default() -> Self {
        Self {
            shutdown_grace_ms: 5000,
            width: 1920,
            height: 1080,
            fps: 60,
            bitrate: 20000,
            packet: 1024,
            host_audio: false,
            fit: "auto".into(),
            decoder: "auto".into(),
            swap_buttons: false,
            reverse_scroll: false,
            overlay: false,
            keep_awake: false,
            host_display: false,
            controller: false,
            force_gamepad: false,
            channels: 2,
            codec: "auto".into(),
            yuv444: false,
            hdr: false,
            vsync: false,
            frame_pacing: false,
        }
    }
}
impl StreamSettings {
    pub fn from_options(opts: &Value) -> Self {
        let mut s = Self::default();
        let number = |key: &str| {
            opts[key]
                .as_u64()
                .or_else(|| opts[key].as_str()?.parse().ok())
                .and_then(|n| u32::try_from(n).ok())
        };
        s.shutdown_grace_ms = number("processStopTimeoutMs")
            .unwrap_or(5000)
            .clamp(100, 60000);
        let flag = |key: &str| opts[key] == true || opts[key] == "true";
        if let Some((w, h)) = opts["resolution"]
            .as_str()
            .and_then(|v| v.split_once('x'))
            .and_then(|(w, h)| Some((w.parse::<i32>().ok()?, h.parse::<i32>().ok()?)))
            && (320..=4096).contains(&w)
            && (180..=2160).contains(&h)
        {
            s.width = w;
            s.height = h;
        }
        s.fps = number("fps")
            .filter(|v| (1..=240).contains(v))
            .unwrap_or(s.fps);
        // Without an explicit bitrate, scale with pixel rate (1080p60 = 20 Mbps).
        let scaled = (i64::from(s.width) * i64::from(s.height) * i64::from(s.fps) * 20_000
            / (1920 * 1080 * 60)) as u32;
        s.bitrate = number("bitrate")
            .filter(|v| (100..=500_000).contains(v))
            .unwrap_or(scaled.clamp(1000, 150_000));
        s.packet = number("packet-size")
            .filter(|v| (512..=1392).contains(v))
            .unwrap_or(s.packet);
        s.fit = match opts["video-fit"].as_str() {
            Some(f @ ("contain" | "stretch" | "cover")) => f.into(),
            _ => "auto".into(),
        };
        s.decoder = opts["video-decoder"].as_str().unwrap_or("auto").into();
        s.host_audio = flag("audio-on-host");
        s.swap_buttons = flag("mouse-buttons-swap");
        s.reverse_scroll = flag("reverse-scroll-direction");
        s.overlay = flag("performance-overlay");
        s.keep_awake = flag("keep-awake");
        s.host_display = flag("host-display-changes");
        s.codec = opts["video-codec"]
            .as_str()
            .unwrap_or("auto")
            .to_ascii_lowercase();
        s.yuv444 = flag("yuv444");
        s.hdr = flag("hdr");
        s.force_gamepad = flag("force-gamepad");
        s.controller = s.force_gamepad || flag("controller-input");
        s.channels = match opts["audio-config"].as_str() {
            Some("5.1") => 6,
            Some("7.1") => 8,
            _ => 2,
        };
        s.vsync = flag("vsync");
        s.frame_pacing = flag("frame-pacing");
        s
    }

    pub fn speaker_mask(&self) -> u32 {
        match self.channels {
            6 => 0x3f,
            8 => 0x63f,
            _ => 3,
        }
    }
    pub fn select_codec(&self, capabilities: u32) -> Result<u8, String> {
        // Index: H.264, HEVC, AV1. HDR needs the 10-bit profile of each codec; H.264 has none.
        let masks = match (self.yuv444, self.hdr) {
            (false, false) => [1, 0x100, 0x10000],
            (false, true) => [0, 0x200, 0x20000],
            (true, false) => [0x40000, 0x80000, 0x200000],
            (true, true) => [0, 0x100000, 0x400000],
        };
        let formats: &[u8] = match self.codec.as_str() {
            "auto" => &[0, 1, 2],
            "h264" | "h.264" => &[0],
            "hevc" | "h265" | "h.265" => &[1],
            "av1" => &[2],
            _ => return Err("Unknown requested video codec".into()),
        };
        formats
            .iter()
            .copied()
            .find(|id| capabilities & masks[*id as usize] != 0)
            .ok_or_else(|| {
                format!(
                    "Host does not advertise {} with {} chroma{}",
                    self.codec,
                    if self.yuv444 { "4:4:4" } else { "4:2:0" },
                    if self.hdr { " in 10-bit HDR" } else { "" }
                )
            })
    }
    pub fn announce(&self) -> String {
        self.announce_for(0)
    }
    pub fn announce_for(&self, codec: u8) -> String {
        let mut sdp: String = include_str!("stereo-h264.sdp")
            .lines()
            .map(|line| {
                let replacement = match line.split_once(':').map(|(key, _)| key) {
                    Some("a=x-nv-audio.surround.numChannels") => Some(self.channels.into()),
                    Some("a=x-nv-audio.surround.channelMask") => Some(self.speaker_mask()),
                    Some("a=x-nv-video[0].clientViewportHt") => Some(self.height as u32),
                    Some("a=x-nv-video[0].clientViewportWd") => Some(self.width as u32),
                    Some("a=x-nv-video[0].maxFPS") => Some(self.fps),
                    Some(
                        "a=x-nv-vqos[0].bw.maximumBitrateKbps"
                        | "a=x-ml-video.configuredBitrateKbps",
                    ) => Some(self.bitrate),
                    Some("a=x-nv-video[0].packetSize") => Some(self.packet),
                    _ => None,
                };
                match replacement {
                    Some(v) => format!("{}:{v}\r\n", line.split_once(':').unwrap().0),
                    None => format!("{line}\r\n"),
                }
            })
            .collect();
        sdp.push_str(&format!(
            "a=x-nv-vqos[0].bitStreamFormat:{codec}\r\na=x-ss-video[0].chromaSamplingType:{}\r\n",
            u8::from(self.yuv444)
        ));
        if codec == 1 {
            sdp.push_str("a=x-nv-clientSupportHevc:1\r\n");
        }
        sdp.push_str(&format!(
            "a=x-nv-video[0].dynamicRangeMode:{}\r\n",
            u8::from(self.hdr)
        ));
        sdp
    }
}

#[cfg(test)]
mod hdr_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn hdr_selects_only_ten_bit_profiles() {
        let mut s = StreamSettings::from_options(&json!({"hdr": "true"}));
        assert!(s.hdr);
        assert!(s.select_codec(1 | 0x100 | 0x10000).is_err(), "8-bit only host");
        assert_eq!(s.select_codec(1 | 0x200).unwrap(), 1);
        assert_eq!(s.select_codec(0x200 | 0x20000).unwrap(), 1);
        assert_eq!(s.select_codec(0x20000).unwrap(), 2);
        s.codec = "h264".into();
        assert!(s.select_codec(0xffff_ffff).is_err(), "H.264 has no HDR profile");
        s.codec = "auto".into();
        s.yuv444 = true;
        assert!(s.select_codec(0x200 | 0x20000).is_err());
        assert_eq!(s.select_codec(0x100000).unwrap(), 1);
        assert_eq!(s.select_codec(0x400000).unwrap(), 2);
    }

    #[test]
    fn sdr_selection_and_sdp_are_unchanged_except_dynamic_range() {
        let s = StreamSettings::from_options(&json!({}));
        assert!(!s.hdr);
        assert_eq!(s.select_codec(1 | 0x200).unwrap(), 0);
        assert!(s.announce_for(0).contains("dynamicRangeMode:0\r\n"));
        let h = StreamSettings::from_options(&json!({"hdr": true}));
        let sdp = h.announce_for(1);
        assert!(sdp.contains("dynamicRangeMode:1\r\n") && sdp.contains("bitStreamFormat:1"));
        assert!(sdp.contains("clientSupportHevc:1"));
    }
}
