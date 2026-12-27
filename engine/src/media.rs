// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use openssl::symm::{Cipher, decrypt, decrypt_aead};
use std::{
    error::Error,
    ffi::c_void,
    fs::{File, create_dir},
    io::{ErrorKind, Write},
    net::UdpSocket,
    path::Path,
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Stream = (UdpSocket, [u8; 16]);
#[cfg_attr(windows, link(name = "libopus-0", kind = "raw-dylib"))]
#[cfg_attr(unix, link(name = "opus", kind = "static"))]
unsafe extern "C" {
    fn opus_multistream_decoder_create(
        rate: i32,
        channels: i32,
        streams: i32,
        coupled: i32,
        mapping: *const u8,
        error: *mut i32,
    ) -> *mut c_void;
    fn opus_multistream_decode(
        decoder: *mut c_void,
        data: *const u8,
        length: i32,
        pcm: *mut i16,
        samples: i32,
        fec: i32,
    ) -> i32;
    fn opus_multistream_decoder_destroy(decoder: *mut c_void);
}
pub struct Speakers {
    channels: u8,
    streams: u8,
    coupled: u8,
    mapping: Vec<u8>,
}
impl Speakers {
    pub fn from_sdp(channels: u8, sdp: &str) -> Result<Self> {
        if channels == 2 {
            return Ok(Self {
                channels,
                streams: 1,
                coupled: 1,
                mapping: vec![0, 1],
            });
        }
        if !matches!(channels, 6 | 8) {
            return Err("Unsupported speaker configuration".into());
        }
        let prefix = format!("a=fmtp:97 surround-params={channels}");
        let value = sdp
            .lines()
            .find_map(|line| line.trim().strip_prefix(&prefix))
            .ok_or("Host does not advertise the requested surround configuration")?;
        let bytes = value.as_bytes();
        if bytes.len() != usize::from(channels) + 2 || !bytes.iter().all(u8::is_ascii_digit) {
            return Err("Invalid host surround parameters".into());
        }
        let streams = bytes[0] - b'0';
        let coupled = bytes[1] - b'0';
        let mut mapping: Vec<_> = bytes[2..].iter().map(|v| v - b'0').collect();
        if streams == 0
            || coupled > streams
            || streams + coupled != channels
            || mapping.iter().any(|c| *c >= channels)
        {
            return Err("Invalid host surround channel mapping".into());
        }
        mapping[3..].rotate_right(1);
        Ok(Self {
            channels,
            streams,
            coupled,
            mapping,
        })
    }
}
struct Decoder(*mut c_void);
impl Drop for Decoder {
    fn drop(&mut self) {
        unsafe { opus_multistream_decoder_destroy(self.0) }
    }
}
#[derive(Default)]
struct Frame {
    id: u32,
    lost: bool,
    tail: usize,
    next: u32,
    data: Vec<u8>,
}
impl Frame {
    fn feed(&mut self, packet: &[u8], file: &mut dyn Write) -> Result<bool> {
        let offset = if packet.first().is_some_and(|h| h & 16 != 0) {
            16
        } else {
            12
        };
        let Some(nv) = packet.get(offset..).filter(|n| n.len() >= 16) else {
            return Ok(false);
        };
        let fec = u32::from_le_bytes(nv[12..16].try_into()?);
        if ((fec >> 12) & 1023) >= (fec >> 22) {
            return Ok(false);
        }
        let id = u32::from_le_bytes(nv[4..8].try_into()?);
        let index = u32::from_le_bytes(nv[..4].try_into()?) >> 8;
        let block = (nv[11] >> 4) & 3;
        let lastblock = nv[11] >> 6;
        let start = nv[8] & 4 != 0 && block == 0;
        let end = nv[8] & 2 != 0 && block == lastblock;
        let mut payload = &nv[16..];
        if start {
            self.lost |= !self.data.is_empty();
            self.data.clear();
            self.id = id;
            self.next = index;
            if payload.len() < 8 || payload[0] != 1 {
                return Ok(false);
            }
            self.tail = u16::from_le_bytes(payload[4..6].try_into()?) as usize;
        } else if self.data.is_empty() {
            return Ok(false);
        }
        if self.id != id || self.next != index || self.data.len() > 8 * 1024 * 1024 {
            self.lost = true;
            self.data.clear();
            return Ok(false);
        }
        if end {
            let Some(last) = payload.get(..self.tail) else {
                self.data.clear();
                return Ok(false);
            };
            payload = last;
        }
        if start {
            let Some(first) = payload.get(8..) else {
                return Ok(false);
            };
            payload = first;
        }
        self.next = (index + 1) & 0xffffff;
        self.data.extend_from_slice(payload);
        if end {
            file.write_all(&self.data)?;
            self.data.clear();
        }
        Ok(end)
    }
}
pub enum Sink<'a> {
    Files(&'a Path),
    Live(&'a std::sync::Arc<crate::playback::Surface>),
}
pub fn capture(
    sink: Sink<'_>,
    key: &[u8; 16],
    key_id: u32,
    audio: Stream,
    video: Stream,
    mut control: crate::input::Control,
    speakers: Speakers,
) -> Result<()> {
    let mut files = None;
    let mut live = None;
    match sink {
        Sink::Files(dir) => {
            create_dir(dir)?;
            files = Some((
                File::create_new(dir.join("video.h264"))?,
                File::create_new(dir.join("audio.s16le"))?,
            ));
        }
        Sink::Live(state) => {
            live = Some(crate::playback::Output::open(state)?);
        }
    }
    let mut error = 0;
    let raw = unsafe {
        opus_multistream_decoder_create(
            48000,
            speakers.channels.into(),
            speakers.streams.into(),
            speakers.coupled.into(),
            speakers.mapping.as_ptr(),
            &mut error,
        )
    };
    if raw.is_null() {
        return Err("Opus initialization failed".into());
    }
    let decoder = Decoder(raw);
    let mut samples = vec![0i16; 5760 * usize::from(speakers.channels)];
    let mut packet = [0; 8192];
    let mut frame = Frame::default();
    let mut frames = 0;
    let mut count = 0;
    for (s, _) in [&audio, &video] {
        s.set_nonblocking(true)?;
    }
    let start = Instant::now();
    let mut ping = 0;
    let mut next = start;
    let mut last_media = start;
    let timeout = Duration::from_secs(match sink {
        Sink::Live(s) => s.timeout_seconds.clamp(1, 60),
        _ => 8,
    });
    let mut last_idr = start;
    if let Sink::Live(state) = sink {
        state
            .input_ready
            .store(true, std::sync::atomic::Ordering::Release);
    }
    while match sink {
        Sink::Files(_) => start.elapsed() < Duration::from_secs(5),
        Sink::Live(s) => !s.stop.load(std::sync::atomic::Ordering::Acquire),
    } {
        control.tick()?;
        if let (Some(mode), Sink::Live(state)) = (control.take_hdr(), &sink) {
            use std::sync::atomic::Ordering::Release;
            state.hdr_host_off.store(!mode.enabled, Release);
            if let Some(md) = mode.metadata {
                state.hdr_peak_nits.store(md.peak_nits() as u32, Release);
            }
        }
        let feedback = control.take_feedback();
        if let (false, Sink::Live(state)) = (feedback.is_empty(), &sink) {
            let mut queue = state.feedback.lock().unwrap();
            for (slot, request) in feedback {
                crate::gamepad::store(&mut queue, slot, request);
            }
        }
        if (frame.lost || live.as_ref().is_some_and(|out| out.needs_idr))
            && last_idr.elapsed() > Duration::from_millis(500)
        {
            control.request_idr()?;
            if let Sink::Live(state) = sink {
                *state.last_recovery.lock().unwrap() = Some(Instant::now());
                state
                    .recovery_requests
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            frame.lost = false;
            if let Some(out) = &mut live {
                out.needs_idr = false;
            }
            last_idr = Instant::now();
        }
        if let Sink::Live(state) = sink {
            // Focus release clears the queue while holding the same lock. Never retain
            // a detached batch that can still dispatch after release has completed.
            loop {
                let mut queue = state.input.lock().unwrap();
                let Some(event) = queue.pop_front() else {
                    break;
                };
                control.event(event)?;
                if matches!(event, crate::input::Input::Release) {
                    state.releases.fetch_add(1, std::sync::atomic::Ordering::Release);
                }
                if let Some(trace) = &state.pointer_trace
                    && let crate::input::Input::Position(x, y) = event
                {
                    let mut rows = trace.lock().unwrap();
                    if rows.len() < 8192 {
                        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
                        rows.push((now.as_micros() as u64, x, y));
                    }
                }
            }
        }
        // Audio can start while the host is still warming up its first keyframe.
        // Keep the deadline anchored at session start even if audio never stops.
        let deadline = if frames == 0 && count > 0
            && matches!(&sink, Sink::Live(s) if s.default_timeout)
        {
            Duration::from_secs(5)
        } else {
            timeout
        };
        if last_media.elapsed() > deadline {
            return Err("media stalled".into());
        }
        if Instant::now() >= next {
            ping += 1u32;
            for (s, token) in [&audio, &video] {
                s.send(&[token.as_slice(), &ping.to_be_bytes()].concat())?;
            }
            next = Instant::now() + Duration::from_millis(400);
        }
        let mut idle = true;
        for (kind, (sock, _)) in [&audio, &video].into_iter().enumerate() {
            let n = match sock.recv(&mut packet) {
                Ok(n) => n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => continue,
                Err(e) => return Err(e.into()),
            };
            idle = false;
            let bytes = &packet[..n];
            if kind == 1 && n > 32 {
                let data = decrypt_aead(
                    Cipher::aes_128_gcm(),
                    key,
                    Some(&bytes[..12]),
                    b"",
                    &bytes[32..],
                    &bytes[16..32],
                )?;
                let writer: &mut dyn Write = if let Some((h264, _)) = &mut files {
                    h264
                } else {
                    live.as_mut().ok_or("missing decoder")?
                };
                if frame.feed(&data, writer)? {
                    frames += 1;
                    last_media = Instant::now();
                }
            } else if kind == 0 && n > 12 && bytes[1] & 127 == 97 {
                let seq = u16::from_be_bytes(bytes[2..4].try_into()?);
                let mut iv = [0; 16];
                iv[..4].copy_from_slice(&key_id.wrapping_add(seq as u32).to_be_bytes());
                let data = decrypt(Cipher::aes_128_cbc(), key, Some(&iv), &bytes[12..])?;
                let decoded = unsafe {
                    opus_multistream_decode(
                        decoder.0,
                        data.as_ptr(),
                        data.len().try_into()?,
                        samples.as_mut_ptr(),
                        5760,
                        0,
                    )
                };
                if decoded < 0 {
                    return Err("Opus rejected audio packet".into());
                }
                let length = decoded as usize * usize::from(speakers.channels);
                let bytes = unsafe {
                    std::slice::from_raw_parts(samples.as_ptr().cast::<u8>(), length * 2)
                };
                if let Some((_, pcm)) = &mut files {
                    pcm.write_all(bytes)?;
                } else if let Some(output) = &live {
                    output.samples(&samples[..length]);
                }
                count += decoded;
            }
        }
        if idle {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    println!("Complete H264 frames {frames}, decoded PCM frames {count}");
    if frames == 0 || count == 0 {
        return Err("capture missing video or audio".into());
    }
    Ok(())
}

#[cfg(test)]
mod surround_tests {
    use super::*;
    #[cfg_attr(windows, link(name = "libopus-0", kind = "raw-dylib"))]
    #[cfg_attr(unix, link(name = "opus", kind = "static"))]
    unsafe extern "C" {
        fn opus_multistream_encoder_create(
            rate: i32,
            channels: i32,
            streams: i32,
            coupled: i32,
            map: *const u8,
            application: i32,
            error: *mut i32,
        ) -> *mut c_void;
        fn opus_multistream_encode(
            enc: *mut c_void,
            pcm: *const i16,
            frame_size: i32,
            data: *mut u8,
            max_len: i32,
        ) -> i32;
        fn opus_multistream_encoder_destroy(enc: *mut c_void);
    }

    #[test]
    fn negotiated_surround_decodes_real_opus_packets() {
        for (channels, description) in [
            (6, "a=fmtp:97 surround-params=642012345"),
            (8, "a=fmtp:97 surround-params=85301234567"),
        ] {
            let speakers = Speakers::from_sdp(channels, description).unwrap();
            assert_eq!(speakers.mapping[3], channels - 1);
            assert!(Speakers::from_sdp(channels, "a=fmtp:97 surround-params=21101").is_err());
            let pcm: Vec<i16> = (0..960)
                .flat_map(|t| {
                    (0..channels).map(move |ch| {
                        (((f64::from(t) * 0.04).sin() * 1000.0) as i16) * (i16::from(ch) + 1)
                    })
                })
                .collect();
            let map: Vec<_> = (0..channels).collect();
            let mut err = 0;
            unsafe {
                let encoder = opus_multistream_encoder_create(
                    48000,
                    channels.into(),
                    speakers.streams.into(),
                    speakers.coupled.into(),
                    map.as_ptr(),
                    2049,
                    &mut err,
                );
                assert!(!encoder.is_null());
                let mut packet = [0; 8192];
                let n =
                    opus_multistream_encode(encoder, pcm.as_ptr(), 960, packet.as_mut_ptr(), 8192);
                opus_multistream_encoder_destroy(encoder);
                assert!(n > 0);
                let decoder = Decoder(opus_multistream_decoder_create(
                    48000,
                    channels.into(),
                    speakers.streams.into(),
                    speakers.coupled.into(),
                    speakers.mapping.as_ptr(),
                    &mut err,
                ));
                assert!(!decoder.0.is_null());
                let mut out = vec![0; pcm.len()];
                assert_eq!(
                    opus_multistream_decode(
                        decoder.0,
                        packet.as_ptr(),
                        n,
                        out.as_mut_ptr(),
                        960,
                        0
                    ),
                    960
                );
                assert!(
                    out.chunks_exact(usize::from(channels))
                        .any(|frame| frame.iter().all(|sample| *sample != 0))
                );
            }
        }
    }
}
