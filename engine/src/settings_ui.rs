// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use super::*;

use moonlight_workspace::preferences::{BEHAVIOR, OPTIONS, behavior_choice};
pub fn edit_settings(h: HWND, pane: bool) -> Result<(), String> {
    edit_option(h, pane, None)
}
pub fn edit_option(h: HWND, pane: bool, key: Option<&str>) -> Result<(), String> {
    let (id, opts, defaults, limited) = APP.with_borrow(|s| {
        let a = s.as_ref().unwrap();
        let p = a.doc["panes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == a.active)
            .unwrap();
        (
            a.active.clone(),
            p["overrides"].clone(),
            a.doc["defaults"].clone(),
            a.doc["unlockBitrate"] == false,
        )
    });
    let names = OPTIONS
        .iter()
        .map(|(key, name, _)| {
            let value = if pane {
                opts.get(key)
            } else {
                defaults.get(key)
            };
            let displayed = value.and_then(|v| v.as_str()).unwrap_or(if pane {
                "common default"
            } else {
                "automatic"
            });
            let displayed = if limited
                && *key == "bitrate"
                && displayed.parse::<u32>().is_ok_and(|n| n > 150000)
            {
                "150000"
            } else {
                displayed
            };
            if *key == "hdr" {
                let value = value.or_else(|| defaults.get(key));
                return ui_language::label(if matches!(value,Some(v) if v==true || v=="true") {
                    "HDR requested but unavailable — choose SDR"
                } else {
                    "HDR unavailable — SDR output"
                })
                .to_string();
            }
            format!(
                "{}    {}",
                ui_language::label(name),
                ui_language::label(displayed)
            )
        })
        .collect::<Vec<_>>();
    let choice = if let Some(key) = key {
        OPTIONS
            .iter()
            .position(|(k, _, _)| *k == key)
            .ok_or("Unknown stream option")? as i32
            + 1
    } else {
        choose_menu_item(h, &names)?
    };
    if choice <= 0 {
        return Ok(());
    }
    let (key, _, values) = OPTIONS[choice as usize - 1];
    let mut choices = vec![if pane {
        ui_language::label("Use common default").into()
    } else {
        ui_language::label("Use built-in default").into()
    }];
    choices.extend(
        values
            .iter()
            .map(|s| ui_language::label(if key == "hdr" { "Use SDR" } else { s }).to_string()),
    );
    let custom = matches!(key, "resolution" | "fps" | "bitrate" | "packet-size");
    if custom {
        choices.push(ui_language::label("Custom…").into());
    }
    let option = choose_menu_item(h, &choices)?;
    if option <= 0 {
        return Ok(());
    }
    let selected = if custom && option as usize == choices.len() {
        let unlocked = APP.with_borrow(|s| s.as_ref().unwrap().doc["unlockBitrate"] == true);
        let hint = match key {
            "resolution" => "Width x height (320x180 to 4096x2160)",
            "fps" => "Frames per second (1–240)",
            "bitrate" if unlocked => "Video bitrate in kbps (100–500000)",
            "bitrate" => "Video bitrate in kbps (100–150000)",
            _ => "Packet size in bytes (512–1392, or 0 for automatic)",
        };
        let Some(value) = dialog::prompt(h, "Custom stream setting", hint, "")? else {
            return Ok(());
        };
        let value = value.trim();
        let numeric = value.parse::<u32>().ok();
        let valid = match key {
            "resolution" => value.split_once('x').is_some_and(|(w, h)| {
                w.parse::<u32>().is_ok_and(|n| (320..=4096).contains(&n))
                    && h.parse::<u32>().is_ok_and(|n| (180..=2160).contains(&n))
            }),
            "fps" => numeric.is_some_and(|n| (1..=240).contains(&n)),
            "bitrate" => {
                numeric.is_some_and(|n| (100..=if unlocked { 500000 } else { 150000 }).contains(&n))
            }
            _ => numeric.is_some_and(|n| n == 0 || (512..=1392).contains(&n)),
        };
        if !valid {
            return Err(hint.into());
        }
        Some(value.to_owned())
    } else if option == 1 {
        None
    } else {
        Some(values[option as usize - 2].to_string())
    };
    APP.with_borrow_mut(|s| -> Result<(), String> {
        let a = s.as_mut().unwrap();
        let target = if pane {
            let p = a.doc["panes"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|p| p["id"] == id)
                .ok_or("Pane removed")?;
            &mut p["overrides"]
        } else {
            &mut a.doc["defaults"]
        };
        if target.is_null() {
            *target = serde_json::json!({});
        }
        let obj = target.as_object_mut().ok_or("Invalid settings object")?;
        if let Some(value) = selected {
            obj.insert(key.into(), value.into());
        } else {
            obj.remove(key);
        }
        a.msg =
            "Stream setting updated. It applies on the next connection. Press S to save.".into();
        Ok(())
    })
}

pub fn behavior(h: HWND) -> Result<(), String> {
    let choices = BEHAVIOR;
    let selection = choose_menu_item(
        h,
        &choices
            .iter()
            .map(|s| ui_language::label(s).to_string())
            .collect::<Vec<_>>(),
    )?;
    if selection <= 0 {
        return Ok(());
    }
    if selection >= 29 {
        let (key, default, min, max) = [
            ("discoveryTimeoutMs", 2000, 200, 30000),
            ("discoveryRetries", 10, 0, 30),
            ("discoveryRetryMs", 5000, 0, 60000),
            ("processStopTimeoutMs", 5000, 100, 60000),
        ][selection as usize - 29];
        let initial = APP.with_borrow(|s| s.as_ref().unwrap().doc[key].as_u64().unwrap_or(default));
        let Some(text) = dialog::prompt(
            h,
            choices[selection as usize - 1],
            &format!("{min} – {max}"),
            &initial.to_string(),
        )?
        else {
            return Ok(());
        };
        let n = text
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|n| (min..=max).contains(n))
            .ok_or_else(|| format!("{min} – {max}"))?;
        APP.with_borrow_mut(|s| s.as_mut().unwrap().doc[key] = n.into());
        return Ok(());
    }
    let (key, values) = behavior_choice(selection as usize);
    let current = APP.with_borrow(|s| s.as_ref().unwrap().doc[key].clone());
    let labels = values
        .iter()
        .map(|x| {
            let label = if key == "absoluteMouseMode" {
                if *x == "true" {
                    "Absolute (desktop)"
                } else {
                    "Relative (games)"
                }
            } else {
                x
            };
            if current.as_str() == Some(x) || (!current.is_string() && current.to_string() == *x) {
                format!(
                    "{}  ({})",
                    ui_language::label(label),
                    ui_language::label("current")
                )
            } else {
                ui_language::label(label).to_string()
            }
        })
        .collect::<Vec<_>>();
    let index = choose_menu_item(h, &labels)?;
    if index <= 0 {
        return Ok(());
    }
    let value = values[index as usize - 1];
    set_behavior(h, key, value)
}
pub(super) fn set_behavior(h: HWND, key: &str, value: &str) -> Result<(), String> {
    if key == "absoluteMouseMode" {
        return APP.with_borrow_mut(|s| set_mouse_mode(h, s.as_mut().unwrap(), value == "true"));
    }
    APP.with_borrow_mut(|s| {
        let a = s.as_mut().unwrap();
        a.doc[key] = match key {
            "audioPolicy" | "launchWindow" | "hostKey" | "language" | "systemKeys" => value.into(),
            "reconnectDelaySeconds" | "discoveryIntervalSeconds" | "connectionTimeoutSeconds" => {
                value.parse::<u64>().unwrap().into()
            }
            _ => (value == "true").into(),
        };
        a.msg = "Workspace preference updated. Press S to save.".into();
        if key == "presetKeepConnections" {
            reconcile(a);
        }
    });
    Ok(())
}

// Old previews saved translated menu captions into these otherwise stable option fields.
pub fn repair_localized_settings(doc: &mut Value) {
    fn repair(options: &mut Value) {
        let Some(options) = options.as_object_mut() else {
            return;
        };
        for &(key, _, values) in OPTIONS {
            let Some(value) = options.get_mut(key) else {
                continue;
            };
            if let Some(text) = value.as_str()
                && !values.contains(&text)
                && let Some(canonical) = ui_language::stored_choice(text, values)
            {
                *value = canonical.into();
            }
        }
    }
    fn snapshot(doc: &mut Value) {
        if let Some(defaults) = doc.get_mut("defaults") {
            repair(defaults)
        }
        if let Some(panes) = doc.get_mut("panes").and_then(Value::as_array_mut) {
            for pane in panes {
                if let Some(options) = pane.get_mut("overrides") {
                    repair(options)
                }
            }
        }
    }
    snapshot(doc);
    if let Some(presets) = doc.get_mut("presets").and_then(Value::as_array_mut) {
        for preset in presets {
            snapshot(preset)
        }
    }
}

#[cfg(test)]
mod persisted_choice_tests {
    use super::*;
    #[test]
    fn previously_translated_choices_are_recovered_without_editing_user_names() {
        let mut doc = serde_json::json!({"defaults":{"video-decoder":"Forcer le décodage logiciel","resolution":"1600x900"},
           "panes":[{"name":"Automatique","overrides":{"video-codec":"Automatique"}}],
           "presets":[{"name":"Stéréo","defaults":{"audio-config":"Stéréo"},"panes":[]}]});
        repair_localized_settings(&mut doc);
        assert_eq!(doc["defaults"]["video-decoder"], "software");
        assert_eq!(doc["defaults"]["resolution"], "1600x900");
        assert_eq!(doc["panes"][0]["name"], "Automatique");
        assert_eq!(doc["panes"][0]["overrides"]["video-codec"], "auto");
        assert_eq!(doc["presets"][0]["defaults"]["audio-config"], "stereo");
        assert_eq!(doc["presets"][0]["name"], "Stéréo");
    }
}
