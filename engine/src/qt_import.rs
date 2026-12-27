// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Read the host inventory from an explicitly supplied Qt INI export.
use super::*;
use std::{
    collections::BTreeMap,
    net::{IpAddr, SocketAddr},
};

pub fn load_hosts(src: &Path) -> Result<V> {
    let file = std::fs::File::open(src).map_err(|e| e.to_string())?;
    let mut text = String::new();
    use std::io::Read;
    file.take(8 * 1024 * 1024 + 1)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if text.len() > 8 * 1024 * 1024 {
        return Err("Host export exceeds 8 MiB".into());
    }
    let mut groups = BTreeMap::<String, BTreeMap<usize, BTreeMap<String, String>>>::new();
    let mut apps = BTreeMap::<(String, usize, usize), BTreeMap<String, String>>::new();
    let mut counts = BTreeMap::<String, usize>::new();
    let mut appearance = serde_json::Map::new();
    let mut inspector = None;
    let mut timings = serde_json::Map::new();
    let mut general = BTreeMap::new();
    let mut group = "";
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.starts_with('[') {
            group = line.trim_matches(['[', ']']);
            continue;
        }
        if group == "General"
            && let Some((key, value)) = line.split_once('=')
            && matches!(
                key,
                "width"
                    | "height"
                    | "fps"
                    | "bitrate"
                    | "unlockbitrate"
                    | "mouseacceleration"
                    | "hdr"
                    | "videodec"
                    | "language"
                    | "videocfg"
                    | "yuv444"
                    | "swapfacebuttons"
                    | "gamepadmouse"
                    | "backgroundgamepad"
                    | "multicontroller"
                    | "abstouchmode"
                    | "audiocfg"
                    | "vsync"
                    | "framepacing"
                    | "hostaudio"
                    | "gameopts"
                    | "keepawake"
                    | "swapmousebuttons"
                    | "reversescroll"
                    | "showperfoverlay"
                    | "packetsize"
                    | "connwarnings"
                    | "confwarnings"
                    | "quitAppAfter"
                    | "muteonfocusloss"
                    | "mdns"
                    | "uidisplaymode"
            )
        {
            general.insert(key, value.trim());
        }
        if group == "workspace"
            && let Some((key, value)) = line.split_once('=')
        {
            let range = match key {
                "discoveryTimeoutMs" => Some((200, 30000)),
                "discoveryRetries" => Some((0, 30)),
                "discoveryRetryMs" => Some((0, 60000)),
                "processStopTimeoutMs" => Some((100, 60000)),
                _ => None,
            };
            if let Some((min, max)) = range
                && let Ok(n) = value.trim().parse::<u64>()
            {
                timings.insert(key.into(), n.clamp(min, max).into());
            }
            match (key, value.trim()) {
                ("appearance\\theme", v @ ("light" | "dark" | "system")) => {
                    appearance.insert("theme".into(), v.into());
                }
                ("appearance\\font", v @ ("noto-sans-kr" | "pretendard" | "system")) => {
                    appearance.insert("font".into(), v.into());
                }
                ("appearance\\fontSize", v) => {
                    if let Ok(size @ 12..=20) = v.parse::<u32>() {
                        appearance.insert("fontSize".into(), size.into());
                    }
                }
                ("inspectorVisible", v @ ("true" | "false")) => inspector = Some(v == "true"),
                _ => {}
            }
        }
        if !matches!(group, "hosts" | "hostsbackup") {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key == "size" {
            counts.insert(
                group.into(),
                value.trim().parse().map_err(|_| "Invalid Qt host count")?,
            );
            continue;
        }
        let Some((index, key)) = key.split_once('\\') else {
            continue;
        };
        let Some(index) = index.parse::<usize>().ok().filter(|v| *v > 0 && *v <= 128) else {
            continue;
        };
        if let Some(rest) = key.strip_prefix("apps\\")
            && let Some((app, field)) = rest.split_once('\\')
            && let Ok(app) = app.parse::<usize>()
            && (1..=4096).contains(&app)
            && matches!(field, "id" | "name" | "hidden" | "directlaunch")
        {
            let value = value.trim().trim_matches('"');
            if value.len() <= 512 {
                apps.entry((group.to_owned(), index, app))
                    .or_default()
                    .insert(field.into(), value.into());
            }
        }
        if matches!(
            key,
            "hostname"
                | "uuid"
                | "mac"
                | "manualaddress"
                | "manualport"
                | "localaddress"
                | "localport"
                | "remoteaddress"
                | "remoteport"
                | "ipv6address"
                | "ipv6port"
        ) {
            groups
                .entry(group.into())
                .or_default()
                .entry(index)
                .or_default()
                .insert(key.into(), value.trim().trim_matches('"').into());
        }
    }
    let group = if counts.get("hostsbackup").copied().unwrap_or(0) > 0 {
        "hostsbackup"
    } else {
        "hosts"
    };
    let count = *counts
        .get(group)
        .ok_or("Expected a Qt INI host array with a size")?;
    if count > 128 {
        return Err("Export exceeds the 128-pane limit".into());
    }
    let mut cached = serde_json::Map::new();
    let mut prefs = serde_json::Map::new();
    let mut panes = vec![];
    let mut skipped = vec![];
    for index in 1..=count {
        let row = groups.get(group).and_then(|g| g.get(&index));
        let address = row.and_then(|r| {
            ["manual", "local", "remote", "ipv6"]
                .into_iter()
                .find_map(|prefix| {
                    let ip = r.get(&format!("{prefix}address"))?.parse::<IpAddr>().ok()?;
                    let port = match r.get(&format!("{prefix}port")) {
                        Some(v) => v.parse::<u16>().ok()?,
                        None => 47989,
                    };
                    (port != 0 && !ip.is_unspecified() && !ip.is_multicast())
                        .then(|| SocketAddr::new(ip, port))
                })
        });
        if let Some(addr) = address {
            let mut entries = vec![];
            let mut seen = std::collections::BTreeSet::new();
            let mut hidden = vec![];
            let mut direct = None;
            let bounds = (group.to_owned(), index, 0)..=(group.to_owned(), index, usize::MAX);
            for (_, a) in apps.range(bounds) {
                let Some(id) = a
                    .get("id")
                    .and_then(|v| v.parse::<u32>().ok())
                    .filter(|id| *id > 0 && seen.insert(*id))
                else {
                    continue;
                };
                let Some(name) = a
                    .get("name")
                    .filter(|v| !v.is_empty() && !v.chars().any(char::is_control))
                else {
                    continue;
                };
                entries.push(json!([id, name]));
                if a.get("hidden").is_some_and(|v| v == "true") {
                    hidden.push(id);
                }
                if direct.is_none() && a.get("directlaunch").is_some_and(|v| v == "true") {
                    direct = Some(id);
                }
            }
            if !entries.is_empty() {
                cached.insert(addr.to_string(), entries.into());
                prefs.insert(addr.to_string(), json!({"hidden":hidden,"direct":direct}));
            }

            let name = row
                .and_then(|r| r.get("hostname"))
                .map(String::as_str)
                .unwrap_or("");
            let mut pane = json!({"id":format!("Host{index}"),"name":name,"host":addr.to_string()});
            if let Some(uuid) = row.and_then(|r| r.get("uuid")).filter(|s| valid_uuid(s)) {
                pane["legacyHostId"] = json!(uuid);
            }
            if let Some(mac) = row.and_then(|r| r.get("mac")).and_then(|raw| qt_mac(raw)) {
                pane["wakeMac"] = mac.into();
            }
            panes.push(pane);
        } else {
            skipped.push(index)
        }
    }
    if panes.is_empty() {
        return Err("No usable numeric host addresses in the Qt export".into());
    }
    let visible: Vec<_> = panes
        .iter()
        .take(4)
        .map(|p| json!({"pane":p["id"]}))
        .collect();
    let split = |axis: &str, items: &[V]| {
        if items.len() == 1 {
            items[0].clone()
        } else {
            json!({"direction":axis,"children":items})
        }
    };
    let layout = if visible.len() <= 2 {
        split("horizontal", &visible)
    } else {
        split(
            "horizontal",
            &[
                split("vertical", &visible[..2]),
                split("vertical", &visible[2..]),
            ],
        )
    };
    let mut doc = fresh();
    doc.as_object_mut().unwrap().extend(timings);
    if !cached.is_empty() {
        doc["cachedApplications"] = cached.into();
        doc["applicationPreferences"] = prefs.into();
    }
    let number = |key: &str, limits: std::ops::RangeInclusive<u32>| {
        general
            .get(key)
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|n| limits.contains(n))
    };
    if let (Some(w), Some(h)) = (number("width", 320..=4096), number("height", 180..=2160)) {
        doc["defaults"]["resolution"] = format!("{w}x{h}").into();
    }
    for (key, target, range) in [
        ("fps", "fps", 1..=240),
        ("bitrate", "bitrate", 100..=500000),
        ("packetsize", "packet-size", 0..=1392),
    ] {
        if let Some(n) = number(key, range)
            && (key != "packetsize" || n == 0 || n >= 512)
        {
            doc["defaults"][target] = n.to_string().into();
        }
    }
    for (key, target) in [
        ("yuv444", "yuv444"),
        ("hdr", "hdr"),
        ("vsync", "vsync"),
        ("framepacing", "frame-pacing"),
        ("hostaudio", "audio-on-host"),
        ("gameopts", "host-display-changes"),
        ("keepawake", "keep-awake"),
        ("swapmousebuttons", "mouse-buttons-swap"),
        ("reversescroll", "reverse-scroll-direction"),
        ("showperfoverlay", "performance-overlay"),
    ] {
        if let Some(&v @ ("true" | "false")) = general.get(key) {
            doc["defaults"][target] = v.into();
        }
    }
    if let Some(n) = number("videodec", 0..=2) {
        doc["defaults"]["video-decoder"] = ["auto", "hardware", "software"][n as usize].into();
    }
    if let Some(n) = number("language", 0..=31)
        && let Some(name) = crate::languages::NAMES.get(n as usize)
    {
        doc["language"] = (*name).into();
    }
    if let Some(&v @ ("true" | "false")) = general.get("multicontroller") {
        doc["forceGamepad"] = (v == "false").into();
    }
    if let Some(n) = number("videocfg", 0..=4) {
        doc["defaults"]["video-codec"] =
            ["auto", "H.264", "HEVC", "HEVC", "AV1"][n as usize].into();
    }
    if let Some(&v @ ("true" | "false")) = general.get("abstouchmode") {
        doc["touchTrackpad"] = (v == "false").into();
    }
    if let Some(n) = number("audiocfg", 0..=2) {
        doc["defaults"]["audio-config"] = ["stereo", "5.1", "7.1"][n as usize].into();
    }
    if let Some(n) = number("uidisplaymode", 0..=2) {
        doc["launchWindow"] = ["windowed", "maximized", "fullscreen"][n as usize].into();
    }
    for (key, target) in [
        ("connwarnings", "connectionWarnings"),
        ("confwarnings", "configurationWarnings"),
        ("unlockbitrate", "unlockBitrate"),
        ("mouseacceleration", "absoluteMouseMode"),
        ("backgroundgamepad", "backgroundGamepad"),
        ("gamepadmouse", "gamepadMouse"),
        ("swapfacebuttons", "swapGamepadButtons"),
        ("quitAppAfter", "quitAppAfter"),
        ("muteonfocusloss", "muteInBackground"),
        ("mdns", "discoverOnLan"),
        ("clipboardsync", "clipboardSync"),
    ] {
        if let Some(&v @ ("true" | "false")) = general.get(key) {
            doc[target] = (v == "true").into();
        }
    }
    if !appearance.is_empty() {
        doc["appearance"] = appearance.into();
    }
    if let Some(visible) = inspector {
        doc["inspectorVisible"] = visible.into();
    }
    doc["panes"] = panes.into();
    doc["layout"] = layout;
    doc["migrationReport"] = json!({"sourceArray":group,"skippedHostIndices":skipped,"imported":["host display name","numeric address and HTTP port","supported stream defaults and appearance","Wake-on-LAN MAC when available","cached application IDs, titles, hidden and direct-launch preferences"],"requiresPairing":doc["panes"].as_array().unwrap().iter().map(|p|p["id"].clone()).collect::<Vec<_>>(),"retainedInQt":["unsupported global preferences","host trust","client identity"]});
    validate(&doc)?;
    Ok(doc)
}

fn valid_uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

pub fn resolve_hosts(document: &mut V, ini: &Path) -> Result<()> {
    let inventory = load_hosts(ini)?;
    if let Some(options) = inventory["defaults"].as_object() {
        if document["defaults"].is_null() {
            document["defaults"] = json!({});
        }
        for (key, val) in options {
            document["defaults"]
                .as_object_mut()
                .ok_or("Invalid defaults")?
                .entry(key)
                .or_insert_with(|| val.clone());
        }
    }
    for key in [
        "appearance",
        "inspectorVisible",
        "launchWindow",
        "muteInBackground",
        "discoverOnLan",
        "language",
        "touchTrackpad",
        "forceGamepad",
        "gamepadMouse",
        "backgroundGamepad",
        "swapGamepadButtons",
        "clipboardSync",
        "quitAppAfter",
        "connectionWarnings",
        "configurationWarnings",
        "unlockBitrate",
        "absoluteMouseMode",
        "discoveryTimeoutMs",
        "discoveryRetries",
        "discoveryRetryMs",
        "processStopTimeoutMs",
    ] {
        if document.get(key).is_none()
            && let Some(v) = inventory.get(key)
        {
            document[key] = v.clone();
        }
    }
    let mut by_id = BTreeMap::new();
    for entry in array(&inventory["panes"])? {
        if let Some(uuid) = entry["legacyHostId"].as_str()
            && by_id.insert(uuid.to_ascii_lowercase(), entry).is_some()
        {
            return Err("Duplicate UUID in Qt host inventory".into());
        }
    }
    let mut unresolved = std::collections::BTreeSet::new();
    let mut paired = std::collections::BTreeSet::new();
    let mut convert = |snapshot: &mut V| -> Result<()> {
        for pane in snapshot["panes"].as_array_mut().ok_or("Invalid panes")? {
            if kind(pane) != "stream" {
                continue;
            }
            let Some(host) = pane["target"]["host"]
                .as_str()
                .or(pane["host"].as_str())
                .filter(|s| valid_uuid(s))
                .map(str::to_owned)
            else {
                continue;
            };
            let Some(entry) = by_id.get(&host.to_ascii_lowercase()) else {
                unresolved.insert(host);
                continue;
            };
            paired.insert(
                pane["id"]
                    .clone()
                    .as_str()
                    .ok_or("Invalid pane ID")?
                    .to_owned(),
            );
            pane["legacyHostId"] = host.into();
            pane["host"] = entry["host"].clone();
            if pane["target"].is_object() {
                pane["target"]["host"] = entry["host"].clone();
            }
            if pane.get("name").is_none() {
                pane["name"] = entry["name"].clone();
            }
        }
        Ok(())
    };
    convert(document)?;
    for preset in document["presets"].as_array_mut().into_iter().flatten() {
        convert(preset)?;
    }
    let mut report = inventory["migrationReport"].clone();
    report["requiresPairing"] = json!(paired);
    report["unresolvedHostIds"] = json!(unresolved);
    let mut registry = document["registeredHosts"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    for entry in array(&inventory["panes"])? {
        if let Some(address) = entry["host"].as_str() {
            let record = registry
                .entry(address.to_owned())
                .or_insert_with(|| json!({"name":entry["name"],"wakeMac":entry["wakeMac"]}));
            if let Some(record) = record.as_object_mut() {
                for (dst, src) in [("hostname", "name"), ("legacyHostId", "legacyHostId")] {
                    if let Some(text) = entry[src].as_str() {
                        record.entry(dst).or_insert_with(|| text.into());
                    }
                }
            }
        }
    }
    for key in ["applicationPreferences", "cachedApplications"] {
        if let Some(imported) = inventory[key].as_object() {
            let mut merged = document[key].as_object().cloned().unwrap_or_default();
            for (address, value) in imported {
                merged
                    .entry(address.clone())
                    .or_insert_with(|| value.clone());
            }
            document[key] = merged.into();
        }
    }
    document["registeredHosts"] = registry.into();
    document["migrationReport"] = report;
    validate(document)
}
fn qt_mac(raw: &str) -> Option<String> {
    let mut bytes = Vec::new();
    if let Some(value) = raw
        .strip_prefix("@ByteArray(")
        .and_then(|v| v.strip_suffix(')'))
    {
        let mut chars = value.bytes().peekable();
        while let Some(mut v) = chars.next() {
            if v == b'\\' {
                v = match chars.next()? {
                    b'x' => {
                        let mut digits = String::new();
                        while digits.len() < 2
                            && chars.peek().is_some_and(|b| b.is_ascii_hexdigit())
                        {
                            digits.push(chars.next()? as char);
                        }
                        u8::from_str_radix(&digits, 16).ok()?
                    }
                    b'0' => 0,
                    b'a' => 7,
                    b'b' => 8,
                    b't' => 9,
                    b'n' => 10,
                    b'v' => 11,
                    b'f' => 12,
                    b'r' => 13,
                    ch => ch,
                };
            }
            bytes.push(v);
        }
    } else {
        bytes = hex::decode(raw.replace([':', '-'], "")).ok()?;
    }
    (bytes.len() == 6 && bytes[0] & 1 == 0 && bytes.iter().any(|v| *v != 0))
        .then(|| hex::encode(bytes))
}
