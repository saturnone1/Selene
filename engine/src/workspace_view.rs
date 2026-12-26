// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Temporary views never edit the profile or reconcile its live sessions.
use crate::{Rect, Scene, leaves, scene};
use serde_json::{Value, json};
use std::time::Instant;

fn animate() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let mut enabled = 0i32;
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut enabled as *mut i32).cast(),
            0,
        ) != 0
            && enabled != 0
    }
}

#[derive(Default)]
pub struct Motion {
    collapsed: Option<Value>,
    reduced: bool,
    start: Option<Instant>,
    sample: f32,
    before: Vec<(String, Rect)>,
    input: Option<(Instant, f32, bool)>,
    pub temporary: Option<Value>,
}

fn curve(t: Instant, ms: f32) -> f32 {
    1.0 - (1.0 - (t.elapsed().as_secs_f32() * 1000. / ms).min(1.)).powi(3)
}

impl Motion {
    pub fn layout<'a>(&'a self, doc: &'a Value) -> &'a Value {
        self.temporary.as_ref().unwrap_or(&doc["layout"])
    }
    pub fn begin(&mut self, current: Scene, doc: &Value) {
        self.reduced = doc["appearance"]["reduceMotion"] == true;
        self.start = (!self.reduced && animate()).then(Instant::now);
        self.sample = 0.;
        self.before = current.panes;
    }
    pub fn change(&mut self, doc: &Value, active: &str, count: usize) {
        let order = leaves(&doc["layout"]);
        self.temporary = None;
        if count >= order.len() || !order.iter().any(|k| k == active) || count > 2 {
            return;
        }
        let base = scene(
            &doc["layout"],
            Rect {
                x: 0,
                y: 0,
                w: 10000,
                h: 10000,
            },
            0,
        );
        let center = |r: &Rect| (r.x + r.w / 2, r.y + r.h / 2);
        let (x, y) = center(&base.panes.iter().find(|p| p.0 == active).unwrap().1);
        let neighbor = base.panes.iter().filter(|p| p.0 != active).min_by_key(|p| {
            let (u, v) = center(&p.1);
            ((v - y).abs(), (u - x).abs())
        });
        let mut keep = vec![active];
        if count == 2 {
            keep.push(&neighbor.unwrap().0);
        }
        // Keep every split in the animation tree. A collapsed leaf anchors at
        // its own shared edge, including when a transition is interrupted.
        fn project(n: &mut Value, keep: &[&str]) -> Option<Value> {
            if let Some(id) = n["pane"].as_str() {
                return keep.contains(&id).then(|| n.clone());
            }
            let mut visible = vec![];
            let mut weights = vec![];
            let mut sizes = vec![];
            let original = n["sizes"].clone();
            for (i, child) in n["children"].as_array_mut()?.iter_mut().enumerate() {
                if let Some(sub) = project(child, keep) {
                    visible.push(sub);
                    let weight = original[i].as_i64().unwrap_or(1).clamp(1, 1000000);
                    weights.push(weight);
                    sizes.push(weight * 1000000);
                } else {
                    sizes.push(1);
                }
            }
            n["sizes"] = json!(sizes);
            match visible.len() {
                0 => None,
                1 => visible.pop(),
                _ => Some(json!({"direction":n["direction"],"children":visible,"sizes":weights})),
            }
        }
        let mut tree = doc["layout"].clone();
        self.temporary = project(&mut tree, &keep);
        self.collapsed = Some(tree);
    }
    pub fn moving(&self) -> bool {
        self.start.is_some()
    }
    pub fn running(&self) -> bool {
        self.start.is_some()
            || self
                .input
                .is_some_and(|(_, f, on)| f != if on { 1. } else { 0. })
    }
    pub fn scene(&self, doc: &Value, bounds: Rect, min: i32) -> Scene {
        let mut out = if self.temporary.is_some() {
            scene(self.collapsed.as_ref().unwrap(), bounds, 0)
        } else {
            scene(&doc["layout"], bounds, min)
        };
        if self.temporary.is_some() {
            out.bars.clear();
        }
        if self.moving() {
            let t = self.sample;
            if t < 1. {
                out.bars.clear();
                for (id, r) in &mut out.panes {
                    let old = self
                        .before
                        .iter()
                        .find(|(key, _)| key == id)
                        .map(|(_, r)| *r)
                        .unwrap_or(Rect {
                            x: r.x,
                            y: r.y + r.h,
                            w: r.w,
                            h: 0,
                        });
                    let mix = |a: i32, b: i32| (a as f32 + (b - a) as f32 * t).round() as i32;
                    let x = mix(old.x, r.x);
                    let y = mix(old.y, r.y);
                    *r = Rect {
                        x,
                        y,
                        w: mix(old.x + old.w, r.x + r.w) - x,
                        h: mix(old.y + old.h, r.y + r.h) - y,
                    };
                }
            }
        }
        out
    }
    pub fn input_level(&self) -> f32 {
        self.input.map_or(0., |(start, from, on)| {
            from + (if on { 1. } else { 0. } - from) * curve(start, 135.)
        })
    }
    pub fn observe_input(&mut self, on: bool, doc: &Value) {
        self.reduced = doc["appearance"]["reduceMotion"] == true;
        if self.input.is_some_and(|(_, _, v)| v) == on {
            return;
        }
        let from = if !self.reduced && animate() {
            self.input_level()
        } else if on {
            1.
        } else {
            0.
        };
        self.input = Some((Instant::now(), from, on));
    }
    pub fn ticking(&mut self) -> bool {
        let mut repaint = false;
        if let Some(start) = self.start {
            repaint = true;
            self.sample = curve(start, 190.);
            if self.sample >= 1. {
                self.start = None;
                self.before.clear();
            }
        }
        if let Some((start, from, on)) = self.input {
            let end = if on { 1. } else { 0. };
            if from != end {
                repaint = true;
                if curve(start, 135.) >= 1. {
                    self.input = Some((start, end, on));
                }
            }
        }
        repaint
    }
}

#[derive(Default)]
pub struct Slide(Option<(Instant, f32, bool)>);
impl Slide {
    pub fn value(&self, open: bool) -> f32 {
        let end = if open { 1. } else { 0. };
        self.0
            .filter(|(_, _, v)| *v == open)
            .map_or(end, |(start, from, _)| {
                from + (end - from) * curve(start, 170.)
            })
    }
    pub fn change(&mut self, open: bool, doc: &Value) {
        let from = self.value(!open);
        self.0 = (doc["appearance"]["reduceMotion"] != true && animate())
            .then(|| (Instant::now(), from, open));
    }
    pub fn running(&self) -> bool {
        self.0.is_some_and(|(s, _, _)| curve(s, 170.) < 1.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn common_edges_survive_reversals_and_reduced_motion() {
        let doc = json!({"layout":{"direction":"horizontal","children":[
            {"direction":"vertical","children":[{"pane":"A"},{"pane":"B"}]},
            {"direction":"vertical","children":[{"pane":"C"},{"pane":"D"}]}]},
            "appearance":{"reduceMotion":true}});
        let bounds = Rect {
            x: 8,
            y: 60,
            w: 1169,
            h: 667,
        };
        let mut motion = Motion::default();
        let original = motion.scene(&doc, bounds, 36);
        motion.begin(original, &doc);
        motion.change(&doc, "A", 2);
        assert!(!motion.running());
        assert_eq!(leaves(motion.layout(&doc)), ["A", "C"]);
        for count in [2, 3, 2, 3, 1, 3] {
            let before = motion.scene(&doc, bounds, 36);
            let old = before.panes.clone();
            motion.begin(before, &doc);
            motion.change(&doc, "A", count);
            motion.start = Some(Instant::now());
            assert_eq!(motion.scene(&doc, bounds, 36).panes, old);
            for sample in [0.05, 0.2, 0.43, 0.72] {
                motion.sample = sample;
                let grid = motion.scene(&doc, bounds, 36);
                let rect = |idx: usize| grid.panes[idx].1;
                assert_eq!(rect(0).y + rect(0).h, rect(1).y);
                assert_eq!(rect(2).y + rect(2).h, rect(3).y);
                assert_eq!(rect(0).x + rect(0).w, rect(2).x);
            }
        }
    }
}
