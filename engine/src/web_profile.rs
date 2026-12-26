// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! The editor retains its v1 in-memory contract. A distinct v2 file protects legacy clients.
use super::{Result, V, json, load_version, staged, validate};
use std::{
    io,
    path::{Path, PathBuf},
};

pub fn sibling(legacy: &Path) -> Result<PathBuf> {
    let mut name = legacy
        .file_name()
        .ok_or("missing legacy file name")?
        .to_owned();
    name.push(".web-v2.json");
    Ok(legacy.with_file_name(name))
}

/// Opens the previously promoted profile. Select this only for the v2 preference.
pub fn load(legacy: &Path) -> Result<V> {
    let profile = load_version(&sibling(legacy)?, 2)?;
    validate_targets(&profile)?;
    Ok(profile)
}

/// First promotion never replaces a previous migration or writes the source.
pub fn promote(legacy: &Path, edited: &V) -> Result<PathBuf> {
    persist(legacy, edited, false)
}

/// Updates the sibling selected by the v2 preference.
pub fn save(legacy: &Path, edited: &V) -> Result<PathBuf> {
    persist(legacy, edited, true)
}

fn persist(legacy: &Path, edited: &V, replace: bool) -> Result<PathBuf> {
    validate(edited)?;
    validate_targets(edited)?;
    let target = sibling(legacy)?;
    let mut disk = edited.clone();
    disk["version"] = json!(2);
    staged(
        &target,
        |f| serde_json::to_writer_pretty(f, &disk).map_err(io::Error::other),
        replace,
    )
    .map_err(|e| e.to_string())?;
    Ok(target)
}

pub fn export_legacy_copy(document: &V, destination: &Path) -> Result<()> {
    validate(document)?;
    let mut copy = document.clone();
    fn clear_web(snapshot: &mut V) {
        if let Some(panes) = snapshot["panes"].as_array_mut() {
            for pane in panes {
                if super::kind(pane) == "web" {
                    pane.as_object_mut().unwrap().remove("target");
                    pane["host"] = json!("");
                    pane["app"] = json!("");
                }
            }
        }
    }
    clear_web(&mut copy);
    if let Some(presets) = copy["presets"].as_array_mut() {
        for preset in presets {
            clear_web(preset);
        }
    }
    staged(
        destination,
        |f| serde_json::to_writer_pretty(f, &copy).map_err(io::Error::other),
        false,
    )
    .map_err(|e| e.to_string())
}

pub fn validate_targets(profile: &V) -> Result<()> {
    for snapshot in
        std::iter::once(profile).chain(profile["presets"].as_array().into_iter().flatten())
    {
        for pane in snapshot["panes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|p| super::kind(p) == "web")
        {
            let url = url::Url::parse(pane["target"]["url"].as_str().unwrap_or(""))
                .map_err(|_| "invalid web target")?;
            if !matches!(url.scheme(), "http" | "https")
                || url.host().is_none()
                || url.password().is_some()
                || !url.username().is_empty()
                || url.fragment().is_some_and(|f| f.contains("access_token="))
                || url.query_pairs().any(|(name, _)| {
                    matches!(
                        name.to_ascii_lowercase().as_str(),
                        "access_token"
                            | "id_token"
                            | "refresh_token"
                            | "token"
                            | "password"
                            | "api_key"
                            | "authorization"
                    )
                })
            {
                return Err("expected a credential-free HTTP(S) start URL".into());
            }
        }
    }
    Ok(())
}
