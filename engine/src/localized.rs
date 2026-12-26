// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use serde_json::Value;
use crate::preferences::OPTIONS;
use std::sync::LazyLock;
static CATALOG: LazyLock<
    std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
> = LazyLock::new(|| {
    serde_json::from_str(include_str!("legacy_locales.json")).expect("bundled locale data")
});
pub fn stored_choice<'a>(text: &str, choices: &'a [&str]) -> Option<&'a str> {
    let mut matched = choices.iter().copied().filter(|key| {
        CATALOG
            .values()
            .any(|catalog| catalog.get(*key).is_some_and(|s| s == text))
    });
    let first = matched.next()?;
    matched.next().is_none().then_some(first)
}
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
                && let Some(canonical) = stored_choice(text, values)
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