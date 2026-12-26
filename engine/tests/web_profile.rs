// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use moonlight_workspace::{fresh, load, save, web_profile};
use serde_json::json;

#[test]
fn v2_round_trip_preserves_legacy_and_unknown_fields() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("workspace.json");
    let mut doc = fresh();
    doc["panes"][0]["host"] = json!("studio");
    doc["panes"][0]["app"] = json!("Desktop");
    doc["panes"][0]["overrides"] = json!({"fps":60});
    save(&path, &doc).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    doc["panes"][0]["target"] =
        json!({"kind":"web","profileRef":"A","url":"https://example.test/","trustZone":"studio"});
    doc["extension"] = json!([42]);
    let mut preset = doc.clone();
    preset["id"] = json!("mixed");
    doc["presets"] = json!([preset]);
    let sibling = web_profile::promote(&path, &doc).unwrap();
    assert!(load(&sibling).is_err());
    assert!(web_profile::promote(&path, &doc).is_err());
    assert_eq!(web_profile::load(&path).unwrap(), doc);
    doc["extension"] = json!([43]);
    web_profile::save(&path, &doc).unwrap();
    assert_eq!(web_profile::load(&path).unwrap(), doc);
    let export = dir.path().join("compat.json");
    web_profile::export_legacy_copy(&doc, &export).unwrap();
    let exported = load(&export).unwrap();
    for p in [&exported["panes"][0], &exported["presets"][0]["panes"][0]] {
        assert!(p.get("target").is_none());
        assert_eq!(p["host"], "");
        assert_eq!(p["overrides"]["fps"], 60);
    }
    assert!(web_profile::export_legacy_copy(&doc, &path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn invalid_web_target_leaves_original_and_promoted_profile_intact() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("legacy.json");
    let mut doc = fresh();
    web_profile::promote(&path, &doc).unwrap();
    let before = std::fs::read(web_profile::sibling(&path).unwrap()).unwrap();
    for invalid in [
        "file:///demo",
        "https://user@example.test/",
        "https://example.test/?access_token=fixture",
    ] {
        doc["panes"][0]["target"] = json!({"kind":"web","url":invalid});
        assert!(web_profile::save(&path, &doc).is_err());
    }
    assert_eq!(
        before,
        std::fs::read(web_profile::sibling(&path).unwrap()).unwrap()
    );
}
