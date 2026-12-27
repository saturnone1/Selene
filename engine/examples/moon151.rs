// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#[cfg(windows)]
#[path = "../src/qt_registration.rs"]
mod raw_mouse;
// Relative pointer and system key capture for the foreground Qt window.
#[cfg_attr(windows, path = "../src/qt_mouse.rs")]
#[cfg_attr(unix, path = "../src/platform/pointer.rs")]
mod qt_mouse;
#[path = "../src/presence.rs"]
mod presence;
#[cfg_attr(windows, path = "../src/qt_system_keys.rs")]
#[cfg_attr(unix, path = "../src/platform/system_keys.rs")]
mod qt_system_keys;
#[path = "../src/transfer.rs"]
mod transfer;
use moonlight_workspace::{self as ml, control, input::Input, playback::Player};
use serde_json::{Value as V, json};
use std::sync::Arc;
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashSet},
    ffi::{CStr, CString, c_char},
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    sync::{Mutex, atomic::Ordering::Acquire},
    time::{Duration, Instant},
};
type R<T> = Result<T, String>;
static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);
thread_local! {static REPLY:RefCell<CString>=RefCell::default();}
fn string<'a>(r: &'a V, k: &str) -> R<&'a str> {
    r[k].as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("missing {k}"))
}
fn number(r: &V, k: &str) -> R<i16> {
    r[k].as_i64()
        .and_then(|n| n.try_into().ok())
        .ok_or_else(|| format!("invalid {k}"))
}
fn addr(host: &str) -> R<SocketAddr> {
    let a = host
        .trim()
        .parse::<SocketAddr>()
        .or_else(|_| {
            host.trim()
                .parse::<IpAddr>()
                .map(|ip| SocketAddr::new(ip, 47989))
        })
        .map_err(|_| "Expected IP or IP:port")?;
    if a.port() == 0 || a.ip().is_unspecified() || a.ip().is_multicast() {
        return Err("Invalid host".into());
    }
    Ok(a)
}
struct Session {
    slot: u32,
    p: Player,
    retry: Option<Instant>,
}
#[derive(Default)]
struct Engine {
    awake: ml::platform::KeepAwake,
    mouse: Option<qt_mouse::Capture>,
    probe: Option<ml::playback::HardwareProbe>,
    probe_state: V,
    presence: presence::Presence,
    touch: ml::touchpad::Pad,
    web: bool,
    drain: Option<(Arc<ml::playback::Surface>, u64)>,
    last_release: V,
    transfer: Option<transfer::Job>,
    transfer_state: V,
    inbox: BTreeMap<String, String>,
    profile: PathBuf,
    identity: PathBuf,
    doc: V,
    selected: String,
    active: String,
    sessions: BTreeMap<String, Session>,
    retiring: Vec<Player>,
    muted: HashSet<String>,
    pair: V,
    job: Option<control::PairJob>,
    system: Option<qt_system_keys::Capture>,
    background: bool,
    background_controller: String,
    clipboard: Option<ml::clipboard::Exchange>,
    /// Reads pads from the first moment the setting is on until shutdown.
    pads: Option<ml::pads::Hub>,
    mode: String,
}
impl Engine {
    fn release(&mut self) {
        self.mouse.take();
        self.system.take();
        self.touch = Default::default();
        if let Some(clipboard) = &self.clipboard {
            clipboard.deactivate();
        }
        let id = if self.background_controller.is_empty() {
            &self.active
        } else {
            &self.background_controller
        };
        if let Some(s) = self.sessions.get(id) {
            // Preserve the original release barrier if background admission is
            // revoked before its first poll. Never erase a queued neutral packet.
            if self.drain.is_some() {
                self.background_controller.clear();
                self.active.clear();
                return;
            }
            let f = &s.p.surface;
            f.input.lock().unwrap().clear();
            if let Some(pads) = &self.pads {
                pads.aim(None, Default::default());
            }
            let mut q = f.input.lock().unwrap();
            self.drain = Some((f.clone(), f.releases.load(Acquire) + 1));
            self.last_release = json!({"id":id,"address":s.p.address.to_string(),"generation":s.p.generation,"status":"pending"});
            q.push_back(Input::Release);
        }
        self.active.clear();
        self.background_controller.clear();
    }
    fn releasing(&mut self) -> String {
        if let Some((f, n)) = &self.drain {
            if f.releases.load(Acquire) >= *n {
                self.last_release["status"] = json!("dispatched")
            } else if f.disconnected() {
                self.last_release["status"] = json!("disconnected")
            } else {
                return self.last_release["id"].as_str().unwrap_or("").into();
            }
            self.drain = None;
        }
        String::new()
    }
    fn stop(&mut self, id: &str) {
        if let Some(job) = &self.transfer
            && job.pane == id
        {
            job.cancel()
        }
        if self.active == id || self.background_controller == id {
            self.release()
        }
        if let Some(s) = self.sessions.remove(id) {
            s.p.stop();
            self.retiring.push(s.p);
        }
    }
    fn audio(&self) {
        for (id, s) in &self.sessions {
            let mute = self.muted.contains(id)
                || self.doc["audioPolicy"] == "muted"
                || (self.doc["audioPolicy"] == "selected" && id != &self.selected)
                || (self.background && self.doc["muteInBackground"] == true);
            s.p.surface
                .muted
                .store(mute, std::sync::atomic::Ordering::Release);
        }
    }
    fn set(&mut self, doc: V) -> Vec<V> {
        if self.probe_state.is_null() || (self.doc["configurationWarnings"] != false) != (doc["configurationWarnings"] != false) {
            if doc["configurationWarnings"] != false {
                self.probe_state = probe_value("checking", "");
                self.probe = Some(ml::playback::HardwareProbe::start());
            } else {
                self.probe = None;
                self.probe_state = probe_value("disabled", "");
            }
        }
        if (self.system.is_some() && self.doc["systemKeys"] != doc["systemKeys"])
            || (self.doc["absoluteMouseMode"] == false) != (doc["absoluteMouseMode"] == false) {
            self.release()
        }
        let mut restart = Vec::new();
        let visible = ml::leaves(&doc["layout"]);
        let selected = doc["activePane"]
            .as_str()
            .filter(|id| visible.iter().any(|x| x == id))
            .unwrap_or(&visible[0])
            .to_string();
        if !self.background_controller.is_empty()
            && (selected != self.selected || doc["backgroundGamepad"] != true)
        {
            self.release()
        }
        self.selected = selected;
        for id in self.sessions.keys().cloned().collect::<Vec<_>>() {
            let pane = doc["panes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == id);
            if (!visible.contains(&id) && doc["presetKeepConnections"] == false)
                || pane.is_none_or(|p| ml::connection_key(&doc, p) != self.sessions[&id].p.config)
            {
                // Reapply settings only to already-running sessions whose actual target is unchanged.
                if let Some(pane) = pane
                    && (visible.contains(&id) || doc["presetKeepConnections"] != false)
                    && !self.sessions[&id].p.finished()
                    && pane["chooseApplication"] != true
                {
                    let key = ml::connection_key(&doc, pane);
                    if (0..4).all(|i| key[i] == self.sessions[&id].p.config[i]) {
                        restart.push(id.clone())
                    }
                }
                self.stop(&id)
            }
        }
        self.doc = doc;
        self.share_clipboard();
        let user_mappings = ml::mappings::doc_mappings(&self.doc);
        if self.pads.is_none()
            && (self.doc["controllerInput"] != false || self.doc["forceGamepad"] == true)
        {
            self.pads = Some(ml::pads::Hub::start_with_mappings(user_mappings));
        } else if let Some(pads) = &self.pads {
            pads.set_mappings(user_mappings);
        }
        self.audio();
        restart
            .into_iter()
            .map(|id| {
                let error = self.connect(&id, false).err();
                json!({"id":id,"error":error})
            })
            .collect()
    }
    /// Follow the setting, which is on by default as in the old client.
    fn share_clipboard(&mut self) {
        let wanted = self.doc["clipboardSync"] != false;
        if wanted == self.clipboard.is_some() {
            return;
        }
        self.clipboard = wanted.then(|| {
            ml::clipboard::Exchange::start(ml::clipboard::sequence, ml::clipboard::Desktop)
        });
        self.enter_clipboard();
    }
    fn enter_clipboard(&self) {
        let Some(clipboard) = &self.clipboard else {
            return;
        };
        let Some(surface) = self.sessions.get(&self.active).map(|s| &s.p.surface) else {
            return;
        };
        let endpoint = surface.endpoint.lock().unwrap().clone();
        if let Some(endpoint) = endpoint
            && !surface.clipboard_unsupported.load(Acquire)
        {
            clipboard.activate(ml::clipboard::Target {
                surface: surface.clone(),
                host: Box::new(control::ClipboardChannel::new(endpoint)),
            });
        }
    }
    fn connect(&mut self, id: &str, restart: bool) -> R<()> {
        let p = self.doc["panes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == id)
            .ok_or("Unknown pane")?;
        if ml::kind(p) != "stream" || p["chooseApplication"] == true {
            return Err("Select a stream application".into());
        }
        let address = addr(
            p["target"]["host"]
                .as_str()
                .or(p["host"].as_str())
                .ok_or("Missing host")?,
        )?;
        let app = p["target"]["app"]
            .as_str()
            .or(p["app"].as_str())
            .unwrap_or("Desktop")
            .to_string();
        let config = ml::connection_key(&self.doc, p);
        if self.retiring.iter().any(|p| {
            p.address == address && !p.finished() && p.surface.quit_requested.load(Acquire)
        }) {
            return Err("Waiting for host quit".into());
        }
        if self.sessions.get(id).is_some_and(|s| !s.p.finished()) && !restart {
            return Err("Already connected".into());
        }
        self.stop(id);
        let slot = (0..128)
            .find(|slot| self.sessions.values().all(|s| s.slot != *slot))
            .ok_or("Pane limit")?;
        let p = Player::start(
            id.into(),
            address,
            self.identity.clone(),
            app,
            config,
            self.doc["detectBlockedConnections"] != false,
        );
        self.sessions.insert(
            id.into(),
            Session {
                slot,
                p,
                retry: None,
            },
        );
        self.audio();
        Ok(())
    }
    fn tick(&mut self) -> R<V> {
        if let Some((state, message)) = self.probe.as_ref().and_then(|probe| probe.poll()) {
            self.probe_state = probe_value(state, &message);
            self.probe = None;
        }
        if self.mouse.as_ref().is_some_and(|m| !m.valid()) {
            self.release();
        }
        if let Some(job) = &self.transfer {
            while let Ok(update) = job.rx.try_recv() {
                match update {
                    transfer::Update::Progress(done,total) => {
                        self.transfer_state["bytesDone"] = json!(done);
                        self.transfer_state["bytesTotal"] = json!(total);
                        self.transfer_state["message"] = json!(format!("{done} / {total} bytes"));
                    }
                    transfer::Update::Text(sequence, text) => {
                        if sequence == 0 && !job.canceled() && !job.surface.disconnected() {
                            self.inbox.insert(self.transfer_state["jobId"].as_str().unwrap().to_owned(), text);
                        }
                    }
                    transfer::Update::Verified(hash) => self.transfer_state["verified"] = json!(hash),
                    transfer::Update::Retained => self.transfer_state["sourceRetained"] = json!(true),
                    transfer::Update::Unconfirmed => self.transfer_state["unconfirmed"] = json!(true),
                    transfer::Update::Done(status, msg) => {
                        self.transfer_state["status"] = json!(status);
                        self.transfer_state["message"] = json!(msg);
                        self.transfer = None;
                        break;
                    }
                }
            }
        }
        self.retiring.retain(|p| !p.finished());
        if let Some(result) = self.job.as_mut().and_then(control::PairJob::poll) {
            self.job = None;
            self.pair["status"] = json!(if result.is_ok() { "paired" } else { "failed" });
            self.pair["error"] = json!(result.err().unwrap_or_default());
        }
        if !self.background_controller.is_empty()
            && self
                .sessions
                .get(&self.background_controller)
                .is_none_or(|s| !s.p.surface.interactive())
        {
            self.release()
        }
        if !self.active.is_empty()
            && self
                .sessions
                .get(&self.active)
                .is_none_or(|s| !s.p.surface.interactive())
        {
            self.release()
        }
        let title = self
            .sessions
            .get(&self.selected)
            .filter(|s| {
                self.doc["richPresence"] == true
                    && s.p.surface.interactive()
                    && s.p.surface.presented.load(Acquire) > 0
            })
            .and_then(|s| s.p.surface.app_title.get());
        self.presence.update(title.map(String::as_str));
        let awake = self
            .sessions
            .values()
            .any(|s| s.p.surface.settings.keep_awake && s.p.surface.interactive());
        self.awake.set(awake);
        let now = Instant::now();
        let delay = Duration::from_secs(
            self.doc["reconnectDelaySeconds"]
                .as_u64()
                .unwrap_or(2)
                .clamp(1, 60),
        );
        let mut retry = vec![];
        for (id, s) in &mut self.sessions {
            if self.doc["autoReconnect"] == true && s.p.finished() {
                if *s.retry.get_or_insert(now + delay) <= now {
                    retry.push(id.clone());
                    s.retry = None;
                }
            } else {
                s.retry = None;
            }
        }
        for id in retry {
            self.connect(&id, true)?
        }
        let sessions:Vec<_>=self.sessions.iter().map(|(id,s)|{
 let p=&s.p;let f=&p.surface;
 let recoveries = f.recovery_requests.load(Acquire);
 let warning = self.doc["connectionWarnings"] != false && !p.finished()
     && recent_recovery(recoveries, f.last_recovery.lock().unwrap().map(|t|t.elapsed()));
 json!({"id":id,"slot":s.slot,"generation":p.generation,"address":p.address.to_string(),"status":*f.status.lock().unwrap(),"ready":f.interactive(),"finished":p.finished(),"frames":f.presented.load(Acquire),"audio":f.played.load(Acquire),"decoder":f.decoder_name(),"muted":f.muted.load(Acquire),"appId":f.launched_app.load(Acquire),"app":f.app_title.get(),"width":f.settings.width,"height":f.settings.height,"overlay":f.settings.overlay,"fps":f.settings.fps,"vsync":f.settings.vsync,"framePacing":f.settings.frame_pacing,"pacedFrames":f.paced_frames.load(Acquire),"compositorFlushes":f.compositor_flushes.load(Acquire),"recoveries":recoveries,"qualityWarning":warning,"stretch":f.settings.fit=="stretch","fit":f.settings.fit,"retry":s.retry.is_some(),"clipboardUnsupported":f.clipboard_unsupported.load(Acquire),"hdr":f.hdr()&&!f.hdr_host_off.load(Acquire),"hdrPeak":f.peak_nits(),"hdrUnsupported":f.hdr_unsupported.load(Acquire),"touchSupported":(f.host_features.load(Acquire) & ml::touchpad::HOST_PEN_TOUCH) != 0})
 }).collect();
        let releasing = self.releasing();
        let gamepads: Vec<V> = self
            .pads
            .as_ref()
            .map(|p| {
                p.list()
                    .into_iter()
                    .map(|g| {
                        let bindings = ml::mappings::Mapping::parse(&g.mapping)
                            .map(|m| json!(m.bindings))
                            .unwrap_or_else(|_| json!({}));
                        json!({
                            "id": g.id,
                            "guid": g.guid,
                            "name": g.name,
                            "kind": g.kind,
                            "mapped": g.mapped,
                            "mapping": g.mapping,
                            "bindings": bindings,
                            "custom": g.custom,
                            "battery": g.battery,
                            "slot": g.slot
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let cap = self
            .pads
            .as_ref()
            .map(|p| p.capture_state())
            .unwrap_or_default();
        let mapping_capture = json!({
            "status": cap.status,
            "id": cap.id,
            "control": cap.control,
            "token": cap.token,
            "error": cap.error
        });
        Ok(
            json!({"hardwareProbe":self.probe_state,"rawMouse":self.mouse.is_some(),"rawMouseEvents":self.mouse.as_ref().map_or(0, |m| m.count()),"systemCapture":self.system.is_some(),"backgroundController":self.background_controller,"gamepads":gamepads,"mappingCapture":mapping_capture,"transfer":self.transfer_state,"release":self.last_release,"releasing":releasing,"selected":self.selected,"active":self.active,"pair":self.pair,"sessions":sessions,"mode":self.mode,"keepAwake":awake,"clipboardFailures":self.clipboard.as_ref().map_or(0, |c| c.failures())}),
        )
    }
    fn event(&mut self, id: &str, r: &V) -> R<()> {
        let s = self.sessions.get(id).ok_or("No session")?;
        if self.active != id || !s.p.surface.interactive() || self.background {
            return Err("Input inactive".into());
        }
        if r["generation"] != s.p.generation {
            return Err("Stale session".into());
        }
        if self.mouse.as_ref().is_some_and(|m| !m.valid()) {
            self.release();
            return Err("Relative input lost focus".into());
        }
        if self.mouse.is_some() && matches!(r["kind"].as_str(),Some("position" | "relative")) {
            return Err("Native relative motion active".into());
        }
        let down = || r["down"].as_bool().ok_or("Missing down");
        let xy = || -> R<_> { Ok((number(r, "x")?, number(r, "y")?)) };
        let opt = &s.p.surface.settings;
        let ev = match string(r, "kind")? {
            "touch" => {
                let finger = r["finger"]
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or("Invalid contact")?;
                let phase = string(r, "phase")?;
                let host_touch =
                    (s.p.surface.host_features.load(Acquire) & ml::touchpad::HOST_PEN_TOUCH) != 0;
                if self.doc["touchTrackpad"] != true && host_touch {
                    let event = match phase {
                        "begin" => ml::touchpad::TOUCH_EVENT_DOWN,
                        "move" => ml::touchpad::TOUCH_EVENT_MOVE,
                        "end" => ml::touchpad::TOUCH_EVENT_UP,
                        "cancel" => ml::touchpad::TOUCH_EVENT_CANCEL,
                        _ => return Err("Invalid touch phase".into()),
                    };
                    let f32_field = |k: &str| r[k].as_f64().map(|v| v as f32);
                    let (nx, ny) = match (f32_field("nx"), f32_field("ny")) {
                        (Some(x), Some(y)) => (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)),
                        _ => {
                            let (x, y) = xy()?;
                            let w = number(r, "width").unwrap_or(1).max(1) as f32;
                            let h = number(r, "height").unwrap_or(1).max(1) as f32;
                            ((x as f32 / w).clamp(0.0, 1.0), (y as f32 / h).clamp(0.0, 1.0))
                        }
                    };
                    let pressure = f32_field("pressure").unwrap_or(0.0).clamp(0.0, 1.0);
                    let major = f32_field("major").unwrap_or(0.0).clamp(0.0, 1.0);
                    let minor = f32_field("minor").unwrap_or(0.0).clamp(0.0, 1.0);
                    let rotation = r["rotation"]
                        .as_u64()
                        .and_then(|v| u16::try_from(v).ok())
                        .filter(|v| *v <= 360)
                        .unwrap_or(ml::touchpad::TOUCH_ROT_UNKNOWN);
                    Input::Touch(ml::touchpad::TouchPoint {
                        event,
                        pointer_id: finger,
                        x: nx,
                        y: ny,
                        pressure,
                        major,
                        minor,
                        rotation,
                    })
                } else {
                    match phase {
                        "begin" => {
                            let (x, y) = xy()?;
                            self.touch.begin(finger, (x.into(), y.into()));
                            return Ok(());
                        }
                        "move" => {
                            let (x, y) = xy()?;
                            let Some(event) = self.touch.motion(
                                finger,
                                (x.into(), y.into()),
                                (number(r, "width")?.into(), number(r, "height")?.into()),
                            ) else {
                                return Ok(());
                            };
                            event
                        }
                        "end" => {
                            if let Some(b) = self.touch.end(finger) {
                                let mut q = s.p.surface.input.lock().unwrap();
                                q.push_back(Input::Button(b, true));
                                q.push_back(Input::Button(b, false));
                            }
                            return Ok(());
                        }
                        "cancel" => {
                            self.touch.cancel(finger);
                            return Ok(());
                        }
                        _ => return Err("Invalid touch phase".into()),
                    }
                }
            }
            "position" => {
                let (x, y) = xy()?;
                if x < 0 || y < 0 {
                    return Err("Outside video".into());
                }
                Input::Position(
                    ((x as i32 * 1279 + 16383) / 32767) as i16,
                    ((y as i32 * 719 + 16383) / 32767) as i16,
                )
            }
            "relative" => {
                let (x, y) = xy()?;
                Input::Relative(x, y)
            }
            "key" => {
                let k = number(r, "code")?;
                if !(1..=255).contains(&k) {
                    return Err("Invalid VK".into());
                }
                let down = down()?;
                if self.clipboard.as_ref().is_some_and(|c| c.key(k as u16, down)) {
                    return Ok(());
                }
                Input::Key(k as u16, down)
            }
            "button" => {
                let mut k = number(r, "code")?;
                if !(1..=5).contains(&k) {
                    return Err("Invalid button".into());
                }
                if opt.swap_buttons && matches!(k, 1 | 3) {
                    k = 4 - k
                }
                Input::Button(k as u8, down()?)
            }
            "wheel" => {
                let d = number(r, "delta")?;
                Input::Wheel(
                    if opt.reverse_scroll {
                        d.saturating_neg()
                    } else {
                        d
                    },
                    r["horizontal"] == true,
                )
            }
            _ => return Err("Unsupported input".into()),
        };
        let mut q = s.p.surface.input.lock().unwrap();
        if q.len() >= 512 {
            drop(q);
            self.release();
            return Err("Input overflow, released".into());
        }
        q.push_back(ev);
        Ok(())
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        self.awake.set(false);
        self.release();
        for s in self.sessions.values() {
            s.p.stop()
        }
    }
}

fn has_web(doc: &V) -> bool {
    std::iter::once(doc)
        .chain(doc["presets"].as_array().into_iter().flatten())
        .any(|v| {
            v["panes"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|p| ml::kind(p) == "web")
        })
}
fn resolve_entered_address(host: &str, default_port: u16) -> Result<std::net::SocketAddr, String> {
    use std::net::ToSocketAddrs;
    if let Ok(addr) = parse_address(host, default_port) {
        return Ok(addr);
    }
    let value = host.trim();
    let (name, port) = match value.rsplit_once(':') {
        Some((name, port)) => (name, port.parse::<u16>().map_err(|_| "Invalid host port")?),
        None => (value, default_port),
    };
    if port == 0
        || name.is_empty()
        || name.len() > 253
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return Err("Enter a host name or IP address and an optional port".into());
    }
    let mut addresses = (name, port)
        .to_socket_addrs()
        .map_err(|e| format!("Could not resolve host name: {e}"))?
        .filter(|a| !a.ip().is_multicast() && !a.ip().is_unspecified())
        .collect::<Vec<_>>();
    addresses.sort_by_key(|a| a.is_ipv6());
    addresses
        .first()
        .copied()
        .ok_or_else(|| "Host name has no usable address".into())
}
fn parse_address(host: &str, default_port: u16) -> Result<std::net::SocketAddr, String> {
    let address: std::net::SocketAddr = host
        .trim()
        .parse()
        .or_else(|_| {
            host.trim()
                .parse::<std::net::IpAddr>()
                .map(|ip| std::net::SocketAddr::new(ip, default_port))
        })
        .map_err(|_| "Expected IP or IP:port")?;
    if address.port() == 0 || address.ip().is_unspecified() || address.ip().is_multicast() {
        return Err("Enter a host IP and a nonzero port".into());
    }
    Ok(address)
}
fn dispatch(r: V) -> R<V> {
    let op = string(&r, "op")?;
    if op == "resolve" {
        let a = resolve_entered_address(string(&r, "address")?, 47989)?;
        return Ok(json!({"address":a.to_string()}));
    }
    if op == "scan" || op == "ready" {
        let (timeout, retries, delay) = {
            let g = ENGINE.lock().map_err(|_| "Engine unavailable")?;
            let doc = &g.as_ref().ok_or("Initialize first")?.doc;
            (
                Duration::from_millis(
                    doc["discoveryTimeoutMs"]
                        .as_u64()
                        .unwrap_or(2000)
                        .clamp(200, 30000),
                ),
                doc["discoveryRetries"].as_u64().unwrap_or(10).min(30) as u32,
                Duration::from_millis(doc["discoveryRetryMs"].as_u64().unwrap_or(5000).min(60000)),
            )
        };
        if op == "ready" {
            ml::discovery::probe_ready(addr(string(&r, "address")?)?, timeout, delay)?;
            return Ok(json!({"ready":true}));
        }
        let hosts: Vec<_> = ml::discovery::discover(timeout, retries, r["loopbackOnly"] == true)?
            .into_iter()
            .map(|(name, a)| json!({"name":name,"address":a.to_string()}))
            .collect();
        return Ok(json!({"hosts":hosts}));
    }
    let mut g = ENGINE.lock().map_err(|_| "Engine unavailable")?;
    if op == "shutdown" {
        let old = g.take();
        drop(g);
        drop(old);
        return Ok(json!({}));
    }
    if op == "init" {
        if g.is_some() {
            return Err("Already initialized".into());
        }
        let profile = PathBuf::from(string(&r, "profile")?);
        let identity = PathBuf::from(string(&r, "identity")?);
        let mode = string(&r, "mode")?;
        if !matches!(mode, "default" | "direct") {
            return Err("Invalid mode".into());
        }
        let web = mode == "default"
            && ml::web_profile::sibling(&profile)?
                .try_exists()
                .map_err(|x| x.to_string())?;
        let mut doc = if web {
            ml::web_profile::load(&profile)?
        } else if profile.try_exists().map_err(|e| e.to_string())? {
            ml::load(&profile)?
        } else {
            ml::fresh()
        };
        if let Some(parent) = profile.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?
        }
        if mode == "direct" && has_web(&doc) {
            return Err("Web panes unavailable in direct mode".into());
        }
        ml::localized::repair_localized_settings(&mut doc);
        let mut e = Engine::default();
        e.mode = mode.into();
        e.web = web;
        e.transfer_state = json!({"status":"idle","message":"","id":""});
        e.profile = profile;
        e.identity = identity;
        e.pair = json!({"address":"","status":"idle","error":""});
        e.set(doc.clone());
        *g = Some(e);
        return Ok(json!({"doc":doc}));
    }
    let e = g.as_mut().ok_or("Initialize first")?;
    let id = r["id"].as_str().unwrap_or("");
    let address = || addr(string(&r, "address")?);
    let app_id = || {
        r["appId"]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| *n > 0)
            .ok_or("Invalid app ID")
    };
    match op {
        "state" => return e.tick(),
        "display" => {
            let window = r["hwnd"].as_u64().ok_or("Missing window")?;
            let d = ml::platform::display_hdr(window as usize);
            return Ok(d.map_or(json!({"hdr":false}), |d| json!({"hdr":d.hdr,"white":d.white,"peak":d.peak})));
        }
        "hdrOutput" => {
            ml::hdr::OUTPUT.store(r["on"] == true, std::sync::atomic::Ordering::Release);
            return Ok(json!({}));
        }
        "presented" => {
            // The Qt swap is shared. Flush once, even for several synced panes.
            let frames = r["frames"].as_array().ok_or("Missing frames")?;
            let visible = ml::leaves(&e.doc["layout"]);
            let surfaces: Vec<_> = e.sessions.iter().filter_map(|(id, session)| {
                let player = &session.p;
                let f = &player.surface;
                (f.settings.vsync && f.interactive() && visible.contains(id)
                    && frame_matches(frames, id, player.generation)).then(|| f.clone())
            }).collect();
            // Do not hold the engine mutex while waiting for the compositor.
            drop(g);
            let n = flush_presented(&surfaces, ml::platform::flush_compositor)?;
            return Ok(json!({"flushed":n}));
        }
        "panels" => {
            if let Some(v) = r.get("values") {
                ml::preferences::save_panels(
                    &e.profile,
                    serde_json::from_value(v.clone()).map_err(|_| "Expected two booleans")?,
                )?
            }
            return Ok(json!({"values":ml::preferences::read_panels(&e.profile)}));
        }
        "import" => {
            let path = PathBuf::from(string(&r, "path")?);
            let dest = PathBuf::from(string(&r, "dest")?);
            let doc =
                ml::import_with_hosts(&path, &dest, r["hosts"].as_str().map(std::path::Path::new))?;
            return Ok(json!({"doc":doc}));
        }
        "export" => {
            let path = PathBuf::from(string(&r, "path")?);
            if r["legacy"] == true {
                ml::web_profile::export_legacy_copy(&e.doc, &path)?
            } else {
                ml::export_workspace(&path, &e.doc, e.web || has_web(&e.doc))?
            }
        }
        "wake" => {
            let _ = address()?;
            let mac = hex::decode(string(&r, "mac")?.trim().replace([':', '-'], ""))
                .map_err(|_| "Invalid MAC")?;
            if mac.len() != 6 || mac[0] & 1 != 0 || mac.iter().all(|b| *b == 0) {
                return Err("Expected unicast MAC".into());
            }
            let socket = std::net::UdpSocket::bind("0.0.0.0:0").map_err(|x| x.to_string())?;
            socket.set_broadcast(true).map_err(|x| x.to_string())?;
            let mut packet = vec![255; 6];
            packet.extend(mac.repeat(16));
            socket
                .send_to(&packet, "255.255.255.255:9")
                .map_err(|x| x.to_string())?;
            return Ok(json!({"sent":true}));
        }
        "cancelTransfer" => {
            if string(&r,"jobId")? != e.transfer_state["jobId"] {
                return Err("Transfer changed".into());
            }
            e.transfer.as_ref().ok_or("No transfer")?.cancel()
        }
        "transferText" => {
            let key = string(&r,"jobId")?;
            return Ok(json!({"text":e.inbox.get(key).ok_or("No received text")?}));
        }
        "deleteTransferText" => {
            e.inbox.remove(string(&r,"jobId")?);
        }
        "transfer" => {
            use transfer::Operation::*;
            let key = string(&r,"jobId")?;
            if e.transfer.is_some() || e.inbox.contains_key(key) || r["confirmed"] != true {
                return Err("Confirm a new transfer, one at a time".into());
            }
            // Sharing is independent of the keyboard, audio policy and selection.
            let s = e.sessions.get(id).ok_or("Missing session")?;
            if r["generation"] != s.p.generation || !s.p.surface.interactive() {
                return Err("Session changed".into());
            }
            let endpoint =
                s.p.surface
                    .endpoint
                    .lock()
                    .unwrap()
                    .clone()
                    .ok_or("No authenticated transfer endpoint")?;
            let path = || string(&r, "path").map(PathBuf::from);
            let remote_name = || {
                r["remote"]
                    .as_str()
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned)
            };
            let action = match string(&r, "action")? {
                "send" => Send(path()?, remote_name()),
                "forward" => Forward(path()?, string(&r,"remote")?.into(), string(&r,"verified")?.into()),
                "receive" => Receive(path()?, string(&r, "remote")?.into()),
                "moveTo" => MoveToHost(path()?, remote_name()),
                "moveFrom" => MoveFromHost(path()?, string(&r, "remote")?.into()),
                "sendText" => {
                    let text = string(&r, "text")?;
                    if text.len() > 65536 || text.contains(char::from(0)) {
                        return Err("Invalid text".into());
                    }
                    SendText(text.into())
                }
                "receiveText" => ReceiveText(0),
                _ => return Err("Unknown transfer".into()),
            };
            let job = transfer::Job::start(
                id.into(),
                s.p.surface.clone(),
                endpoint,
                action,
                &s.p.address.to_string(),
            );
            e.transfer_state = json!({"jobId":key,"id":id,"status":"running","message":job.description,"generation":s.p.generation});
            e.transfer = Some(job)
        }
        "apply" | "save" | "saveAs" | "edit" | "template" | "preset" | "restore" | "balance" | "swap"
        | "independent" | "resize" => {
            let mut doc = if matches!(op, "apply" | "save" | "saveAs") {
                r["doc"].clone()
            } else {
                e.doc.clone()
            };
            let focus = match op {
                "template" => Some(ml::apply_template(
                    &mut doc,
                    id,
                    number(&r, "count")? as usize,
                )?),
                "edit" => Some(ml::edit(
                    &mut doc,
                    id,
                    string(&r, "command")?.chars().next().unwrap(),
                )?),
                "preset" => Some(ml::load_named_preset(
                    &mut doc,
                    id,
                    string(&r, "presetId")?,
                )?),
                "restore" => {
                    ml::restore_hidden(&mut doc, id, string(&r, "other")?)?;
                    Some(string(&r, "other")?.to_owned())
                }
                "independent" => {
                    ml::independent_four(&mut doc, id, r["rows"] == true)?;
                    None
                }
                "resize" => {
                    let path: Vec<usize> =
                        serde_json::from_value(r["path"].clone()).map_err(|_| "Invalid path")?;
                    let mut node = &doc["layout"];
                    for &k in &path {
                        node = &node["children"][k];
                    }
                    let i = number(&r, "index")? as usize;
                    if i < 1 || node["children"].as_array().is_none_or(|c| i >= c.len()) {
                        return Err("Invalid divider".into());
                    }
                    ml::resize(
                        &mut doc["layout"],
                        &path,
                        i,
                        number(&r, "a")?.into(),
                        number(&r, "b")?.into(),
                        number(&r, "delta")?.into(),
                    );
                    None
                }
                "balance" => {
                    ml::balance(&mut doc["layout"]);
                    None
                }
                "swap" => {
                    ml::swap(&mut doc["layout"], id, string(&r, "other")?);
                    None
                }
                _ => None,
            };
            if let Some(f) = focus {
                doc["activePane"] = json!(f)
            }
            ml::validate(&doc)?;
            let mixed = has_web(&doc);
            if mixed {
                if e.mode == "direct" {
                    return Err("Web panes unavailable in direct mode".into());
                }
                ml::web_profile::validate_targets(&doc)?;
            }
            let mut destination = None;
            if op == "saveAs" {
                let path = PathBuf::from(string(&r, "path")?);
                if !path.is_absolute() {
                    return Err("Choose an absolute workspace path".into());
                }
                let web = e.web || mixed;
                let actual = if web { ml::web_profile::sibling(&path)? } else { path.clone() };
                // Only commit the new save location after the no-clobber write.
                ml::export_workspace(&path, &doc, web)?;
                e.profile = path;
                e.web = web;
                destination = Some(actual);
            } else if op == "save" {
                if e.web {
                    ml::web_profile::save(&e.profile, &doc)?;
                } else if mixed {
                    ml::web_profile::promote(&e.profile, &doc)?;
                    e.web = true;
                } else {
                    ml::save(&e.profile, &doc)?
                }
            }
            if doc["layout"] != e.doc["layout"] || op == "preset" {
                e.release()
            }
            let restarts = e.set(doc.clone());
            if let Some(actual) = destination {
                return Ok(json!({"doc":doc,"restarts":restarts,"path":e.profile,"actualPath":actual}));
            }
            return Ok(json!({"doc":doc,"restarts":restarts}));
        }
        "select" => {
            if !ml::leaves(&e.doc["layout"]).iter().any(|p| p == id) {
                return Err("Unknown pane".into());
            }
            if id != e.selected && !e.background_controller.is_empty() {
                e.release()
            }
            e.selected = id.into();
            e.doc["activePane"] = json!(id);
            e.audio()
        }
        "connect" | "reconnect" => e.connect(id, op == "reconnect")?,
        "disconnect" | "quit" => {
            let s = e.sessions.get(id).ok_or("No session")?;
            if op == "quit" || e.doc["quitAppAfter"] == true {
                let can_quit = s.p.surface.launched_app.load(Acquire) != 0
                    && !s.p.finished()
                    && !e
                        .sessions
                        .iter()
                        .any(|(i, p)| i != id && p.p.address == s.p.address && !p.p.finished());
                if can_quit {
                    s.p.surface
                        .quit_requested
                        .store(true, std::sync::atomic::Ordering::Release)
                } else if op == "quit" {
                    return Err("No exclusive running app".into());
                }
            }
            e.stop(id)
        }
        "activate" => {
            if !e.releasing().is_empty() {
                return Err("Input release pending".into());
            }
            if !e.active.is_empty() {
                return Err("Release active input first".into());
            }
            if id != e.selected || e.background {
                return Err("Select a foreground pane first".into());
            }
            let s = e.sessions.get(id).ok_or("No session")?;
            if r["generation"] != s.p.generation {
                return Err("Stale session".into());
            }
            if !s.p.surface.interactive() || s.p.surface.presented.load(Acquire) == 0 {
                return Err("Stream not ready".into());
            }
            let relative = e.doc["absoluteMouseMode"] == false;
            if relative && r.get("hwnd").is_none() {
                return Err("Relative mouse requires a foreground Qt window".into());
            }
            if let Some(raw) = r.get("hwnd") {
                let hwnd = raw.as_u64().filter(|n| *n > 0).ok_or("Invalid Qt HWND")? as usize;
                let mouse = if relative {
                    Some(qt_mouse::Capture::start(hwnd, &s.p.surface)?)
                } else { None };
                e.system = qt_system_keys::Capture::start(
                    hwnd,
                    e.doc["systemKeys"].as_str().unwrap_or("remote"),
                    r["fullscreen"] == true,
                    &s.p.surface,
                )?;
                e.mouse = mouse;
            }
            e.active = id.into();
            e.enter_clipboard();
            return Ok(
                json!({"rawMouse":e.mouse.is_some(),"systemCapture":e.system.is_some(),"active":id,"generation":e.sessions[id].p.generation,"address":e.sessions[id].p.address.to_string()}),
            );
        }
        "release" => {
            e.release();
            return Ok(json!({"active":""}));
        }
        "focus" => {
            let background = !r["focused"].as_bool().ok_or("Missing focused")?;
            if background != e.background {
                let allow = background
                    && e.doc["backgroundGamepad"] == true
                    && e.active == e.selected
                    && e.sessions.get(&e.active).is_some_and(|s| {
                        s.p.surface.interactive() && s.p.surface.settings.controller
                    });
                let previous = e.active.clone();
                e.release();
                if allow {
                    e.background_controller = previous;
                }
                e.background = background;
                e.audio()
            }
            return e.tick();
        }
        "input" => e.event(id, &r)?,
        "gamepad" => {
            if !e.releasing().is_empty() {
                return Ok(json!({"forwarding":false}));
            }
            let id = if e.background {
                &e.background_controller
            } else {
                &e.active
            };
            let target = e
                .sessions
                .get(id)
                .filter(|s| s.p.surface.interactive() && s.p.surface.settings.controller)
                .map(|s| &s.p.surface);
            if let Some(pads) = &e.pads {
                let options = ml::gamepad::Options {
                    force: e.doc["forceGamepad"] == true,
                    swap: e.doc["swapGamepadButtons"] == true,
                    mouse: !e.background && e.doc["gamepadMouse"] == true,
                };
                pads.aim(target, options);
            }
            return Ok(json!({"forwarding":target.is_some()}));
        }
        "gamepadCaptureStart" => {
            let pad_id = r["id"]
                .as_u64()
                .and_then(|v| u32::try_from(v).ok())
                .ok_or("Missing gamepad id")?;
            let control = string(&r, "control")?.to_string();
            if !ml::mappings::is_known_control(&control) {
                return Err("Unknown gamepad control".into());
            }
            e.release();
            if e.pads.is_none() {
                e.pads = Some(ml::pads::Hub::start_with_mappings(
                    ml::mappings::doc_mappings(&e.doc),
                ));
            }
            if let Some(pads) = &e.pads {
                pads.start_capture(pad_id, control);
            }
            return Ok(json!({"started": true}));
        }
        "gamepadCaptureCancel" => {
            if let Some(pads) = &e.pads {
                pads.cancel_capture();
            }
            return Ok(json!({"cancelled": true}));
        }
        "gamepadMappingFormat" => {
            let guid = string(&r, "guid")?.trim().to_ascii_lowercase();
            if !ml::mappings::valid_guid(&guid) {
                return Err("Invalid gamepad GUID".into());
            }
            let name = ml::mappings::sanitize_name(r["name"].as_str().unwrap_or("Gamepad"));
            let obj = r["bindings"]
                .as_object()
                .ok_or("Missing bindings object")?;
            let mut bindings = std::collections::BTreeMap::new();
            for (k, v) in obj {
                let Some(tok) = v.as_str().map(str::trim).filter(|s| !s.is_empty()) else {
                    continue;
                };
                if !ml::mappings::is_known_control(k) || !ml::mappings::valid_token(tok) {
                    return Err(format!("Invalid binding {k}:{tok}"));
                }
                bindings.insert(k.clone(), tok.to_string());
            }
            if bindings.is_empty() {
                return Err("At least one button or axis binding is required".into());
            }
            let m = ml::mappings::Mapping {
                guid: guid.clone(),
                name,
                bindings,
                extra: vec![],
                platform: ml::mappings::PLATFORM,
            };
            return Ok(json!({"guid": guid, "mapping": m.to_sdl_string()}));
        }
        "gamepadMappingParse" => {
            let text = string(&r, "text")?;
            let parsed = ml::mappings::parse_database(text)?;
            return Ok(json!({"mappings": parsed, "count": parsed.len()}));
        }
        "gamepadMappingImportFile" => {
            let path = PathBuf::from(string(&r, "path")?.trim());
            let meta = std::fs::metadata(&path).map_err(|e| e.to_string())?;
            if meta.len() > 4 * 1024 * 1024 {
                return Err("Mapping file exceeds 4 MiB limit".into());
            }
            let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let parsed = ml::mappings::parse_database(&text)?;
            return Ok(json!({"mappings": parsed, "count": parsed.len()}));
        }
        "gamepadMappingExportFile" => {
            let path = PathBuf::from(string(&r, "path")?.trim());
            if path.as_os_str().is_empty() {
                return Err("Enter a file path to export".into());
            }
            let obj = r["mappings"]
                .as_object()
                .ok_or("Missing mappings to export")?;
            let mut map = std::collections::BTreeMap::new();
            for (k, v) in obj {
                let line = v.as_str().ok_or("Invalid mapping entry")?;
                let parsed = ml::mappings::Mapping::parse(line)?;
                map.insert(k.to_ascii_lowercase(), parsed.to_sdl_string());
            }
            if map.is_empty() {
                return Err("No mappings to export".into());
            }
            if let Some(parent) = path.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let out = ml::mappings::format_database(&map);
            std::fs::write(&path, out).map_err(|e| e.to_string())?;
            return Ok(json!({"count": map.len()}));
        }
        "mute" => {
            if !e.sessions.contains_key(id) {
                return Err("No session".into());
            }
            if r["muted"].as_bool().ok_or("Missing muted")? {
                e.muted.insert(id.into());
            } else {
                e.muted.remove(id);
            }
            e.audio()
        }
        "pair" => {
            if e.job.is_some() {
                return Err("Pairing in progress".into());
            }
            let a = address()?;
            let pin = match r["pin"].as_str() {
                Some(pin) if pin.len() == 4 && pin.bytes().all(|b| b.is_ascii_digit()) => pin.into(),
                Some(_) => return Err("The PIN needs four digits".into()),
                None => control::fresh_pin().map_err(|x| x.to_string())?,
            };
            e.job = Some(control::PairJob::start(a, e.identity.clone(), pin.clone()));
            e.pair = json!({"address":a.to_string(),"status":"pending","error":""});
            return Ok(json!({"pin":pin}));
        }
        "cancelPair" => {
            e.job = None;
            e.pair = json!({"address":"","status":"idle","error":""})
        }
        "forget" => {
            let a = address()?;
            if e.job.is_some()
                || e.sessions
                    .values()
                    .any(|s| s.p.address == a && !s.p.finished())
            {
                return Err("Disconnect and finish pairing first".into());
            }
            control::forget_trust(&e.identity, a).map_err(|x| x.to_string())?
        }
        "paired" => {
            return Ok(json!({"paired":control::has_saved_pairing(&e.identity,address()?)}));
        }
        "apps" | "quitApp" | "probe" | "cover" => {
            let dir = e.identity.clone();
            let a = address()?;
            drop(g);
            let err = |x: Box<dyn std::error::Error>| x.to_string();
            return match op {
                "probe" => Ok(
                    json!({"details":control::host_details(a,&dir).map_err(err)?,"paired":control::has_saved_pairing(&dir,a)}),
                ),
                "apps" => {
                    let result = control::applications(a, &dir).and_then(|apps| {
                        let current = control::current_application(a, &dir)?;
                        let apps: Vec<_> = apps.into_iter()
                            .map(|(id, name)| json!({"id":id,"name":name})).collect();
                        Ok(json!({"apps":apps,"current":current}))
                    });
                    Ok(result.unwrap_or_else(app_failure))
                }
                "cover" => Ok(
                    json!({"path":control::application_cover(a,&dir,app_id()?,r["offline"]==true).map_err(err)?}),
                ),
                _ => {
                    Ok(control::quit_selected_application(a, &dir, app_id()?)
                        .map(|_| json!({})).unwrap_or_else(app_failure))
                }
            };
        }
        "shortcut" => {
            let (key, mods) = ml::shortcut(string(&r, "text")?).ok_or("Invalid shortcut")?;
            return Ok(json!({"key":key,"mods":mods}));
        }
        "options" => {
            return Ok(
                json!({"numeric":[["discoveryTimeoutMs",2000,200,30000],["discoveryRetries",10,0,30],["discoveryRetryMs",5000,0,60000],["processStopTimeoutMs",5000,100,60000]],"options":ml::preferences::OPTIONS,"behavior":(1..=28).map(|i|{let(k,v)=ml::preferences::behavior_choice(i);json!([k,ml::preferences::BEHAVIOR[i-1],v])}).collect::<Vec<_>>()}),
            );
        }
        _ => return Err(format!("Unsupported operation {op}")),
    }
    Ok(json!({}))
}
fn app_failure(error: Box<dyn std::error::Error>) -> V {
    json!({"ok":false,"error":error.to_string(),"errorCode":control::application_error_code(&*error)})
}
/// Safety: caller owns a NUL-terminated UTF-8 string for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_call(ptr: *const c_char) -> *const c_char {
    let result = std::panic::catch_unwind(|| -> R<V> {
        if ptr.is_null() {
            return Err("Null request".into());
        }
        let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
        dispatch(serde_json::from_slice(bytes).map_err(|x| x.to_string())?)
    })
    .unwrap_or_else(|_| Err("Engine failure".into()));
    let reply = match result {
        Ok(mut v) => {
            if v.get("errorCode").is_none() { v["ok"] = json!(true); }
            v
        }
        Err(err) => json!({"ok":false,"error":err}),
    };
    REPLY.with(|cell| {
        let mut out = cell.borrow_mut();
        *out = CString::new(reply.to_string()).unwrap();
        out.as_ptr()
    })
}
/// Safety: scalar pointers must be writable, dst must hold capacity bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_frame(
    slot: u32,
    seq: *mut u64,
    w: *mut u32,
    h: *mut u32,
    dst: *mut u8,
    capacity: usize,
) -> i32 {
    if seq.is_null() || w.is_null() || h.is_null() {
        return -2;
    }
    std::panic::catch_unwind(|| {
        let surface = {
            let Ok(g) = ENGINE.lock() else { return -2 };
            let Some(s) = g
                .as_ref()
                .and_then(|e| e.sessions.values().find(|s| s.slot == slot))
            else {
                return 0;
            };
            s.p.surface.clone()
        };
        // 2: words from `hdr::pack_yuv10` instead of BGRA.
        let (picture, n, kind) = {
            let p = surface.picture.lock().unwrap();
            let n = surface.presented.load(Acquire);
            if n == unsafe { *seq } {
                return 0;
            }
            let Some(pic) = p.as_ref() else { return 0 };
            (pic.clone(), n, if surface.picture_pq.load(Acquire) { 2 } else { 1 })
        };
        unsafe {
            *w = surface.settings.width as u32;
            *h = surface.settings.height as u32;
            if dst.is_null() || capacity < picture.len() {
                return -1;
            }
            std::ptr::copy_nonoverlapping(picture.as_ptr(), dst, picture.len());
            *seq = n;
        }
        kind
    })
    .unwrap_or(-2)
}

fn recent_recovery(count:u64, age:Option<Duration>) -> bool {
    count > 0 && age.is_some_and(|elapsed| elapsed < Duration::from_secs(3))
}
fn probe_value(status:&str, message:&str) -> V {
    json!({"status":status,"message":message,"warning":matches!(status,"failed"|"error"|"timeout")})
}
#[test]
fn warning_boundaries() {
    assert!(recent_recovery(1,Some(Duration::from_millis(2999))));
    assert!(!recent_recovery(1,Some(Duration::from_secs(3))));
    assert!(!recent_recovery(0,Some(Duration::ZERO)));
    assert!(!recent_recovery(1,None));
    for status in ["verified","cancelled","disabled","checking"] {
        assert_eq!(probe_value(status,"")["warning"],false);
    }
    for status in ["failed","error","timeout"] {
        assert_eq!(probe_value(status,"")["warning"],true);
    }
}

fn frame_matches(frames: &[V], id: &str, generation: u64) -> bool {
    frames.iter().any(|f| f["id"] == id && f["generation"] == generation)
}

fn flush_presented(surfaces: &[Arc<ml::playback::Surface>], sync: impl FnOnce() -> i32) -> R<usize> {
    if surfaces.is_empty() {
        return Ok(0);
    }
    let hr = sync();
    if hr < 0 {
        return Err(format!("Desktop compositor sync failed (0x{hr:08X})"));
    }
    for surface in surfaces {
        surface.compositor_flushes.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    Ok(surfaces.len())
}

#[test]
fn compositor_checks_generation_and_counts_only_completed_swaps() {
    let frames = [json!({"id":"A","generation":3})];
    assert!(frame_matches(&frames, "A", 3));
    assert!(!frame_matches(&frames, "A", 2));
    assert!(!frame_matches(&frames, "B", 3));
    assert_eq!(flush_presented(&[], || panic!("unexpected flush")), Ok(0));
    let surfaces = [Arc::new(ml::playback::Surface::default()), Arc::default()];
    assert!(flush_presented(&surfaces, || -1).is_err());
    assert_eq!(flush_presented(&surfaces, || 0), Ok(2));
    assert!(surfaces.iter().all(|s| s.compositor_flushes.load(Acquire) == 1));
}
