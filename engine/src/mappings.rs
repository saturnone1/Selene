// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Per-controller SDL3 gamepad mapping parser, validator, formatter, and import/export helpers.
use serde_json::Value as V;
use std::collections::BTreeMap;

/// The `platform` field of SDL mappings made here. Button numbers and GUIDs differ between systems.
pub const PLATFORM: &str = if cfg!(target_os = "macos") {
    "Mac OS X"
} else if cfg!(windows) {
    "Windows"
} else {
    "Linux"
};
/// SDL3 calls macOS `macOS`, and mapping files still call it `Mac OS X`.
fn known_platform(name: &str) -> Option<&'static str> {
    [("Windows", "Windows"), ("Linux", "Linux"), ("Mac OS X", "Mac OS X"), ("macOS", "Mac OS X")]
        .into_iter()
        .find(|(alias, _)| alias.eq_ignore_ascii_case(name))
        .map(|(_, platform)| platform)
}

/// Standard SDL3 gamepad controls shown in the mapping editor: `(sdl_name, is_axis)`.
pub const CONTROLS: &[(&str, bool)] = &[
    ("a", false),
    ("b", false),
    ("x", false),
    ("y", false),
    ("leftshoulder", false),
    ("rightshoulder", false),
    ("lefttrigger", true),
    ("righttrigger", true),
    ("back", false),
    ("start", false),
    ("guide", false),
    ("leftstick", false),
    ("rightstick", false),
    ("dpup", false),
    ("dpdown", false),
    ("dpleft", false),
    ("dpright", false),
    ("leftx", true),
    ("lefty", true),
    ("rightx", true),
    ("righty", true),
    ("misc1", false),
    ("paddle1", false),
    ("paddle2", false),
    ("paddle3", false),
    ("paddle4", false),
    ("touchpad", false),
];

pub fn is_axis_control(control: &str) -> bool {
    CONTROLS.iter().any(|(name, axis)| *name == control && *axis)
}

pub fn is_known_control(control: &str) -> bool {
    CONTROLS.iter().any(|(name, _)| *name == control)
}

pub fn valid_guid(guid: &str) -> bool {
    guid == "xinput"
        || (guid.len() == 32 && guid.bytes().all(|b| b.is_ascii_hexdigit()))
}

pub fn valid_token(token: &str) -> bool {
    if token.is_empty() || token.len() > 24 {
        return false;
    }
    // Optional leading + / - / ~ and optional trailing ~ for inverted axes.
    let s = token.trim_start_matches(['+', '-', '~']).trim_end_matches('~');
    if let Some(rest) = s.strip_prefix('b') {
        !rest.is_empty() && rest.bytes().all(|c| c.is_ascii_digit())
    } else if let Some(rest) = s.strip_prefix('a') {
        !rest.is_empty() && rest.bytes().all(|c| c.is_ascii_digit())
    } else if let Some(rest) = s.strip_prefix('h') {
        let Some((hat, mask)) = rest.split_once('.') else {
            return false;
        };
        !hat.is_empty()
            && hat.bytes().all(|c| c.is_ascii_digit())
            && matches!(mask, "1" | "2" | "4" | "8")
    } else {
        false
    }
}

pub fn sanitize_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .filter(|c| *c != ',' && !c.is_control())
        .take(80)
        .collect();
    let trimmed = clean.trim();
    if trimmed.is_empty() {
        "Gamepad".into()
    } else {
        trimmed.into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mapping {
    pub guid: String,
    pub name: String,
    pub bindings: BTreeMap<String, String>,
    pub extra: Vec<(String, String)>,
    /// The system this mapping is for. A profile can hold mappings from another one.
    pub platform: &'static str,
}

impl Mapping {
    /// Parse one SDL mapping line (`guid,name,key:value,...`).
    pub fn parse(line: &str) -> Result<Self, String> {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return Err("Empty or comment line".into());
        }
        if line.chars().any(|c| c.is_control()) {
            return Err("Mapping contains control characters".into());
        }
        let mut parts = line.split(',');
        let raw_guid = parts.next().unwrap_or("").trim().to_ascii_lowercase();
        if !valid_guid(&raw_guid) {
            return Err(format!("Invalid controller GUID: {raw_guid}"));
        }
        let raw_name = parts.next().ok_or("Missing controller name")?.trim();
        if raw_name.is_empty() {
            return Err("Missing controller name".into());
        }
        let mut bindings = BTreeMap::new();
        let mut extra = Vec::new();
        let mut platform = PLATFORM;
        for item in parts {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            let Some((k, v)) = item.split_once(':') else {
                return Err(format!("Invalid mapping field: {item}"));
            };
            let k = k.trim();
            let v = v.trim();
            if k.is_empty() || v.is_empty() {
                return Err(format!("Empty mapping field: {item}"));
            }
            if k.eq_ignore_ascii_case("platform") {
                platform = known_platform(v).ok_or_else(|| format!("Unsupported platform: {v}"))?;
                continue;
            }
            if is_known_control(k) {
                if !valid_token(v) {
                    return Err(format!("Invalid binding for {k}: {v}"));
                }
                bindings.insert(k.to_string(), v.to_string());
            } else {
                // Keep non-control SDL metadata (crc, hint, etc.) if safe ASCII.
                if !k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                    || !v.bytes().all(|b| b.is_ascii_graphic() && b != b',')
                {
                    return Err(format!("Invalid metadata field: {item}"));
                }
                extra.push((k.to_string(), v.to_string()));
            }
        }
        if bindings.is_empty() {
            return Err("Mapping has no button or axis bindings".into());
        }
        Ok(Self {
            guid: raw_guid,
            name: sanitize_name(raw_name),
            bindings,
            extra,
            platform,
        })
    }

    pub fn to_sdl_string(&self) -> String {
        let mut out = format!("{},{},", self.guid.to_ascii_lowercase(), sanitize_name(&self.name));
        for (control, _) in CONTROLS {
            if let Some(tok) = self.bindings.get(*control) {
                out.push_str(control);
                out.push(':');
                out.push_str(tok);
                out.push(',');
            }
        }
        for (k, v) in &self.extra {
            if !k.eq_ignore_ascii_case("platform") {
                out.push_str(k);
                out.push(':');
                out.push_str(v);
                out.push(',');
            }
        }
        out.push_str("platform:");
        out.push_str(self.platform);
        out.push(',');
        out
    }
}

/// Parse one or more SDL mapping lines (for import from text or `gamecontrollerdb.txt`).
/// Lines explicitly targeting another OS are skipped; malformed lines for this one fail.
pub fn parse_database(text: &str) -> Result<BTreeMap<String, String>, String> {
    if text.len() > 4 * 1024 * 1024 {
        return Err("Mapping text exceeds 4 MiB limit".into());
    }
    let mut out = BTreeMap::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(pos) = line.to_ascii_lowercase().find("platform:") {
            let rest = &line[pos + "platform:".len()..];
            let plat = rest.split(',').next().unwrap_or("").trim();
            if known_platform(plat) != Some(PLATFORM) {
                continue;
            }
        }
        let parsed = Mapping::parse(line).map_err(|e| format!("Line {}: {e}", idx + 1))?;
        out.insert(parsed.guid.clone(), parsed.to_sdl_string());
    }
    if out.is_empty() {
        return Err(format!("No valid {PLATFORM} gamepad mappings found"));
    }
    Ok(out)
}

/// Format mappings into a standard SDL `gamecontrollerdb.txt` export.
pub fn format_database(mappings: &BTreeMap<String, String>) -> String {
    let mut lines = vec!["# Selene gamepad mappings (SDL format)".to_string()];
    for line in mappings.values() {
        if let Ok(parsed) = Mapping::parse(line) {
            lines.push(parsed.to_sdl_string());
        }
    }
    lines.join("\n") + "\n"
}

/// Extract validated `gamepadMappings` for this system from a workspace profile document.
pub fn doc_mappings(doc: &V) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Some(obj) = doc.get("gamepadMappings").and_then(V::as_object) else {
        return out;
    };
    for (guid, val) in obj {
        if let Some(line) = val.as_str()
            && let Ok(parsed) = Mapping::parse(line)
            && parsed.platform == PLATFORM
            && parsed.guid == guid.to_ascii_lowercase()
        {
            out.insert(parsed.guid.clone(), parsed.to_sdl_string());
        }
    }
    out
}

/// Validate `doc["gamepadMappings"]` when present in a workspace profile.
pub fn validate_doc(doc: &V) -> Result<(), String> {
    let Some(raw) = doc.get("gamepadMappings") else {
        return Ok(());
    };
    if raw.is_null() {
        return Ok(());
    }
    let obj = raw.as_object().ok_or("gamepadMappings must be an object")?;
    if obj.len() > 256 {
        return Err("Too many saved gamepad mappings".into());
    }
    for (guid, val) in obj {
        let line = val.as_str().ok_or("Gamepad mapping entry must be a string")?;
        let parsed = Mapping::parse(line)?;
        if parsed.guid != guid.to_ascii_lowercase() {
            return Err(format!("Mapping key {guid} does not match GUID {}", parsed.guid));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "030000004c050000e60c000000006800,PS5 Controller,a:b1,b:b2,x:b0,y:b3,leftx:a0,lefty:a1,lefttrigger:a3,righttrigger:a4,dpup:h0.1,";
    fn sample() -> String {
        format!("{SAMPLE}platform:{PLATFORM},")
    }

    #[test]
    fn parse_edit_and_format_round_trip() {
        let mut m = Mapping::parse(&sample()).unwrap();
        assert_eq!(m.guid, "030000004c050000e60c000000006800");
        assert_eq!(m.name, "PS5 Controller");
        assert_eq!(m.bindings.get("a").map(String::as_str), Some("b1"));
        m.bindings.insert("a".into(), "b9".into());
        m.bindings.insert("paddle1".into(), "b15".into());
        let formatted = m.to_sdl_string();
        assert!(formatted.contains("a:b9,"));
        assert!(formatted.contains("paddle1:b15,"));
        assert!(formatted.ends_with(&format!("platform:{PLATFORM},")));
        assert_eq!(Mapping::parse(&formatted).unwrap(), m);
    }

    #[test]
    fn database_import_filters_other_platforms_and_rejects_bad_lines() {
        let other = if PLATFORM == "Linux" { "Windows" } else { "Linux" };
        let sample = sample();
        let text = format!(
            "# comment\n\
             030000004c050000e60c000000006800,Other Pad,a:b0,platform:{other},\n\
             {sample}\n\
             030000007e0500000920000000006800,Switch Pro,a:b0,b:b1,\n"
        );
        let db = parse_database(&text).unwrap();
        assert_eq!(db.len(), 2);
        assert!(db["030000007e0500000920000000006800"].ends_with(&format!("platform:{PLATFORM},")));

        let exported = format_database(&db);
        assert_eq!(parse_database(&exported).unwrap(), db);

        assert!(parse_database("not-a-guid,Pad,a:b0,").is_err());
        assert!(parse_database("030000007e0500000920000000006800,Pad,a:badtoken,").is_err());
        assert!(parse_database("# only comments").is_err());
    }

    #[test]
    fn doc_validation_checks_key_guid_match() {
        let good = serde_json::json!({"gamepadMappings": {"030000004c050000e60c000000006800": SAMPLE}});
        assert!(validate_doc(&good).is_ok());
        assert_eq!(doc_mappings(&good).len(), 1);

        // A profile from another system stays valid, but its mappings are not used here.
        let other = if PLATFORM == "Linux" { "Windows" } else { "Linux" };
        let foreign = serde_json::json!({"gamepadMappings": {"030000004c050000e60c000000006800": format!("{SAMPLE}platform:{other},")}});
        assert!(validate_doc(&foreign).is_ok());
        assert!(doc_mappings(&foreign).is_empty());
        assert!(Mapping::parse(&format!("{SAMPLE}platform:Android,")).is_err());
        assert_eq!(Mapping::parse(&format!("{SAMPLE}platform:macOS,")).unwrap().platform, "Mac OS X");

        let mismatch = serde_json::json!({"gamepadMappings": {"00000000000000000000000000000000": SAMPLE}});
        assert!(validate_doc(&mismatch).is_err());
    }
}
