// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use moonlight_workspace::*;
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs,
    io::{self, Write},
    process::Command,
};
fn partition(doc: &Value, w: i32, h: i32, min: i32) {
    let s = scene(&doc["layout"], Rect { x: 0, y: 0, w, h }, min);
    let ids: HashSet<_> = s.panes.iter().map(|(id, _)| id).collect();
    assert_eq!(ids.len(), s.panes.len());
    let mut area = 0;
    for (i, (_, a)) in s.panes.iter().enumerate() {
        assert!(a.x >= 0 && a.y >= 0 && a.w >= 0 && a.h >= 0 && a.x + a.w <= w && a.y + a.h <= h);
        area += a.w * a.h;
        for (_, b) in &s.panes[..i] {
            assert!(
                a.w == 0
                    || b.w == 0
                    || a.h == 0
                    || b.h == 0
                    || a.x >= b.x + b.w
                    || b.x >= a.x + a.w
                    || a.y >= b.y + b.h
                    || b.y >= a.y + a.h
            );
        }
    }
    assert_eq!(area, w * h)
}
#[test]
fn geometry_and_depth() {
    let mut d = fresh();
    let b = edit(&mut d, "A", 'H').unwrap();
    edit(&mut d, &b, 'V').unwrap();
    let rect = Rect {
        x: 0,
        y: 0,
        w: 1000,
        h: 800,
    };
    let t = scene(&d["layout"], rect, 36);
    assert_eq!(
        t.panes[0].1,
        Rect {
            x: 0,
            y: 0,
            w: 500,
            h: 800
        }
    );
    assert_eq!(
        t.panes[2].1,
        Rect {
            x: 500,
            y: 400,
            w: 500,
            h: 400
        }
    );
    resize(&mut d["layout"], &[], 1, 500, 500, 220);
    assert_eq!(scene(&d["layout"], rect, 36).panes[0].1.w, 720);
    d["layout"]["sizes"] = json!([2147483647, 0]);
    for dpi in [96, 144, 192] {
        let min = 36 * dpi / 96;
        assert_eq!(scene(&d["layout"], rect, min).panes[1].1.w, min);
        for wh in [0, 1, 16, 800] {
            partition(&d, wh, wh, min)
        }
    }
    let mut d = fresh();
    let mut p = "A".to_string();
    for _ in 0..32 {
        p = edit(&mut d, &p, 'V').unwrap();
    }
    let before = d.clone();
    assert!(edit(&mut d, &p, 'H').is_err());
    assert_eq!(before, d);
}
#[test]
fn seeded_edits_round_trip() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("snapshot");
    for seed in 1..=32u64 {
        let mut state = seed;
        let mut d = fresh();
        let mut p = String::from("A");
        let mut catalog = HashSet::from([p.clone()]);
        for step in 0..96 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let cmd = ['H', 'V', 'M', 'R', 'X', 'P', 'L'][(state >> 32) as usize % 7];
            let before = d.clone();
            match edit(&mut d, &p, cmd) {
                Ok(q) => {
                    p = q;
                    if matches!(cmd, 'H' | 'V') {
                        assert!(catalog.insert(p.clone()), "seed {seed} step {step}");
                    }
                }
                Err(_) => assert_eq!(d, before),
            }
            assert_eq!(
                catalog,
                d["panes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| p["id"].as_str().unwrap().to_string())
                    .collect()
            );
            assert!(leaves(&d["layout"]).contains(&p));
            partition(&d, 799, 481, 36);
            if step % 17 == 0 {
                save(&path, &d).unwrap();
                let read = load(&path).unwrap();
                assert_eq!(d, read);
                d = read;
            }
        }
    }
}
#[test]
fn legacy_and_atomic_failure() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("source");
    let mut d = fresh();
    d["presets"] = json!([{"name":"original","panes":d["panes"],"layout":d["layout"]}]);
    d["unknown"] = json!({"key":"한글"});
    let original = d.to_string();
    fs::write(&path, &original).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded["presets"][0]["id"].is_string());
    assert_eq!(loaded["unknown"], d["unknown"]);
    let failed = atomic(&path, |f| {
        f.write_all(b"partial")?;
        Err(io::Error::other("injected before replace"))
    });
    assert!(failed.is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    for bad in [
        json!(1),
        json!([]),
        json!(null),
        json!({"version":0}),
        json!({"version":1,"layout":{"pane":"A"},"panes":[]}),
        json!({"version":1,"layout":{"pane":"A"},"panes":[{"id":"A"},{"id":"A"}]}),
    ] {
        fs::write(&path, bad.to_string()).unwrap();
        assert!(load(&path).is_err());
    }
    let mut d = loaded.clone();
    d["presets"]
        .as_array_mut()
        .unwrap()
        .push(loaded["presets"][0].clone());
    assert!(validate(&d).is_err());
}
#[test]
#[ignore = "Legacy Win32 UI only. Qt IME and focus tested externally."]
fn native_window_keyboard_ime_focus_and_import() {
    let temp = tempfile::tempdir().unwrap();
    let src = temp.path().join("old.json");
    let dst = temp.path().join("new.json");
    save(&src, &fresh()).unwrap();
    let original = fs::read(&src).unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_moonlight-workspace"))
        .arg("--import")
        .arg(&src)
        .arg("--profile")
        .arg(&dst)
        .arg("--smoke")
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(original, fs::read(src).unwrap());
    let d = load(&dst).unwrap();
    assert_eq!(leaves(&d["layout"]).len(), 3);
    assert!(
        d["presets"][0]["layout"]["sizes"][0].as_u64().unwrap()
            > d["presets"][0]["layout"]["sizes"][1].as_u64().unwrap()
    );
    assert_eq!(d["panes"][0]["name"], "한");
    assert_eq!(d["presets"].as_array().unwrap().len(), 1);
}
#[test]
fn multiway_restore_and_target_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let mut d = fresh();
    d["panes"] = json!([{"id":"A","host":"local","app":"Desktop","overrides":{"fps":"60"}},{"id":"B","target":{"kind":"web","url":"https://example.test","profileRef":"b","trustZone":"lab"}},{"id":"C","target":{"kind":"future","raw":true}}]);
    d["defaults"] = json!({"resolution":"1280x720"});
    for axis in ["horizontal", "vertical"] {
        d["layout"] = json!({"direction":axis,"children":[{"pane":"A"},{"pane":"B"},{"pane":"C"}],"sizes":[1,2,3]});
        let original = d["layout"].clone();
        let key = connection_key(&d, &d["panes"][0]);
        edit(&mut d, "B", 'M').unwrap();
        edit(&mut d, "A", 'M').unwrap();
        let out = tmp.path().join("work");
        save(&out, &d).unwrap();
        d = load(&out).unwrap();
        edit(&mut d, "C", 'R').unwrap();
        edit(&mut d, "A", 'R').unwrap();
        assert_eq!(d["layout"], original);
        assert_eq!(connection_key(&d, &d["panes"][0]), key);
        partition(&d, 1024, 768, 36);
    }
    let web = connection_key(&d, &d["panes"][1]);
    let stream = connection_key(&d, &d["panes"][0]);
    d["defaults"]["bitrate"] = json!("9000");
    d["panes"][1]["name"] = json!("new title");
    assert_eq!(web, connection_key(&d, &d["panes"][1]));
    assert_ne!(stream, connection_key(&d, &d["panes"][0]));
    d["panes"][1]["target"]["profileRef"] = json!("another");
    assert_ne!(web, connection_key(&d, &d["panes"][1]));
    assert_eq!(kind(&d["panes"][2]), "future");
}

#[test]
fn qt_host_export_imports_only_addresses_and_reports_pairing() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("hosts.ini");
    let dest = tmp.path().join("copy.json");
    std::fs::write(&src,"[hosts]\nsize=1\n1\\localaddress=192.0.2.20\n[hostsbackup]\nsize=2\n1\\hostname=Desk\n1\\manualaddress=::1\n1\\manualport=52090\n1\\srvcert=untrusted-fixture\n2\\localaddress=invalid\n").unwrap();
    let doc = moonlight_workspace::import_new(&src, &dest).unwrap();
    assert_eq!(doc["panes"][0]["host"], "[::1]:52090");
    assert_eq!(doc["migrationReport"]["skippedHostIndices"][0], 2);
    assert_eq!(doc["migrationReport"]["requiresPairing"][0], "Host1");
    assert!(
        !std::fs::read_to_string(&dest)
            .unwrap()
            .contains("untrusted-fixture")
    );
    assert!(moonlight_workspace::import_new(&src, &dest).is_err());
}

#[test]
fn import_preserves_promoted_workspace_without_base_file() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("original.json");
    let dest = tmp.path().join("standalone.json");
    save(&src, &fresh()).unwrap();
    let sibling = moonlight_workspace::web_profile::promote(&dest, &fresh()).unwrap();
    let original = fs::read(&sibling).unwrap();
    assert!(import_new(&src, &dest).is_err());
    assert_eq!(original, fs::read(sibling).unwrap());
    assert!(!dest.exists());
}

#[test]
fn legacy_preset_without_defaults_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("workspace.json");
    let mut doc = fresh();
    doc.as_object_mut().unwrap().remove("defaults");
    save(&file, &doc).unwrap();
    let mut doc = load(&file).unwrap();
    edit(&mut doc, "A", 'P').unwrap();
    save(&file, &doc).unwrap();
    let mut reopened = load(&file).unwrap();
    edit(&mut reopened, "A", 'L').unwrap();
    assert_eq!(reopened["presets"][0]["defaults"], json!({}));
}

#[test]
fn templates_reuse_targets_and_named_presets_restore_the_selected_snapshot() {
    let mut doc = fresh();
    apply_template(&mut doc, "A", 4).unwrap();
    let panes = doc["panes"].clone();
    resize(&mut doc["layout"], &[1], 1, 50, 50, 15);
    let rows = &doc["layout"]["children"];
    assert_eq!(rows[0]["sizes"], rows[1]["sizes"]);
    assert_ne!(rows[0]["sizes"][0], rows[0]["sizes"][1]);
    let grid = doc["layout"].clone();
    edit(&mut doc, "A", 'P').unwrap();
    let id = doc["activePreset"].as_str().unwrap().to_owned();
    for count in 1..=3 {
        apply_template(&mut doc, "A", count).unwrap();
        assert_eq!(leaves(&doc["layout"]).len(), count);
        assert_eq!(doc["panes"], panes);
    }
    edit(&mut doc, "A", 'P').unwrap();
    load_named_preset(&mut doc, "A", &id).unwrap();
    assert_eq!(doc["layout"], grid);
    let saved = doc.clone();
    assert!(load_named_preset(&mut doc, "A", "missing").is_err());
    assert_eq!(doc, saved);
}

#[test]
fn combined_qt_import_resolves_workspace_and_preset_hosts_without_trust() {
    let d = tempfile::tempdir().unwrap();
    let ini = d.path().join("Moonlight.ini");
    let src = d.path().join("workspace.json");
    let dest = d.path().join("new.json");
    let uuid = "00112233-4455-6677-8899-aabbccddeeff";
    fs::write(&ini, format!("[hosts]\nsize=1\n1\\uuid={uuid}\n1\\hostname=Desk\n1\\localaddress=192.0.2.3\n1\\srvcert=private-fixture\n")).unwrap();
    let mut doc = fresh();
    doc["panes"][0]["host"] = uuid.into();
    edit(&mut doc, "A", 'P').unwrap();
    save(&src, &doc).unwrap();
    let imported = import_with_hosts(&src, &dest, Some(&ini)).unwrap();
    assert_eq!(
        imported["presets"][0]["panes"][0]["host"],
        "192.0.2.3:47989"
    );
    assert_eq!(imported["panes"][0]["legacyHostId"], uuid);
    assert_eq!(imported["migrationReport"]["requiresPairing"], json!(["A"]));
    assert_eq!(load(&src).unwrap(), doc);
    assert!(
        !fs::read_to_string(&dest)
            .unwrap()
            .contains("private-fixture")
    );
}

#[test]
fn negotiated_stream_settings_honor_typed_and_qt_options() {
    let options = json!({"resolution":"1920x1080","fps":"60","bitrate":15000,"packet-size":"1200","audio-on-host":"true","video-decoder":"software","reverse-scroll-direction":true});
    let settings = stream_settings::StreamSettings::from_options(&options);
    let sdp = settings.announce();
    assert!(sdp.contains("clientViewportWd:1920\r\n") && sdp.contains("clientViewportHt:1080\r\n"));
    assert!(
        sdp.contains("maxFPS:60\r\n")
            && sdp.contains("configuredBitrateKbps:15000\r\n")
            && sdp.contains("packetSize:1200\r\n")
    );
    assert!(settings.host_audio && settings.reverse_scroll);
    let invalid = stream_settings::StreamSettings::from_options(
        &json!({"resolution":"999999x999999","packet-size":0,"fps":999}),
    );
    assert_eq!(
        (invalid.width, invalid.height, invalid.packet, invalid.fps),
        (1920, 1080, 1024, 60)
    );
}

#[test]
fn independent_dividers_transpose_visual_corners_and_restore_a_named_pane() {
    let mut d = fresh();
    apply_template(&mut d, "A", 4).unwrap();
    let ids = leaves(&d["layout"]);
    d["layout"]["sizes"] = json!([3, 2]);
    d["layout"]["children"][1]["sizes"] = json!([7, 4]);
    independent_four(&mut d, &ids[3], false).unwrap();
    assert_eq!(
        leaves(&d["layout"]),
        vec![
            ids[0].clone(),
            ids[2].clone(),
            ids[1].clone(),
            ids[3].clone()
        ]
    );
    assert_eq!(d["layout"]["sizes"], json!([7, 4]));
    independent_four(&mut d, &ids[3], true).unwrap();
    assert_eq!(leaves(&d["layout"]), ids);
    balance(&mut d["layout"]);
    moonlight_workspace::validate(&d).unwrap();
    assert_eq!(d["layout"]["sizes"], json!([1, 1]));
    apply_template(&mut d, &ids[0], 1).unwrap();
    restore_hidden(&mut d, &ids[0], &ids[3]).unwrap();
    assert_eq!(leaves(&d["layout"]), vec![ids[0].clone(), ids[3].clone()]);
    assert!(restore_hidden(&mut d, &ids[0], &ids[3]).is_err());
}

#[test]
fn export_workspace_preserves_source_and_refuses_collisions_in_both_formats() {
    use moonlight_workspace::{export_workspace, fresh, load, web_profile};
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("local.json");
    let doc = fresh();
    export_workspace(&base, &doc, false).unwrap();
    assert_eq!(load(&base).unwrap(), doc);
    assert!(export_workspace(&base, &doc, true).is_err());
    let mixed = temp.path().join("mixed.json");
    let mut web = doc.clone();
    web["panes"][0]["target"] = serde_json::json!({"kind":"web", "url":"http://127.0.0.1/"});
    export_workspace(&mixed, &web, true).unwrap();
    assert_eq!(web_profile::load(&mixed).unwrap(), web);
    assert!(export_workspace(&mixed, &doc, false).is_err());
    assert_eq!(load(&base).unwrap(), doc);
}

#[test]
fn qt_cache_preserves_app_visibility_and_direct_launch_without_trust() {
    let t = tempfile::tempdir().unwrap();
    let ini = t.path().join("host.ini");
    std::fs::write(
        &ini,
        r"[General]
language=17
[hosts]
size=1
1\localaddress=127.0.0.1
1\apps\size=2
1\apps\1\id=7
1\apps\1\name=Desktop
1\apps\1\directlaunch=true
1\apps\2\id=8
1\apps\2\name=Editor
1\apps\2\hidden=true
1\apps\2\password=never-import-this
",
    )
    .unwrap();
    let doc = moonlight_workspace::import_new(&ini, &t.path().join("out.json")).unwrap();
    assert_eq!(
        doc["cachedApplications"]["127.0.0.1:47989"],
        serde_json::json!([[7, "Desktop"], [8, "Editor"]])
    );
    assert_eq!(
        doc["applicationPreferences"]["127.0.0.1:47989"],
        serde_json::json!({"direct":7,"hidden":[8]})
    );
    assert_eq!(doc["language"], moonlight_workspace::languages::NAMES[17]);
    assert_eq!(moonlight_workspace::languages::CODES[17], "zh_tw");
    assert!(!doc.to_string().contains("never-import-this"));
}

#[test]
fn explicit_bitrate_limit_applies_after_merging_pane_options() {
    let mut doc = moonlight_workspace::fresh();
    doc["panes"][0]["overrides"] = serde_json::json!({"bitrate":"310000"});
    for (value, expected) in [
        (serde_json::Value::Null, 310000),
        (true.into(), 310000),
        (false.into(), 150000),
    ] {
        doc["unlockBitrate"] = value;
        let key = moonlight_workspace::connection_key(&doc, &doc["panes"][0]);
        assert_eq!(key[5]["bitrate"], expected.to_string());
    }
}

#[test]
fn named_preset_restores_visible_focus_and_handles_legacy_snapshots() {
    let mut doc = fresh();
    apply_template(&mut doc, "A", 4).unwrap();
    let panes = leaves(&doc["layout"]);
    let focus = panes[2].clone();
    edit(&mut doc, &focus, 'P').unwrap();
    let id = doc["activePreset"].as_str().unwrap().to_owned();
    assert_eq!(load_named_preset(&mut doc, "A", &id).unwrap(), focus);
    doc["presets"][0].as_object_mut().unwrap().remove("activePane");
    assert_eq!(load_named_preset(&mut doc, &panes[1], &id).unwrap(), panes[1]);
    doc["presets"][0]["activePane"] = "missing".into();
    assert_eq!(load_named_preset(&mut doc, &focus, &id).unwrap(), focus);
}

