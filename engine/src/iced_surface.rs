// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use super::*;
use serde_json::json;
use std::{
    io::{BufRead, Write},
    sync::mpsc,
    time::{Duration, Instant},
};

/// The Iced parent owns the two anonymous pipes and the window hosting this surface.
pub struct Surface {
    requests: mpsc::Receiver<Value>,
    last: Value,
    clips: Option<Vec<(i32, i32, i32, i32)>>,
    last_update: Instant,
}
impl Surface {
    pub fn new() -> Self {
        let (tx, requests) = mpsc::sync_channel(32);
        std::thread::spawn(move || {
            let stdin = std::io::stdin();
            for line in stdin.lock().lines().map_while(std::result::Result::ok) {
                if line.len() > 1_048_576 {
                    continue;
                }
                if let Ok(value) = serde_json::from_str(&line)
                    && tx.send(value).is_err()
                {
                    break;
                }
            }
        });
        Self {
            requests,
            last: Value::Null,
            clips: None,
            last_update: Instant::now() - Duration::from_secs(1),
        }
    }
    fn request(h: HWND, request: &Value) -> Result<(), String> {
        match request["action"].as_str().unwrap_or("") {
            "studioKey" => {
                let key=request["key"].as_u64().unwrap_or_default();
                if !matches!(key,9|13|27|37|39|113|114|191) {return Err("Unknown studio action".into())}
                if APP.with_borrow(|s|s.as_ref().is_some_and(|a|a.studio.enabled&&a.capture_input.is_none()&&!a.ime)){
                    let m=MSG{hwnd:h,message:WM_KEYDOWN,wParam:key as usize,lParam:if request["back"]==true{1|(1<<25)}else{1},..Default::default()};
                    studio::message(h,&m);
                }
                Ok(())
            }
            "captureInput" => {
                let current = APP.with_borrow(|s| s.as_ref().is_some_and(|a| {
                    (!a.studio.enabled || matches!(a.studio.page,studio::Page::Wall|studio::Page::Preview)) && request["pane"] == a.active && a.streams.get(&a.active).is_some_and(|p| {
                        p.surface.interactive() && Some(p.generation) == request["generation"].as_u64()
                    })
                }));
                if !current {
                    return Err("Select the connected pane again.".into());
                }
                unsafe {SetFocus(h);}
                APP.with_borrow_mut(|s| start_remote_input(h, s.as_mut().unwrap()))
            }
            "cancelPending" => APP.with_borrow_mut(|s| {
                let a = s.as_mut().unwrap();
                let pane = request["pane"].as_str().ok_or("Missing pane")?;
                let current = a.streams.get(pane).is_some_and(|p| !p.finished() && !p.surface.interactive() && request["generation"].as_u64()==Some(p.generation));
                if pane != a.active || !current { return Err("Connection is no longer pending.".into()); }
                disconnect_stream(a,pane);
                a.msg="Pending connection cancelled.".into();
                Ok(())
            }),
            "host" => {
                let raw = request["host"].as_str().ok_or("Missing host")?.trim();
                let id = request["id"].as_u64().ok_or("Missing host action")? as usize;
                let addr = if id == 5222 {
                    resolve_entered_address(raw, 47989)?
                } else {
                    raw.parse().map_err(|_| "Invalid host address")?
                };
                let owner = unsafe { GetAncestor(h, GA_ROOT) };
                match id {
                    5222..=5225 | 5241..=5243 => sidebar::Sidebar::manage_address(owner, id, addr),
                    5244 | 5245 => {
                        let app = request["app"].as_u64().and_then(|v| u32::try_from(v).ok());
                        let dir = APP.with_borrow(|s| -> Result<_, String> {
                            let a = s.as_ref().unwrap();
                            if a.doc["registeredHosts"].get(raw).is_none() {
                                return Err("Host was removed".into());
                            }
                            if id == 5245
                                && !a.doc["cachedApplications"][raw].as_array().is_some_and(
                                    |apps| {
                                        app.is_some()
                                            && apps
                                                .iter()
                                                .any(|v| v[0].as_u64() == app.map(u64::from))
                                    },
                                )
                            {
                                return Err("Application list changed".into());
                            }
                            Ok(a.identity.clone())
                        })?;
                        report_host_application(owner, id, addr, dir, app)
                    }
                    5202 => APP.with_borrow_mut(|s| {
                        let a = s.as_mut().unwrap();
                        if a.pending_pair.is_some() {
                            return Err("Pairing already in progress".into());
                        }
                        let pin = control::fresh_pin().map_err(|e| e.to_string())?;
                        a.msg =
                            format!("Enter {pin} in Sunshine on {addr} to approve this client.");
                        a.pending_pair =
                            Some(control::PairJob::start(addr, a.identity.clone(), pin));
                        Ok(())
                    }),
                    _ => Err("Unknown host action".into()),
                }
            }
            "appPreference" => APP.with_borrow_mut(|s| {
                let a = s.as_mut().unwrap();
                let host = request["host"].as_str().ok_or("Missing host")?;
                let id = request["app"].as_u64().ok_or("Missing application")?;
                if !a.doc["cachedApplications"][host]
                    .as_array()
                    .is_some_and(|apps| apps.iter().any(|row| row[0].as_u64() == Some(id)))
                {
                    return Err("Application list changed".into());
                }
                let pref = &mut a.doc["applicationPreferences"][host];
                match request["key"].as_str() {
                    Some("direct") => {
                        if pref["direct"].as_u64() == Some(id) {
                            pref.as_object_mut().unwrap().remove("direct");
                        } else {
                            pref["direct"] = id.into();
                        }
                    }
                    Some("hidden") => {
                        let mut hidden: Vec<u64> =
                            serde_json::from_value(pref["hidden"].clone()).unwrap_or_default();
                        if hidden.contains(&id) {
                            hidden.retain(|&x| x != id);
                        } else {
                            hidden.push(id);
                        }
                        pref["hidden"] = json!(hidden);
                    }
                    _ => return Err("Unknown application preference".into()),
                }
                Ok(())
            }),
            "behavior" => {
                let index = request["index"]
                    .as_u64()
                    .filter(|v| (1..=32).contains(v))
                    .ok_or("Unknown preference")? as usize;
                let value = request["value"].as_str().ok_or("Missing value")?;
                if index <= 28 {
                    let (key, choices) = preferences::behavior_choice(index);
                    if !choices.contains(&value) {
                        return Err("Unknown preference value".into());
                    }
                    settings_ui::set_behavior(h, key, value)
                } else {
                    let (key, min, max) = [
                        ("discoveryTimeoutMs", 200, 30000),
                        ("discoveryRetries", 0, 30),
                        ("discoveryRetryMs", 0, 60000),
                        ("processStopTimeoutMs", 100, 60000),
                    ][index - 29];
                    let n = value
                        .parse::<u64>()
                        .ok()
                        .filter(|v| (min..=max).contains(v))
                        .ok_or("Value outside supported range")?;
                    APP.with_borrow_mut(|s| s.as_mut().unwrap().doc[key] = n.into());
                    Ok(())
                }
            }
            "quality" => APP.with_borrow_mut(|s| {
                let a = s.as_mut().unwrap();
                let key = request["key"].as_str().ok_or("Missing option")?;
                let (_, _, choices) = preferences::OPTIONS
                    .iter()
                    .find(|o| o.0 == key)
                    .ok_or("Unknown stream option")?;
                let value = request["value"].as_str();
                if let Some(v) = value
                    && !choices.contains(&v)
                {
                    let n = v.parse::<u32>().ok();
                    let valid = match key {
                        "fps" => n.is_some_and(|v| (1..=240).contains(&v)),
                        "bitrate" => n.is_some_and(|v| {
                            (100..=if a.doc["unlockBitrate"] == false {
                                150000
                            } else {
                                500000
                            })
                                .contains(&v)
                        }),
                        "packet-size" => n.is_some_and(|v| v == 0 || (512..=1392).contains(&v)),
                        "resolution" => v.split_once('x').is_some_and(|(w, h)| {
                            w.parse::<u32>().is_ok_and(|w| (320..=4096).contains(&w))
                                && h.parse::<u32>().is_ok_and(|h| (180..=2160).contains(&h))
                        }),
                        _ => false,
                    };
                    if !valid {
                        return Err("Unsupported stream option value".into());
                    }
                }
                let options = if request["common"] == true {
                    &mut a.doc["defaults"]
                } else {
                    if request["pane"] != a.active {
                        return Err("The selected pane changed.".into());
                    }
                    let p = a.doc["panes"]
                        .as_array_mut()
                        .unwrap()
                        .iter_mut()
                        .find(|p| p["id"] == a.active)
                        .ok_or("Missing pane")?;
                    &mut p["overrides"]
                };
                if options.is_null() {
                    *options = json!({});
                }
                let map = options.as_object_mut().ok_or("Invalid stream options")?;
                if let Some(v) = value {
                    map.insert(key.to_string(), v.into());
                } else {
                    map.remove(key);
                }
                Ok(())
            }),
            "resize" => APP.with_borrow_mut(|s| {
                let a = s.as_mut().unwrap();
                let path: Vec<usize> = serde_json::from_value(request["path"].clone())
                    .map_err(|_| "Invalid divider path")?;
                let index = request["index"].as_u64().ok_or("Missing divider")? as usize;
                let current = geometry(h, a);
                let Some((_, _, _, _, a_size, b_size)) = current
                    .bars
                    .iter()
                    .find(|(p, i, _, _, _, _)| p == &path && *i == index)
                else {
                    return Err("Divider no longer exists".into());
                };
                let ratio = request["ratio"]
                    .as_f64()
                    .filter(|v| v.is_finite() && (0.0..=1.).contains(v))
                    .ok_or("Invalid split ratio")?;
                let delta = (f64::from(a_size + b_size) * ratio).round() as i32 - a_size;
                resize(&mut a.doc["layout"], &path, index, *a_size, *b_size, delta);
                Ok(())
            }),
            "swap" => APP.with_borrow_mut(|s| {
                let a = s.as_mut().unwrap();
                let from = request["from"].as_str().ok_or("Missing pane")?;
                let to = request["to"].as_str().ok_or("Missing destination")?;
                let visible = leaves(&a.doc["layout"]);
                if ![from, to].iter().all(|id| visible.iter().any(|v| v == id)) {
                    return Err("Pane no longer visible".into());
                }
                swap(&mut a.doc["layout"], from, to);
                Ok(())
            }),
            "cache" => APP.with_borrow_mut(|s| {
                let a = s.as_mut().unwrap();
                let host = request["host"].as_str().ok_or("Missing host")?;
                if !sidebar::registry(&a.doc).contains_key(host) {
                    return Err("Host was removed".into());
                }
                let rows: Vec<(u32, String)> =
                    serde_json::from_value(request["apps"].clone()).map_err(|e| e.to_string())?;
                a.doc["cachedApplications"][host] = json!(rows);
                Ok(())
            }),
            "command" => {
                let n = request["id"].as_u64().ok_or("Missing command")? as usize;
                if !matches!(n,5101..=5107|5201..=5205|5208..=5211|5215..=5219|5222..=5240|5245..=5250|5253..=5259|5261..=5264|5266..=5267|5273..=5278)
                {
                    return Err("Unavailable surface command".into());
                }
                if (5101..=5107).contains(&n) {
                    let target = request["pane"].as_str().ok_or("Missing transfer target")?;
                    if !APP.with_borrow(|s| s.as_ref().is_some_and(|a| a.active == target)) {
                        return Err(
                            "The selected pane changed. Select it again before transferring."
                                .into(),
                        );
                    }
                    if n != transfer_ui::CANCEL
                        && !APP.with_borrow(|s| {
                            s.as_ref()
                                .and_then(|a| a.streams.get(target))
                                .is_some_and(|player| {
                                    player.surface.interactive()
                                        && Some(player.generation) == request["generation"].as_u64()
                                })
                        })
                    {
                        return Err("The selected stream changed or is offline. Select the connected pane again.".into());
                    }
                    return start_transfer(h, n);
                }
                if matches!(n, 5204 | 5205 | 5218 | 5219 | 5227 | 5245 | 5276..=5278) {
                    if !APP.with_borrow(|s| s.as_ref().is_some_and(|a| request["pane"] == a.active))
                    {
                        return Err("The selected pane changed.".into());
                    }
                    return host_command(h, n);
                }
                if n == 5266 {
                    let current = APP.with_borrow(|s| {
                        s.as_ref().is_some_and(|a| {
                            request["pane"] == a.active
                                && a.streams.get(&a.active).is_some_and(|p| {
                                    p.surface.interactive()
                                        && Some(p.generation) == request["generation"].as_u64()
                                })
                        })
                    });
                    if !current {
                        return Err("Select the connected pane again.".into());
                    }
                    return host_command(h, n);
                }
                if matches!(n, 5215 | 5216 | 5229 | 5250 | 5261 | 5231..=5233 | 5249 | 5253 | 5267) {
                    return host_command(h, n);
                }
                if matches!(n, 5210 | 5211 | 5217 | 5234..=5238 | 5246..=5248 | 5256..=5259 | 5262..=5264)
                {
                    return host_command(unsafe { GetAncestor(h, GA_ROOT) }, n);
                }
                unsafe {
                    PostMessageW(h, WM_COMMAND, n, 0);
                }
                Ok(())
            }
            "select" | "edit" | "preset" | "template" | "assign" | "revert" | "save" => APP
                .with_borrow_mut(|s| {
                    let a = s.as_mut().unwrap();
                    let pane = request["pane"].as_str().ok_or("Missing pane")?;
                    if !leaves(&a.doc["layout"]).iter().any(|p| p == pane) {
                        return Err("Pane is no longer visible".into());
                    }
                    if a.active != pane {
                        release_input(a);
                        if !leaves(a.view.layout(&a.doc)).iter().any(|id|id==pane){a.view.temporary=None;}
                        a.active = pane.to_owned();
                    }
                    match request["action"].as_str().unwrap() {
                        "edit" => {
                            let key = request["key"]
                                .as_str()
                                .and_then(|s| s.chars().next())
                                .filter(|c| "HVMRXP".contains(*c))
                                .ok_or("Unknown layout command")?;
                            a.active = edit(&mut a.doc, &a.active, key)?;
                        }
                        "preset" => {
                            a.active = load_named_preset(
                                &mut a.doc,
                                &a.active,
                                request["id"].as_str().ok_or("Missing preset")?,
                            )?
                        }
                        "template" => {
                            a.active = apply_template(
                                &mut a.doc,
                                &a.active,
                                request["count"].as_u64().ok_or("Missing template")? as usize,
                            )?
                        }
                        "assign" => {
                            let addr: std::net::SocketAddr = request["host"]
                                .as_str()
                                .ok_or("Missing host")?
                                .parse()
                                .map_err(|_| "Invalid host")?;
                            let app = request["app"]
                                .as_u64()
                                .and_then(|v| u32::try_from(v).ok())
                                .ok_or("Missing application")?;
                            if !a.doc["cachedApplications"][addr.to_string()]
                                .as_array()
                                .is_some_and(|list| list.iter().any(|row| row[0] == app))
                            {
                                return Err("Application list changed".into());
                            }
                            set_host(a, addr)?;
                            let p = a.doc["panes"]
                                .as_array_mut()
                                .unwrap()
                                .iter_mut()
                                .find(|p| p["id"] == a.active)
                                .unwrap();
                            p["app"] = app.to_string().into();
                            p.as_object_mut().unwrap().remove("chooseApplication");
                            if p["target"].is_object() {
                                p["target"]["app"] = p["app"].clone();
                            }
                            if request["connect"] == true {
                                let id = a.active.clone();
                                connect_stream(a, &id)?;
                            }
                        }
                        "revert" => {
                            a.doc = a.saved.clone();
                            if !leaves(&a.doc["layout"]).contains(&a.active) {
                                a.active = leaves(&a.doc["layout"])[0].clone();
                            }
                        }
                        "save" => return save_workspace(a),
                        _ => {}
                    }
                    if matches!(
                        request["action"].as_str(),
                        Some("template" | "preset" | "revert" | "assign" | "edit")
                    ) {
                        reconcile(a);
                    }
                    Ok(())
                }),
            "release" => {
                APP.with_borrow_mut(|s| release_input(s.as_mut().unwrap()));
                Ok(())
            }
            _ => Err("Unknown Iced surface action".into()),
        }
    }
    pub fn tick(&mut self, h: HWND) {
        let mut changed = false;
        while let Ok(request) = self.requests.try_recv() {
            changed = true;
            if let Err(e) = Self::request(h, &request) {
                APP.with_borrow_mut(|s| s.as_mut().unwrap().msg = e);
            }
        }
        if changed {
            unsafe { InvalidateRect(h, null(), 0); }
        }
        let clips = APP.with_borrow(|s| {
            let a = s.as_ref().unwrap();
            // While moving, the surface paints both title and picture from a
            // single sampled grid. At rest Iced owns the accessible headers.
            if a.studio.enabled || a.view.moving() && leaves(&a.doc["layout"]).iter().all(|id|a.streams.get(id).is_some_and(|p|!p.surface.disconnected())) {
                let mut bounds=RECT::default();
                unsafe {GetClientRect(h,&mut bounds);}
                return vec![(0,0,bounds.right,bounds.bottom)];
            }
            geometry(h, a)
                .panes
                .into_iter()
                .filter(|(id, _)| {
                    a.browsers.contains_key(id)
                        || a.streams.get(id).is_some_and(|p| !p.surface.disconnected())
                })
                .map(|(_, rect)| {
                    let r = content_rect(h, rect);
                    (r.x + 3, r.y, r.x + r.w - 3, r.y + r.h - 3)
                })
                .collect::<Vec<_>>()
        });
        if self.clips.as_ref() != Some(&clips) {
            unsafe {
                let region = CreateRectRgn(0, 0, 0, 0);
                if !region.is_null() {
                    for &(l, t, r, b) in &clips {
                        if l < r && t < b {
                            let part = CreateRectRgn(l, t, r, b);
                            if !part.is_null() {
                                CombineRgn(region, region, part, RGN_OR);
                                DeleteObject(part);
                            }
                        }
                    }
                    if SetWindowRgn(h, region, 1) == 0 {
                        DeleteObject(region);
                    } else {
                        self.clips = Some(clips);
                    }
                }
            }
        }
        if !changed && self.last_update.elapsed() < Duration::from_millis(220) {
            return;
        }
        self.last_update = Instant::now();
        let state=APP.with_borrow(|s|{
            let a=s.as_ref().unwrap();
            let live:Vec<_>=a.streams.iter().filter(|(_,p)|!p.surface.disconnected()).map(|(id,_)|id).collect();
            let generations:std::collections::BTreeMap<_,_>=a.streams.iter().filter(|(_,p)|p.surface.interactive()).map(|(id,p)|(id,p.generation)).collect();
            let pending:std::collections::BTreeMap<_,_>=a.streams.iter().filter(|(_,p)|!p.finished() && !p.surface.interactive()).map(|(id,p)|(id,p.generation)).collect();
            let errors: std::collections::BTreeMap<_,_> = a.streams.iter()
                .filter(|(_,p)| p.finished())
                .map(|(id,p)| (id,p.surface.status.lock().unwrap().clone()))
                .collect();
            // Readiness is independent of input and remains stable between frames.
            // Never publish changing counters at the IPC polling frequency.
            let video_ready: std::collections::BTreeMap<_,_> = a.streams.iter()
                .map(|(id,p)| (id, p.surface.presented.load(std::sync::atomic::Ordering::Acquire) > 0))
                .collect();
            let video_painted: std::collections::BTreeMap<_,_> = a.streams.iter()
                .map(|(id,p)| (id, p.surface.window_painted.load(std::sync::atomic::Ordering::Acquire)))
                .collect();
            let session_decoder: std::collections::BTreeMap<_,_> = a.streams.iter()
                .map(|(id,p)| (id, p.surface.decoder_name())).collect();
            json!({"studio":a.studio.enabled,"studioRequests":a.studio.requests,"studioAdd":a.studio.add,"studioHost":a.studio.target,"decoderProbe":a.decoder_probe_state,"sessionDecoder":session_decoder,"videoReady":video_ready,"videoPainted":video_painted,"errors":errors,"inputPane":a.capture_input.as_ref().map(|(id,_)|id),"pendingConnections":pending,"checkingHosts":a.checking_hosts,"scanning":a.lan_lookup.is_some(),"autoDiscovery":a.background_discovery && a.doc["discoverOnLan"]==true,"menuRequests":a.menu_requests,"contentPresses":a.content_presses,"generations":generations,"surface":h as usize,"doc":a.doc,"active":a.active,"live":live,"message":a.msg,"dirty":a.doc!=a.saved,"hosts":a.host_states,"discovered":a.found_hosts})
        });
        if state != self.last {
            let mut out = std::io::stdout().lock();
            if writeln!(out, "MOONLIGHT_SURFACE {state}")
                .and_then(|_| out.flush())
                .is_ok()
            {
                self.last = state;
            }
        }
    }
}
