// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! A session's decoded picture and bounded WASAPI render queue belong to its pane.
use crate::platform::{self, HARDWARE};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::{
    collections::VecDeque,
    error::Error,
    io::{Read, Write},
    net::SocketAddr,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub struct HardwareProbe {
    rx: std::sync::mpsc::Receiver<(&'static str, String)>,
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}
impl HardwareProbe {
    pub fn start() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = thread::spawn(move || {
            let start = std::time::Instant::now();
            let (state, message) = match hardware_decoder_available(&flag) {
                Ok(true) => ("verified", "Hardware H.264 decoder verified.".to_owned()),
                Ok(false) => ("failed", "Hardware H.264 decoding failed the startup check. Software decoding is available.".into()),
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => ("timeout", "The H.264 hardware check timed out. Check the active session decoder.".into()),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => ("cancelled", String::new()),
                Err(e) => ("error", format!("Could not check the hardware decoder: {e}")),
            };
            if let Some(path) = std::env::var_os("MOONLIGHT_PROBE_TRACE") {
                let _ = std::fs::write(path, serde_json::json!({"probe":state,"elapsed_ms":start.elapsed().as_millis()}).to_string());
            }
            let _ = tx.send((state, message));
        });
        Self {
            rx,
            stop,
            thread: Some(thread),
        }
    }
    pub fn poll(&self) -> Option<(&'static str, String)> {
        self.rx.try_recv().ok()
    }
}
impl Drop for HardwareProbe {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
/// The decoder that passed the startup check. Sessions try it first.
static PREFERRED: AtomicUsize = AtomicUsize::new(0);
/// Try each hardware decoder of this platform with a short clip.
fn hardware_decoder_available(stop: &AtomicBool) -> std::io::Result<bool> {
    let mut result = Ok(false);
    for (index, hardware) in HARDWARE.iter().enumerate() {
        result = decodes_probe(hardware, stop);
        match &result {
            Ok(true) => {
                PREFERRED.store(index, Ordering::Release);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => break,
            _ => {}
        }
    }
    result
}
/// Decoders in the order a session tries them; `None` is software.
fn attempts(settings: &crate::stream_settings::StreamSettings, count: usize, preferred: usize) -> Vec<Option<usize>> {
    if settings.decoder == "software" || (settings.yuv444 && settings.decoder != "hardware") {
        return vec![None];
    }
    let mut order: Vec<_> = (0..count).map(Some).collect();
    if preferred < count {
        order.remove(preferred);
        order.insert(0, Some(preferred));
    }
    if settings.decoder != "hardware" || count == 0 {
        order.push(None);
    }
    order
}
/// Exercise the same decoder and download filter used by the live path.
fn decodes_probe(hardware: &platform::Hardware, stop: &AtomicBool) -> std::io::Result<bool> {
    let exe = std::env::var_os("MOONLIGHT_FFMPEG")
        .map(PathBuf::from)
        .unwrap_or(std::env::current_exe()?.with_file_name(platform::FFMPEG));
    if !exe.is_absolute() {
        return Err(std::io::Error::other("Decoder path must be absolute"));
    }
    let mut process = platform::quiet(&mut Command::new(&exe))
        .current_dir(
            exe.parent()
                .ok_or_else(|| std::io::Error::other("Decoder has no parent directory"))?,
        )
        .args(["-nostdin", "-v", "error"])
        .args(hardware.args)
        .args([
            "-f",
            "h264",
            "-i",
            "pipe:0",
            "-vf",
            "hwdownload,format=nv12",
            "-frames:v",
            "1",
            "-abort_on",
            "empty_output",
            "-f",
            "null",
            "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let sent = process
        .stdin
        .take()
        .unwrap()
        .write_all(include_bytes!("decoder-probe.h264"));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if let Some(status) = process.try_wait()? {
            return Ok(sent.is_ok() && status.success());
        }
        if stop.load(Ordering::Acquire) || std::time::Instant::now() >= deadline {
            let _ = process.kill();
            let _ = process.wait();
            let kind = if stop.load(Ordering::Acquire) {
                std::io::ErrorKind::Interrupted
            } else {
                std::io::ErrorKind::TimedOut
            };
            return Err(kind.into());
        }
        thread::sleep(std::time::Duration::from_millis(25));
    }
}
#[derive(Default)]
pub struct Surface {
    pub settings: crate::stream_settings::StreamSettings,
    pub muted: AtomicBool,
    pub timeout_seconds: u64,
    pub(crate) default_timeout: bool,
    pub endpoint: Mutex<Option<crate::control::TransferEndpoint>>,
    /// The host answered that it has no automatic clipboard exchange.
    pub clipboard_unsupported: AtomicBool,
    pub input: Mutex<VecDeque<crate::input::Input>>,
    /// Pad requests of this host, read only while its pane has the pads.
    pub feedback: Mutex<Vec<(u16, crate::gamepad::Feedback)>>,
    /// `x-ss-general.featureFlags` of the host.
    pub host_features: std::sync::atomic::AtomicU32,
    pub picture: Mutex<Option<Arc<Vec<u8>>>>,
    pub status: Mutex<String>,
    pub(crate) cancel: crate::control::Cancellation,
    pub(crate) stop: AtomicBool,
    pub(crate) input_ready: AtomicBool,
    pub releases: std::sync::atomic::AtomicU64,
    pub presented: std::sync::atomic::AtomicU64,
    pub recovery_requests: std::sync::atomic::AtomicU64,
    pub last_recovery: std::sync::Mutex<Option<std::time::Instant>>,
    pub warning_paints: std::sync::atomic::AtomicU64,
    pub paced_frames: std::sync::atomic::AtomicU64,
    pub compositor_flushes: std::sync::atomic::AtomicU64,
    pub video_format: std::sync::atomic::AtomicU8,
    /// Host reported HDR mode off after HDR was negotiated: decoded 10-bit pictures are SDR.
    pub hdr_host_off: AtomicBool,
    /// HDR was requested, but the host has no 10-bit profile for it: the session is SDR.
    pub hdr_unsupported: AtomicBool,
    /// `picture` holds `hdr::pack_yuv10` words. Written while `picture` is locked.
    pub picture_pq: AtomicBool,
    /// Tone-map peak in nits from the host's mastering metadata; zero means unknown.
    pub hdr_peak_nits: std::sync::atomic::AtomicU32,
    pub app_title: std::sync::OnceLock<String>,
    pub launched_app: std::sync::atomic::AtomicU32,
    pub quit_requested: AtomicBool,
    // One wakeup per pane is enough. The receiver always takes the latest picture.
    pub frame_pending: AtomicBool,
    pub frame_window: std::sync::atomic::AtomicUsize,
    // Relative to frame_trace. No per-frame allocation unless diagnostics are enabled.
    pub timeline: Mutex<Vec<(u64, u8)>>,
    pub frame_trace: Option<(std::time::Instant, Mutex<Vec<(u64, u64)>>)>,
    pub window_painted: AtomicBool,
    pub active_decoder: std::sync::atomic::AtomicU8,
    pub pointer_trace: Option<Mutex<Vec<(u64, i16, i16)>>>,
    pub paints: std::sync::atomic::AtomicU64,
    pub played: std::sync::atomic::AtomicU64,
}
impl Surface {
    pub fn mark(&self, stage: u8) {
        if let Some((start, _)) = &self.frame_trace {
            let mut rows = self.timeline.lock().unwrap();
            if rows.len() < 196608 {
                rows.push((start.elapsed().as_micros() as u64, stage));
            }
        }
    }
    pub fn decoder_name(&self) -> &'static str {
        match self.active_decoder.load(Ordering::Acquire) {
            0 => "pending",
            2 => "software",
            // 1 is the first hardware decoder, 3 and up are the others.
            n => HARDWARE
                .get(usize::from(n.saturating_sub(2)))
                .map_or("hardware", |h| h.name),
        }
    }
    /// The session carries 10-bit pictures.
    pub fn hdr(&self) -> bool {
        self.settings.hdr && !self.hdr_unsupported.load(Ordering::Acquire)
    }
    /// Brightest luminance in nits the host announced, with the HDR10 default when it did not.
    pub fn peak_nits(&self) -> u32 {
        match self.hdr_peak_nits.load(Ordering::Acquire) {
            0 => 1000,
            n => n,
        }
    }
    pub fn interactive(&self) -> bool {
        self.input_ready.load(Ordering::Acquire) && !self.disconnected()
    }
    pub fn disconnected(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }
}
pub struct Player {
    pub generation: u64,
    pub surface: Arc<Surface>,
    pub config: serde_json::Value,
    pane: String,
    pub address: SocketAddr,
    worker: Option<thread::JoinHandle<()>>,
}
impl Player {
    pub fn stop(&self) {
        self.surface.frame_window.store(0, Ordering::Release);
        self.surface.stop.store(true, Ordering::Release);
        crate::control::Abort::cancel(&self.surface.cancel);
    }
    pub fn finished(&self) -> bool {
        self.worker.as_ref().is_none_or(|w| w.is_finished())
    }
    pub fn start(
        pane: String,
        address: SocketAddr,
        identity: PathBuf,
        app: String,
        config: serde_json::Value,
        test_blocked: bool,
    ) -> Self {
        let surface = Arc::new(Surface {
            pointer_trace: std::env::var_os("MOONLIGHT_TEST_POINTER").map(|_| Mutex::new(Vec::new())),
            frame_trace: std::env::var_os("MOONLIGHT_FRAME_TRACE")
                .map(|_| (std::time::Instant::now(), Mutex::new(Vec::new()))),
            settings: crate::stream_settings::StreamSettings::from_options(&config[5]),
            timeout_seconds: config[4].as_i64().unwrap_or(3).clamp(1, 60) as u64,
            default_timeout: config[4].is_null(),
            ..Default::default()
        });
        let state = surface.clone();
        let worker = thread::spawn(move || {
            let result = crate::control::play(address, &identity, &app, &state);
            let result = match result {
                Err(e) if test_blocked && !state.stop.load(Ordering::Acquire) => {
                    let reachable = std::net::TcpStream::connect_timeout(
                        &address,
                        std::time::Duration::from_millis(800),
                    )
                    .is_ok();
                    let test = if reachable {
                        "Host control port responds; check the media path and host logs."
                    } else {
                        "Host control port did not respond; check the address, network and host firewall."
                    };
                    Err(format!("{e}. {test}").into())
                }
                other => other,
            };
            let result = if state.quit_requested.load(Ordering::Acquire) {
                let app = state.launched_app.load(Ordering::Acquire);
                crate::control::finish_application(address, &identity, app, true)
            } else {
                result
            };
            state.stop.store(true, Ordering::Release);
            state.endpoint.lock().unwrap().take();
            *state.status.lock().unwrap() = match result {
                Ok(()) => "Disconnected".into(),
                Err(e) => format!("Stream: {e}"),
            };
        });
        static NEXT_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Self {
            generation: NEXT_GENERATION.fetch_add(1, Ordering::Relaxed),
            surface,
            config,
            address,
            pane,
            worker: Some(worker),
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
        if let Some(task) = self.worker.take() {
            let _ = task.join();
        }
        if let Some(path) = std::env::var_os("MOONLIGHT_TEST_COUNTERS")
            && let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
        {
            let trace = self.surface.frame_trace.as_ref().map(|(_, rows)| rows.lock().unwrap().clone());
            let epoch = self.surface.frame_trace.as_ref().and_then(|(start, _)| {
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?
                    .checked_sub(start.elapsed()).map(|d| d.as_micros() as u64)
            });
            let row = serde_json::json!({"generation":self.generation,"wire_position":self.surface.pointer_trace.as_ref().map(|v|v.lock().unwrap().clone()),"decoder_active":self.surface.decoder_name(),"decoder_requested":self.surface.settings.decoder,"trace_epoch_us":epoch,"timeline_us_stage":*self.surface.timeline.lock().unwrap(),"paint_us_frame":trace,"pane":self.pane,"recovery_requests":self.surface.recovery_requests.load(Ordering::Relaxed),"warning_paints":self.surface.warning_paints.load(Ordering::Relaxed),"paced_frames":self.surface.paced_frames.load(Ordering::Relaxed),"compositor_flushes":self.surface.compositor_flushes.load(Ordering::Relaxed),"paints":self.surface.paints.load(Ordering::Relaxed),"decoded":self.surface.presented.load(Ordering::Relaxed),"pcm_rendered":self.surface.played.load(Ordering::Relaxed),"status":*self.surface.status.lock().unwrap()});
            let _ = writeln!(file, "{row}");
        }
        eprintln!(
            "Session decoded {} frames and rendered {} PCM frames. {}",
            self.surface.presented.load(Ordering::Relaxed),
            self.surface.played.load(Ordering::Relaxed),
            self.surface.status.lock().unwrap()
        );
    }
}
// The decoder probes the stream before it produces its first picture. A burst at
// that point can overflow the normal four-frame queue and break the reference
// chain. Allow at most 16 extra small packets (4 MiB) during this phase only.
const STARTUP_QUEUE: usize = 20;
fn queue_full(queued: usize, bytes: usize, started: bool) -> bool {
    queued >= STARTUP_QUEUE || (queued >= 4 && (started || bytes > 256 * 1024))
}
struct Codec {
    grace_ms: u32,
    child: Child,
    input: Option<std::sync::mpsc::SyncSender<(Vec<u8>, Arc<()>)>>,
    // One owner here, plus one token per queued frame. A disconnected receiver
    // drops the tokens too, so a full queue cannot mask decoder failure.
    queued: Arc<()>,
    threads: Vec<thread::JoinHandle<()>>,
}
impl Drop for Codec {
    fn drop(&mut self) {
        self.input.take();
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_millis(u64::from(self.grace_ms));
        while matches!(self.child.try_wait(), Ok(None)) && std::time::Instant::now() < deadline {
            thread::sleep(std::time::Duration::from_millis(10));
        }
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        for worker in self.threads.drain(..) {
            let _ = worker.join();
        }
    }
}
pub(crate) struct Output {
    codec: Codec,
    /// Decoders left to try after the current one fails.
    fallback: VecDeque<Option<usize>>,
    decoder: PathBuf,
    surface: Arc<Surface>,
    pub needs_idr: bool,
    audio: Arc<Mutex<VecDeque<f32>>>,
    _device: Option<cpal::Stream>,
}
impl Output {
    pub fn open(surface: &Arc<Surface>) -> Result<Self> {
        let audio = Arc::new(Mutex::new(VecDeque::<f32>::with_capacity(16384)));
        let device = match Self::speaker(surface, &audio) {
            Ok(device) => Some(device),
            Err(error)
                if platform::AUDIO_REQUIRED
                    && std::env::var_os("MOONLIGHT_TEST_NO_AUDIO").is_none() =>
            {
                return Err(error);
            }
            Err(error) => {
                eprintln!("Streaming without sound: {error}");
                None
            }
        };
        let decoder = std::env::var_os("MOONLIGHT_FFMPEG")
            .map(PathBuf::from)
            .unwrap_or(std::env::current_exe()?.with_file_name(platform::FFMPEG));
        if !decoder.is_absolute() || !Path::new(&decoder).is_file() {
            return Err(format!("set MOONLIGHT_FFMPEG to an absolute FFmpeg executable or install {} beside the client", platform::FFMPEG).into());
        }
        let mut fallback = VecDeque::from(attempts(
            &surface.settings,
            HARDWARE.len(),
            PREFERRED.load(Ordering::Acquire),
        ));
        let first = fallback.pop_front().flatten();
        let codec = Self::decoder(&decoder, surface, first)?;
        Ok(Self {
            codec,
            fallback,
            decoder,
            surface: surface.clone(),
            needs_idr: false,
            audio,
            _device: device,
        })
    }
    fn speaker(
        surface: &Arc<Surface>,
        audio: &Arc<Mutex<VecDeque<f32>>>,
    ) -> Result<cpal::Stream> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("no audio output device")?;
        let config = cpal::StreamConfig {
            channels: u16::from(surface.settings.channels),
            sample_rate: cpal::SampleRate(48000),
            buffer_size: cpal::BufferSize::Default,
        };
        let queue = audio.clone();
        let stats = surface.clone();
        let device = device.build_output_stream(
            &config,
            move |out: &mut [f32], _| {
                out.fill(0.0);
                if let Ok(mut q) = queue.try_lock() {
                    let n = q.len().min(out.len());
                    for v in out.iter_mut().take(n) {
                        *v = q.pop_front().unwrap_or(0.0)
                    }
                    if stats.muted.load(Ordering::Relaxed) {
                        out.fill(0.0);
                    }
                    stats.played.fetch_add(
                        (n / usize::from(stats.settings.channels)) as u64,
                        Ordering::Relaxed,
                    );
                }
            },
            |_| {},
            None,
        )?;
        device.play()?;
        Ok(device)
    }
    fn decoder(path: &Path, surface: &Arc<Surface>, hardware: Option<usize>) -> Result<Codec> {
        let software = hardware.is_none();
        let mut cmd = Command::new(path);
        cmd.args(["-nostdin", "-loglevel", "error"]);
        if let Some(index) = hardware {
            cmd.args(HARDWARE[index].args);
        }
        let scale = format!(
            "scale={}:{}",
            surface.settings.width, surface.settings.height
        );
        let hdr = surface.hdr();
        let filter = if software {
            scale
        } else {
            format!(
                "hwdownload,format={},{scale}",
                match (hdr, surface.settings.yuv444) {
                    (true, true) => "xv30le",
                    (true, false) => "p010le",
                    (false, true) => "yuv444p",
                    (false, false) => "nv12",
                }
            )
        };
        let filter = if hdr {
            // Keep 10-bit planar precision until the PQ tone map; swscale only rescales.
            format!(
                "{filter},format={}",
                if surface.settings.yuv444 { "yuv444p10le" } else { "yuv420p10le" }
            )
        } else {
            filter
        };
        let bitstream = match surface.video_format.load(Ordering::Acquire) {
            1 => "hevc",
            2 => "obu",
            _ => "h264",
        };
        // FFmpeg otherwise buffers per logical CPU in each small software stream.
        // Keep full parallelism for larger or HDR conversions.
        let small_sdr = !hdr && surface.settings.width <= 1280 && surface.settings.height <= 720;
        if small_sdr {
            cmd.args(["-threads", if software { "2" } else { "1" }, "-filter_threads", "2"]);
        } else if software {
            // Frame threading holds one picture per worker, i.e. one frame of delay each.
            cmd.args(["-threads", "4"]);
        }
        cmd.args(["-fflags", "nobuffer", "-flags", "low_delay"]);
        let mut child = platform::quiet(&mut cmd)
            .args([
                "-probesize",
                "32768",
                "-analyzeduration",
                "0",
                "-f",
                bitstream,
                "-i",
                "pipe:0",
                "-vf",
                &filter,
                "-pix_fmt",
                match (hdr, surface.settings.yuv444) {
                    (false, _) => "bgra",
                    (true, false) => "yuv420p10le",
                    (true, true) => "yuv444p10le",
                },
            ])
            // Rawvideo needs no parallel compression. Auto frame threading
            // queues one picture per worker before writing the first BGRA frame.
            .args(if small_sdr { &["-threads", "1"][..] } else { &[] })
            .args(["-f", "rawvideo", "pipe:1"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut output = child.stdout.take().ok_or("no decoder output")?;
        let mut input = child.stdin.take().ok_or("no decoder input")?;
        let (tx, rx) = std::sync::mpsc::sync_channel::<(Vec<u8>, Arc<()>)>(STARTUP_QUEUE);
        let feeder = surface.clone();
        let feed = thread::spawn(move || {
            for (frame, token) in rx {
                drop(token);
                if input.write_all(&frame).is_err() {
                    break;
                }
                feeder.mark(1);
            }
        });
        let grace_ms = surface.settings.shutdown_grace_ms;
        let surface = surface.clone();
        let reader = thread::spawn(move || {
            let period = std::time::Duration::from_secs_f64(1.0 / surface.settings.fps as f64);
            let mut first_picture = true;
            let mut next = std::time::Instant::now();
            loop {
                let (w, h) = (surface.settings.width as usize, surface.settings.height as usize);
                let mut picture = vec![
                    0;
                    if hdr {
                        crate::hdr::frame_bytes(w, h, surface.settings.yuv444)
                    } else {
                        w * h * 4
                    }
                ];
                if output.read_exact(&mut picture).is_err() {
                    break;
                }
                if first_picture {
                    let active = match hardware {
                        None => 2,
                        Some(0) => 1,
                        Some(n) => n as u8 + 2,
                    };
                    surface.active_decoder.store(active, Ordering::Release);
                    first_picture = false;
                }
                surface.mark(2);
                let mut pq = false;
                if hdr {
                    let full = surface.settings.yuv444;
                    let converted = if surface.hdr_host_off.load(Ordering::Acquire) {
                        crate::hdr::sdr_10bit_to_bgra(&picture, w, h, full)
                    } else if crate::hdr::OUTPUT.load(Ordering::Acquire) {
                        pq = true;
                        crate::hdr::pack_yuv10(&picture, w, h, full)
                    } else {
                        crate::hdr::tone_map(&picture, w, h, full, surface.peak_nits() as f32)
                    };
                    match converted {
                        Some(bgra) => picture = bgra,
                        None => break,
                    }
                }
                if surface.settings.frame_pacing {
                    let now = std::time::Instant::now();
                    if next > now {
                        thread::sleep(next - now);
                        surface.paced_frames.fetch_add(1, Ordering::Relaxed);
                    }
                    next = next.max(now) + period;
                }
                let mut latest = surface.picture.lock().unwrap();
                *latest = Some(Arc::new(picture));
                surface.picture_pq.store(pq, Ordering::Release);
                surface.presented.fetch_add(1, Ordering::Relaxed);
                drop(latest);
                let window = surface.frame_window.load(Ordering::Acquire);
                if window != 0
                    && !surface.frame_pending.swap(true, Ordering::AcqRel)
                    && !platform::notify_window(window)
                {
                    surface.frame_pending.store(false, Ordering::Release);
                }
            }
        });
        Ok(Codec {
            grace_ms,
            child,
            input: Some(tx),
            queued: Arc::new(()),
            threads: vec![feed, reader],
        })
    }
    pub fn samples(&self, samples: &[i16]) {
        let mut q = self.audio.lock().unwrap();
        if q.len() + samples.len() > 8192 * usize::from(self.surface.settings.channels) {
            q.clear()
        }
        q.extend(samples.iter().map(|s| *s as f32 / 32768.0));
    }
}
impl Write for Output {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        use std::sync::mpsc::TrySendError;
        self.surface.mark(0);
        if queue_full(
            Arc::strong_count(&self.codec.queued) - 1,
            b.len(),
            self.surface.presented.load(Ordering::Relaxed) != 0,
        ) {
            self.surface.mark(3);
            self.needs_idr = true;
            return Ok(b.len());
        }
        let packet = (b.to_vec(), self.codec.queued.clone());
        match self.codec.input.as_ref().unwrap().try_send(packet) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) => {
                self.surface.mark(3);
                self.needs_idr = true;
            }
            Err(TrySendError::Disconnected(_)) if !self.fallback.is_empty() => {
                let next = self.fallback.pop_front().flatten();
                self.codec = Self::decoder(&self.decoder, &self.surface, next)
                    .map_err(|e| std::io::Error::other(e.to_string()))?;
                self.needs_idr = true;
            }
            Err(TrySendError::Disconnected(_)) => {
                return Err(std::io::Error::other("software video decoder stopped"));
            }
        }
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod decoder_format_tests {
    use super::*;

    #[test]
    #[ignore = "requires a pinned release FFmpeg selected by MOONLIGHT_FFMPEG"]
    fn pinned_decoder_outputs_real_hevc_av1_and_full_chroma_frames() {
        let decoder = PathBuf::from(std::env::var_os("MOONLIGHT_FFMPEG").unwrap());
        for (name, format, caps, chroma, sample) in [
            (
                "HEVC",
                1,
                0x100,
                false,
                include_bytes!("../tests/media/neutral.hevc").as_slice(),
            ),
            (
                "AV1",
                2,
                0x10000,
                false,
                include_bytes!("../tests/media/neutral.obu").as_slice(),
            ),
            (
                "H.264",
                0,
                0x40000,
                true,
                include_bytes!("../tests/media/chroma444.h264").as_slice(),
            ),
        ] {
            let mut state = Surface::default();
            state.settings.width = 128;
            state.settings.height = 128;
            state.settings.codec = name.to_lowercase();
            state.settings.yuv444 = chroma;
            assert!(state.settings.select_codec(1).is_err());
            assert_eq!(state.settings.select_codec(caps).unwrap(), format);
            assert!(
                state
                    .settings
                    .announce_for(format)
                    .contains(&format!("bitStreamFormat:{format}"))
            );
            state.video_format.store(format, Ordering::Release);
            let state = Arc::new(state);
            let mut worker = Output::decoder(&decoder, &state, None).unwrap();
            worker.input.take().unwrap().send((sample.to_vec(), worker.queued.clone())).unwrap();
            assert!(worker.child.wait().unwrap().success());
            for thread in worker.threads.drain(..) {
                thread.join().unwrap();
            }
            let picture = state.picture.lock().unwrap();
            let image = picture.as_ref().unwrap();
            assert_eq!(image.len(), 128 * 128 * 4);
            assert!(image[0..3].iter().any(|&v| v > 15));
            if chroma {
                assert!(image[0].abs_diff(image[4]) > 80);
            }
        }
    }

    #[test]
    #[ignore = "requires a pinned release FFmpeg selected by MOONLIGHT_FFMPEG"]
    fn pinned_decoder_keeps_ten_bit_precision_and_tone_maps_hdr10_av1() {
        let decoder = PathBuf::from(std::env::var_os("MOONLIGHT_FFMPEG").unwrap());
        let mut state = Surface::default();
        state.settings.width = 128;
        state.settings.height = 128;
        state.settings.codec = "av1".into();
        state.settings.hdr = true;
        assert!(state.settings.select_codec(1 | 0x10000).is_err());
        assert_eq!(state.settings.select_codec(0x20000).unwrap(), 2);
        state.video_format.store(2, Ordering::Release);
        state.hdr_peak_nits.store(1000, Ordering::Release);
        let state = Arc::new(state);
        let mut worker = Output::decoder(&decoder, &state, None).unwrap();
        worker
            .input
            .take()
            .unwrap()
            .send((include_bytes!("../tests/media/hdr10.obu").to_vec(), worker.queued.clone()))
            .unwrap();
        assert!(worker.child.wait().unwrap().success());
        for thread in worker.threads.drain(..) {
            thread.join().unwrap();
        }
        let picture = state.picture.lock().unwrap();
        let image = picture.as_ref().unwrap();
        assert_eq!(image.len(), 128 * 128 * 4);
        assert!(image.chunks(4).any(|p| p[..3].iter().any(|&v| v > 40)));
        assert!(image.chunks(4).all(|p| p[3] == 255));
        assert_eq!(state.presented.load(Ordering::Relaxed), 6);
    }
}

#[test]
fn bootstrap_queue_is_bounded_and_reverts_after_first_picture() {
    assert!(!queue_full(3, 512 * 1024, true));
    assert!(queue_full(4, 1, true));
    assert!(!queue_full(19, 256 * 1024, false));
    assert!(queue_full(20, 1, false));
    assert!(queue_full(4, 256 * 1024 + 1, false));
}

#[test]
fn decoder_order_ends_in_software_unless_hardware_is_required() {
    let mut settings = crate::stream_settings::StreamSettings::default();
    settings.decoder = "auto".into();
    assert_eq!(attempts(&settings, 1, 0), [Some(0), None]);
    assert_eq!(attempts(&settings, 3, 1), [Some(1), Some(0), Some(2), None]);
    assert_eq!(attempts(&settings, 0, 0), [None]);
    settings.decoder = "hardware".into();
    assert_eq!(attempts(&settings, 1, 0), [Some(0)]);
    settings.decoder = "software".into();
    assert_eq!(attempts(&settings, 3, 0), [None]);
    settings.decoder = "auto".into();
    settings.yuv444 = true;
    assert_eq!(attempts(&settings, 3, 0), [None]);
}
