// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use serde_json::{Value as V, json};
use std::{
    collections::HashSet,
    io::{self, Write},
    path::Path,
};
type Result<T> = std::result::Result<T, String>;
fn array(v: &V) -> Result<&Vec<V>> {
    v.as_array().ok_or("expected array".into())
}
fn id(v: &V) -> Result<&str> {
    v.as_str()
        .filter(|s| !s.is_empty())
        .ok_or("empty ID".into())
}
pub fn fresh() -> V {
    json!({"version":1,"defaults":{},"layout":{"pane":"A"},"panes":[{"id":"A"}],"presets":[]})
}
/// Keep duplicate saved names distinguishable even when two layouts have the same size.
pub fn preset_label(presets: &V, preset: &V, unit: impl FnOnce(usize) -> &'static str) -> String {
    let id = preset["id"].as_str().unwrap_or_default();
    let name = preset["name"].as_str().unwrap_or(id);
    let duplicate = presets.as_array().into_iter().flatten().any(|p| {
        p["id"] != preset["id"] && p["name"].as_str().or(p["id"].as_str()) == Some(name)
    });
    if duplicate {
        let count = leaves(&preset["layout"]).len();
        format!("{name} · {count} {} · {id}", unit(count))
    } else {
        name.to_owned()
    }
}
fn check_tree(n: &V, depth: usize, ids: &HashSet<&str>, used: &mut HashSet<String>) -> Result<()> {
    if depth > 32 {
        return Err("depth exceeds 32".into());
    }
    if let Some(v) = n.get("pane") {
        let p = id(v)?;
        if !ids.contains(p) || !used.insert(p.to_owned()) || n.get("children").is_some() {
            return Err("invalid pane reference".into());
        }
        return Ok(());
    }
    let c = array(&n["children"])?;
    if c.len() < 2 || !matches!(n["direction"].as_str(), Some("horizontal" | "vertical")) {
        return Err("invalid split".into());
    }
    if let Some(s) = n.get("sizes") {
        let w = array(s)?;
        if w.len() != c.len()
            || w.iter()
                .any(|x| x.as_u64().is_none_or(|a| a > i32::MAX as u64))
        {
            return Err("invalid sizes".into());
        }
    }
    for child in c {
        check_tree(child, depth + 1, ids, used)?
    }
    Ok(())
}
fn check_snapshot(v: &V) -> Result<()> {
    if v.get("defaults").is_some_and(|d| !d.is_object()) {
        return Err("invalid defaults".into());
    }
    let mut ids = HashSet::new();
    let panes = array(&v["panes"])?;
    if panes.len() > 128 {
        return Err("pane limit".into());
    }
    for p in panes {
        if !ids.insert(id(&p["id"])?) {
            return Err("duplicate pane".into());
        }
    }
    check_tree(&v["layout"], 0, &ids, &mut HashSet::new())
}
pub fn validate(v: &V) -> Result<()> {
    if v["version"] != 1 {
        return Err("unsupported workspace version".into());
    }
    mappings::validate_doc(v)?;
    check_snapshot(v)?;
    if let Some(ps) = v.get("presets") {
        let ps = array(ps)?;
        let mut ids = HashSet::new();
        if ps.len() > 64 {
            return Err("preset limit".into());
        }
        for p in ps {
            check_snapshot(p)?;
            if !ids.insert(id(&p["id"])?) {
                return Err("duplicate preset".into());
            }
        }
    }
    Ok(())
}
pub mod workspace_view;
pub mod languages;
pub mod preferences;
pub mod localized;
mod qt_import;
pub mod web_profile;

pub fn load(path: &Path) -> Result<V> {
    let doc = load_version(path, 1)?;
    // The same target policy applies before the first render and on import.
    web_profile::validate_targets(&doc)?;
    Ok(doc)
}
fn load_version(path: &Path, version: u64) -> Result<V> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    if f.metadata().map_err(|e| e.to_string())?.len() > 8 * 1024 * 1024 {
        return Err("workspace exceeds size limit".into());
    }
    let mut v: V = serde_json::from_reader(f).map_err(|e| e.to_string())?;
    if v["version"].as_u64() != Some(version) {
        return Err("unsupported workspace version".into());
    }
    v["version"] = json!(1);
    if let Some(ps) = v.get_mut("presets").and_then(V::as_array_mut) {
        let mut ids: HashSet<String> = ps
            .iter()
            .filter_map(|p| p["id"].as_str().map(String::from))
            .collect();
        for p in ps {
            if p.is_object() && p["id"].as_str().unwrap_or("").is_empty() {
                let n = unique("preset", &ids);
                ids.insert(n.clone());
                p["id"] = json!(n)
            }
        }
    }
    validate(&v)?;
    Ok(v)
}
/// Export an independent workspace without replacing a prior profile or its browser sibling.
pub fn export_workspace(path: &Path, doc: &V, with_browser: bool) -> Result<()> {
    validate(doc)?;
    if path.try_exists().map_err(|e| e.to_string())?
        || web_profile::sibling(path)?
            .try_exists()
            .map_err(|e| e.to_string())?
    {
        return Err("Choose a new workspace filename".into());
    }
    if with_browser {
        web_profile::promote(path, doc)?;
        return Ok(());
    }
    staged(
        path,
        |f| serde_json::to_writer_pretty(f, doc).map_err(io::Error::other),
        false,
    )
    .map_err(|e| e.to_string())
}
pub fn save(path: &Path, v: &V) -> Result<()> {
    validate(v)?;
    atomic(path, |f| {
        serde_json::to_writer_pretty(f, v).map_err(io::Error::other)
    })
    .map_err(|e| e.to_string())
}
pub fn import_new(src: &Path, dest: &Path) -> Result<V> {
    import_with_hosts(src, dest, None)
}
pub fn import_with_hosts(src: &Path, dest: &Path, hosts: Option<&Path>) -> Result<V> {
    if web_profile::sibling(dest)?
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        return Err(
            "A web workspace already uses this profile name. Choose a new destination.".into(),
        );
    }
    let mut snapshot = if src
        .extension()
        .is_some_and(|v| v.eq_ignore_ascii_case("ini"))
    {
        if hosts.is_some() {
            return Err("--qt-hosts accompanies a workspace JSON import".into());
        }
        qt_import::load_hosts(src)?
    } else {
        let mut document = load(src)?;
        if let Some(hosts) = hosts {
            qt_import::resolve_hosts(&mut document, hosts)?;
        }
        document
    };
    localized::repair_localized_settings(&mut snapshot);
    staged(
        dest,
        |f| serde_json::to_writer_pretty(f, &snapshot).map_err(io::Error::other),
        false,
    )
    .map_err(|e| e.to_string())?;
    Ok(snapshot)
}
pub fn atomic(
    path: &Path,
    write: impl FnOnce(&mut std::fs::File) -> io::Result<()>,
) -> io::Result<()> {
    staged(path, write, true)
}
fn staged(
    path: &Path,
    write: impl FnOnce(&mut std::fs::File) -> io::Result<()>,
    replace: bool,
) -> io::Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )?;
    write(tmp.as_file_mut())?;
    if tmp.as_file().metadata()?.len() > 8 * 1024 * 1024 {
        return Err(io::Error::other("profile exceeds size limit"));
    }
    tmp.flush()?;
    tmp.as_file().sync_all()?;
    if replace {
        tmp.persist(path)?;
    } else {
        tmp.persist_noclobber(path)?;
    }
    Ok(())
}
fn unique(prefix: &str, ids: &HashSet<String>) -> String {
    (1..)
        .map(|i| format!("{prefix}{i}"))
        .find(|s| !ids.contains(s))
        .unwrap()
}
pub fn leaves(n: &V) -> Vec<String> {
    if let Some(p) = n["pane"].as_str() {
        vec![p.into()]
    } else {
        n["children"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(leaves)
            .collect()
    }
}
fn replace(n: &mut V, from: &str, to: &V) -> bool {
    if n["pane"] == from {
        *n = to.clone();
        true
    } else {
        n.get_mut("children")
            .and_then(V::as_array_mut)
            .is_some_and(|c| c.iter_mut().any(|x| replace(x, from, to)))
    }
}
fn detach(n: &mut V, p: &str) -> bool {
    let Some(c) = n.get_mut("children").and_then(V::as_array_mut) else {
        return false;
    };
    if let Some(i) = c.iter().position(|x| x["pane"] == p) {
        c.remove(i);
        if c.len() == 1 {
            *n = c[0].clone()
        } else if let Some(w) = n.get_mut("sizes").and_then(V::as_array_mut) {
            w.remove(i);
        }
        true
    } else {
        c.iter_mut().any(|x| detach(x, p))
    }
}
/// Apply a layout to existing visible panes first, then hidden panes.
pub fn apply_template(doc: &mut V, focus: &str, count: usize) -> Result<String> {
    if !(1..=4).contains(&count) {
        return Err("Unknown layout template".into());
    }
    let mut draft = doc.clone();
    let mut ids = leaves(&draft["layout"]);
    let panes = draft["panes"].as_array_mut().ok_or("invalid pane list")?;
    for pane in panes.iter() {
        let id = pane["id"].as_str().ok_or("invalid pane ID")?;
        if !ids.iter().any(|existing| existing == id) {
            ids.push(id.to_owned());
        }
    }
    while ids.len() < count {
        let id = unique("pane", &ids.iter().cloned().collect());
        panes.push(json!({"id": id}));
        ids.push(id);
    }
    let leaf = |i: usize| json!({"pane": ids[i]});
    let split = |dir: &str, a: V, b: V| json!({"direction":dir, "children":[a,b]});
    let mut layout = match count {
        1 => leaf(0),
        2 => split("horizontal", leaf(0), leaf(1)),
        3 => split("horizontal", leaf(0), split("vertical", leaf(1), leaf(2))),
        _ => split(
            "vertical",
            split("horizontal", leaf(0), leaf(1)),
            split("horizontal", leaf(2), leaf(3)),
        ),
    };
    if count == 4 {
        layout["grid"] = true.into();
    }
    let selected = ids[..count]
        .iter()
        .find(|id| *id == focus)
        .unwrap_or(&ids[0])
        .clone();
    draft["layout"] = layout;
    draft["activePane"] = json!(selected);
    draft.as_object_mut().unwrap().remove("nativeRestoreStack");
    validate(&draft)?;
    *doc = draft;
    Ok(selected)
}
pub fn edit(v: &mut V, focus: &str, cmd: char) -> Result<String> {
    edit_with_preset(v, focus, cmd, None)
}

pub fn load_named_preset(v: &mut V, focus: &str, id: &str) -> Result<String> {
    edit_with_preset(v, focus, 'L', Some(id))
}

fn edit_with_preset(v: &mut V, focus: &str, cmd: char, preset_id: Option<&str>) -> Result<String> {
    let mut d = v.clone();
    if !matches!(cmd, 'M' | 'R' | 'P') {
        d.as_object_mut()
            .ok_or("invalid workspace")?
            .remove("nativeRestoreStack");
    }
    let visible = leaves(&d["layout"]);
    let i = visible
        .iter()
        .position(|s| s == focus)
        .ok_or("stale focus")?;
    let next = visible[(i + 1) % visible.len()].clone();
    let mut selected = focus.to_owned();
    match cmd {
        'R' if d["nativeRestoreStack"]
            .as_array()
            .and_then(|s| s.last())
            .is_some_and(|s| s["after"] == d["layout"]) =>
        {
            let snapshot = d["nativeRestoreStack"]
                .as_array_mut()
                .unwrap()
                .pop()
                .unwrap();
            selected = id(&snapshot["pane"])?.to_owned();
            d["layout"] = snapshot["before"].clone();
            if !leaves(&d["layout"]).contains(&selected) {
                return Err("invalid restore selection".into());
            }
        }
        'H' | 'V' | 'R' => {
            let all = array(&d["panes"])?;
            let ids = all
                .iter()
                .map(|p| p["id"].as_str().unwrap().to_owned())
                .collect();
            let pane = if cmd == 'R' {
                all.iter()
                    .map(|p| p["id"].as_str().unwrap())
                    .find(|p| !visible.iter().any(|s| s == p))
                    .ok_or("no detached pane")?
                    .to_owned()
            } else {
                let p = unique("P", &ids);
                d["panes"].as_array_mut().unwrap().push(json!({"id":p}));
                p
            };
            replace(
                &mut d["layout"],
                focus,
                &json!({"direction":if cmd=='V'{"vertical"}else{"horizontal"},"children":[{"pane":focus},{"pane":pane}],"sizes":[1,1]}),
            );
            selected = pane;
        }
        'M' => {
            if !detach(&mut d["layout"], focus) {
                return Err("last pane".into());
            }
            let item = json!({"before":v["layout"],"after":d["layout"],"pane":focus});
            if !d["nativeRestoreStack"].is_array() {
                d["nativeRestoreStack"] = json!([])
            }
            let stack = d["nativeRestoreStack"].as_array_mut().unwrap();
            if stack.last().is_some_and(|s| s["after"] != v["layout"]) {
                stack.clear();
            }
            stack.push(item);
            selected = next;
        }
        'X' => {
            swap(&mut d["layout"], focus, &next);
        }
        'P' => {
            if d.get("presets").is_none() {
                d["presets"] = json!([])
            }
            let ps = array(&d["presets"])?;
            let key = unique(
                "preset",
                &ps.iter()
                    .map(|p| p["id"].as_str().unwrap().into())
                    .collect(),
            );
            let p = json!({"id":key,"name":key,"activePane":focus,"layout":d["layout"],"panes":d["panes"],"defaults":d.get("defaults").cloned().unwrap_or_else(||json!({})),"audioPolicy":d["audioPolicy"]});
            d["presets"].as_array_mut().unwrap().push(p);
            d["activePreset"] = json!(key);
        }
        'L' => {
            let ps = array(&d["presets"])?;
            if ps.is_empty() {
                return Err("no presets".into());
            }
            let k = if let Some(id) = preset_id {
                ps.iter()
                    .position(|p| p["id"] == id)
                    .ok_or("Preset was removed")?
            } else {
                ps.iter()
                    .position(|p| p["id"] == d["activePreset"])
                    .map_or(0, |i| (i + 1) % ps.len())
            };
            let p = ps[k].clone();
            let mut panes = p["panes"].clone();
            for old in array(&d["panes"])? {
                if !array(&panes)?.iter().any(|q| q["id"] == old["id"]) {
                    panes.as_array_mut().unwrap().push(old.clone())
                }
            }
            d["panes"] = panes;
            d["layout"] = p["layout"].clone();
            if let Some(opts) = p["defaults"].as_object() {
                for (k, v) in opts {
                    d["defaults"][k] = v.clone()
                }
            }
            if p["audioPolicy"].is_string() {
                d["audioPolicy"] = p["audioPolicy"].clone()
            }
            d["activePreset"] = p["id"].clone();
            let restored = leaves(&d["layout"]);
            selected = restored.iter()
                .find(|id| p["activePane"] == id.as_str())
                .or_else(|| restored.iter().find(|id| id.as_str() == focus))
                .unwrap_or(&restored[0])
                .clone();
        }
        _ => return Err("unknown command".into()),
    }
    d["activePane"] = json!(selected);
    validate(&d)?;
    *v = d;
    Ok(selected)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Rect {
    pub fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}
/// The rendered video and absolute pointer share the same physical pixels.
/// The caller has already removed the title; reserve the existing one-pixel edge.
pub fn video_rect(slot: Rect, width: i32, height: i32, stretch: bool) -> Rect {
    video_fit(slot, width, height, if stretch { "stretch" } else { "contain" })
}
/// Inner slot minus the one-pixel edge: the part of the pane that may show video.
pub fn video_area(slot: Rect) -> Rect {
    Rect { x: slot.x + 1, y: slot.y + 1, w: (slot.w - 2).max(0), h: (slot.h - 2).max(0) }
}
/// Destination of the whole frame. For "cover" (and "auto" when the crop is small)
/// it extends past the slot; clip drawing and input to `video_area`.
pub fn video_fit(slot: Rect, width: i32, height: i32, fit: &str) -> Rect {
    let mut r = video_area(slot);
    if fit == "stretch" || r.w == 0 || r.h == 0 || width <= 0 || height <= 0 {
        return r;
    }
    let (w, h) = (i64::from(width), i64::from(height));
    let wide = i64::from(r.w) * h > i64::from(r.h) * w; // slot is wider than the video
    let cover = match fit {
        "cover" => true,
        // Crop at most a fifth of the picture; otherwise keep every pixel visible.
        "auto" => {
            let (num, den) = if wide { (i64::from(r.h) * w, i64::from(r.w) * h) }
                             else { (i64::from(r.w) * h, i64::from(r.h) * w) };
            num * 5 >= den * 4
        }
        _ => false,
    };
    if wide != cover {
        let fitted = (i64::from(r.h) * w / h).max(1) as i32;
        r.x += (r.w - fitted) / 2;
        r.w = fitted;
    } else {
        let fitted = (i64::from(r.w) * h / w).max(1) as i32;
        r.y += (r.h - fitted) / 2;
        r.h = fitted;
    }
    r
}

/// Position packets use inclusive maxima. Both edge pixels must be reachable.
pub fn video_position(r: Rect, x: i32, y: i32) -> Option<(i16, i16)> {
    video_position_in(r, r, x, y)
}
/// `full` is the frame destination, `visible` the clipped part that accepts input.
pub fn video_position_in(r: Rect, visible: Rect, x: i32, y: i32) -> Option<(i16, i16)> {
    let axis = |n: i32, size: i32, max: i64| {
        let last = i64::from((size - 1).max(1));
        ((i64::from(n) * max + last / 2) / last) as i16
    };
    (r.contains(x, y) && visible.contains(x, y)).then(|| (axis(x - r.x, r.w, 1279), axis(y - r.y, r.h, 719)))
}

#[test]
fn cover_fills_the_slot_and_maps_the_visible_edges() {
    let slot = Rect { x: 0, y: 0, w: 1202, h: 482 }; // wide preview pane, 16:9 stream
    let a = video_area(slot);
    let full = video_fit(slot, 1920, 1080, "cover");
    assert_eq!(full.w, a.w);
    assert!(full.h > a.h);
    assert_eq!(video_position_in(full, a, a.x, a.y).map(|p| p.0), Some(0));
    let (_, y) = video_position_in(full, a, a.x, a.y).unwrap();
    assert!(y > 50 && y < 150); // top rows are cropped
    assert!(video_position_in(full, a, a.x, a.y + a.h).is_none());
    // auto crops only a little: 16:10 fills, ultrawide keeps the whole picture
    let near = video_fit(Rect { x: 0, y: 0, w: 1602, h: 1002 }, 1920, 1080, "auto");
    assert_eq!(near.h, 1000);
    assert_eq!(video_fit(slot, 1920, 1080, "auto").h, a.h);
}

#[test]
fn pointer_outside_the_frame_is_ignored_even_when_visible_is_larger() {
    let frame = Rect { x: 100, y: 100, w: 640, h: 360 };
    let slot = Rect { x: 0, y: 0, w: 1000, h: 800 }; // letterboxed
    assert!(video_position_in(frame, slot, 50, 300).is_none());
    assert!(video_position_in(frame, slot, 300, 50).is_none());
    assert!(video_position_in(frame, slot, 740, 300).is_none());
    assert_eq!(video_position_in(frame, slot, 100, 100), Some((0, 0)));
}

#[test]
fn video_aspect_and_pointer_share_inclusive_edges() {
    for dpi in [96, 120, 144] {
        for (width, height) in [(626,589), (1100,280), (1,1), (0,0)] {
            let slot = Rect{x:23,y:42*dpi/96,w:width*dpi/96,h:height*dpi/96};
            for stretch in [false,true] {
                let r = video_rect(slot,640,360,stretch);
                assert!(video_position(r,r.x-1,r.y).is_none());
                assert!(video_position(r,r.x,r.y+r.h).is_none());
                if r.w > 1 && r.h > 1 {
                    assert_eq!(video_position(r,r.x,r.y),Some((0,0)));
                    assert_eq!(video_position(r,r.x+r.w-1,r.y+r.h-1),Some((1279,719)));
                    if stretch {assert_eq!((r.w,r.h),(slot.w-2,slot.h-2));}
                    else {assert!((r.w*9-r.h*16).abs() < 16);}
                }
            }
        }
    }
}

#[derive(Default)]
pub struct Scene {
    pub panes: Vec<(String, Rect)>,
    pub bars: Vec<(Vec<usize>, usize, bool, Rect, i32, i32)>,
}
fn horizontal(n: &V) -> bool {
    n["direction"] == "horizontal"
}
fn units(n: &V, h: bool) -> i32 {
    n["children"].as_array().map_or(1, |c| {
        let sizes = c.iter().map(|v| units(v, h));
        if horizontal(n) == h {
            sizes.sum()
        } else {
            sizes.max().unwrap_or(1)
        }
    })
}
pub fn scene(n: &V, r: Rect, min: i32) -> Scene {
    let mut s = Scene::default();
    layout(n, r, min, &mut vec![], &mut s);
    s
}
fn layout(n: &V, r: Rect, min: i32, path: &mut Vec<usize>, out: &mut Scene) {
    if let Some(id) = n["pane"].as_str() {
        out.panes.push((id.into(), r));
        return;
    }
    let c = n["children"].as_array().unwrap();
    let h = horizontal(n);
    let extent = if h { r.w } else { r.h };
    let mut left = extent;
    let mut need = units(n, h);
    let mut weights: Vec<i64> = (0..c.len())
        .map(|i| n["sizes"][i].as_i64().unwrap_or(1).max(1))
        .collect();
    let mut sum: i64 = weights.iter().sum();
    let mut prev = 0;
    for (i, (child, w)) in c.iter().zip(weights.drain(..)).enumerate() {
        let u = units(child, h);
        let len = if left < need * min {
            left * u / need
        } else {
            (((left as i64 * w + sum / 2) / sum) as i32).clamp(u * min, left - (need - u) * min)
        };
        let offset = extent - left;
        let mut a = r;
        if h {
            a.x += offset;
            a.w = len
        } else {
            a.y += offset;
            a.h = len
        }
        if i > 0 {
            let mut bar = r;
            if h {
                bar.x += offset - 2;
                bar.w = 5
            } else {
                bar.y += offset - 2;
                bar.h = 5
            }
            out.bars.push((path.clone(), i, h, bar, prev, len));
        }
        path.push(i);
        layout(child, a, min, path, out);
        path.pop();
        left -= len;
        sum -= w;
        need -= u;
        prev = len;
    }
}
pub fn resize(n: &mut V, path: &[usize], i: usize, a: i32, b: i32, delta: i32) {
    // Both row dividers share one horizontal coordinate in an aligned grid.
    if path.len() == 1
        && n["grid"] == true
        && i == 1
        && n["children"].as_array().is_some_and(|rows| {
            rows.len() == 2
                && rows.iter().all(|r| {
                    r["direction"] == "horizontal"
                        && r["children"].as_array().is_some_and(|c| c.len() == 2)
                })
        })
    {
        for row in n["children"].as_array_mut().unwrap() {
            resize(row, &[], i, a, b, delta);
        }
        return;
    }
    let mut node = n;
    for &k in path {
        node = &mut node["children"][k]
    }
    if a < 1 || b < 1 {
        return;
    }
    let len = a + b;
    let changed = (a + delta).clamp(1, len - 1);
    let count = node["children"].as_array().unwrap().len();
    let ws: Vec<_> = (0..count)
        .map(|k| node["sizes"][k].as_f64().unwrap_or(1.).max(1.))
        .collect();
    let pair = ws[i - 1] + ws[i];
    let mut sizes = ws;
    sizes[i - 1] = pair * f64::from(changed) / f64::from(len);
    sizes[i] = pair - sizes[i - 1];
    let max = sizes.iter().cloned().fold(1., f64::max);
    node["sizes"] = json!(
        sizes
            .iter()
            .map(|x| (x / max * 1_000_000.).round().max(1.) as i32)
            .collect::<Vec<_>>()
    )
}
pub fn kind(p: &V) -> &str {
    p["target"]["kind"].as_str().unwrap_or("stream")
}

pub mod platform;
pub mod session;

pub mod clipboard;
pub mod control;
pub mod discovery;
pub mod input;
mod media;
pub mod playback;
mod rtsp;
pub mod stream_settings;
pub mod hdr;
#[cfg(windows)]
pub mod hdr_output;

pub mod presentation;
pub fn swap(n: &mut V, a: &str, b: &str) {
    if n["pane"] == a {
        n["pane"] = json!(b)
    } else if n["pane"] == b {
        n["pane"] = json!(a)
    } else if let Some(c) = n.get_mut("children").and_then(V::as_array_mut) {
        for child in c {
            swap(child, a, b)
        }
    }
}

pub fn connection_key(doc: &V, p: &V) -> V {
    if kind(p) == "web" {
        return json!([
            "web",
            p["target"]["url"],
            p["target"]["trustZone"],
            p["target"]["profileRef"]
        ]);
    }
    let mut opts = doc["defaults"].as_object().cloned().unwrap_or_default();
    if let Some(overrides) = p["overrides"].as_object() {
        opts.extend(overrides.clone())
    }
    // A missing key preserves the effective bitrate of profiles from earlier previews.
    if doc["unlockBitrate"] == false
        && let Some(bitrate) = opts.get("bitrate")
        && bitrate
            .as_u64()
            .or_else(|| bitrate.as_str()?.parse().ok())
            .is_some_and(|rate| rate > 150000)
    {
        opts.insert("bitrate".into(), "150000".into());
    }
    if let Some(grace) = doc["processStopTimeoutMs"].as_u64() {
        opts.insert(
            "processStopTimeoutMs".into(),
            grace.clamp(100, 60000).into(),
        );
    }
    // On unless switched off, as in the old client.
    if doc["controllerInput"] != false {
        opts.insert("controller-input".into(), true.into());
    }
    if doc["forceGamepad"] == true {
        opts.insert("force-gamepad".into(), true.into());
    }
    json!([
        kind(p),
        p["target"],
        p["host"],
        p["app"],
        // Keep an omitted timeout distinct from a user-selected three seconds.
        doc["connectionTimeoutSeconds"].as_i64(),
        opts
    ])
}
pub fn independent_four(doc: &mut V, focus: &str, rows: bool) -> Result<()> {
    let layout = &doc["layout"];
    let children = array(&layout["children"]).map_err(|_| "Use a four-pane grid first")?;
    let axis = if rows { "vertical" } else { "horizontal" };
    let other = if rows { "horizontal" } else { "vertical" };
    if children.len() != 2
        || children.iter().any(|c| {
            c["direction"] == layout["direction"]
                || !c["children"]
                    .as_array()
                    .is_some_and(|cc| cc.len() == 2 && cc.iter().all(|p| p["pane"].is_string()))
        })
    {
        return Err("Independent dividers require a two-by-two layout".into());
    }
    if layout["direction"] == axis {
        doc["layout"].as_object_mut().unwrap().remove("grid");
        return Ok(());
    }
    let weights = |n: &V| {
        n["sizes"]
            .as_array()
            .filter(|v| v.len() == 2)
            .map(|v| json!(v))
            .unwrap_or(json!([1, 1]))
    };
    let reference = usize::from(leaves(&children[1]).iter().any(|p| p == focus));
    let transposed = (0..2)
        .map(|i: usize| {
            json!({"direction":other,"sizes":weights(layout),
        "children":[children[0]["children"][i],children[1]["children"][i]]})
        })
        .collect::<Vec<_>>();
    doc["layout"] =
        json!({"direction":axis,"sizes":weights(&children[reference]),"children":transposed});
    Ok(())
}
pub fn restore_hidden(doc: &mut V, focus: &str, id: &str) -> Result<()> {
    let visible = leaves(&doc["layout"]);
    if visible.iter().any(|p| p == id)
        || !visible.iter().any(|p| p == focus)
        || !array(&doc["panes"])?.iter().any(|p| p["id"] == id)
    {
        return Err("Select a hidden pane and a visible destination".into());
    }
    let mut draft = doc.clone();
    replace(
        &mut draft["layout"],
        focus,
        &json!({"direction":"horizontal","children":[{"pane":focus},{"pane":id}]}),
    );
    draft.as_object_mut().unwrap().remove("nativeRestoreStack");
    draft["activePane"] = json!(id);
    validate(&draft)?;
    *doc = draft;
    Ok(())
}
pub fn balance(layout: &mut V) {
    if let Some(children) = layout.get_mut("children").and_then(V::as_array_mut) {
        for child in children.iter_mut() {
            balance(child);
        }
        layout["sizes"] = json!(vec![1; children.len()]);
    }
}

pub mod touchpad;

pub mod gamepad;
pub mod mappings;
pub mod pads;
mod sdl;

pub fn shortcut(text: &str) -> Option<(u16, u8)> {
    let mut mask = 0;
    let mut key = None;
    for word in text.split('+') {
        let upper = word.trim().to_ascii_uppercase();
        match upper.as_str() {
            "CTRL" => mask |= 1,
            "ALT" => mask |= 2,
            "SHIFT" => mask |= 4,
            token => {
                if key.is_some() {
                    return None;
                }
                key = if token.len() == 1 && token.as_bytes()[0].is_ascii_alphanumeric() {
                    Some(token.as_bytes()[0] as u16)
                } else {
                    token
                        .strip_prefix('F')
                        .and_then(|n| n.parse::<u16>().ok())
                        .filter(|n| (1..=24).contains(n))
                        .map(|n| 0x70 + n - 1)
                };
            }
        }
    }
    let key = key?;
    (mask & 3 != 0 && !(mask == 1 && [67, 88, 86].contains(&key))).then_some((key, mask))
}

#[cfg(windows)]
pub mod dialog_template;
