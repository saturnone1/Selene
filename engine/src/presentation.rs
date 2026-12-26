// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Tracks presentation ownership for local fixture frames. No GPU handles cross this boundary.
use std::collections::HashMap;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lease {
    serial: u64,
    generation: u64,
}
#[derive(Default)]
pub struct Presenter {
    leases: HashMap<String, Lease>,
    serial: u64,
    pub acquired: u64,
    pub released: u64,
}
impl Presenter {
    pub fn sync(&mut self, ready: impl IntoIterator<Item = (String, u64)>) {
        let wanted: HashMap<_, _> = ready.into_iter().collect();
        let old = self.leases.len();
        self.leases
            .retain(|p, l| wanted.get(p) == Some(&l.generation));
        self.released += (old - self.leases.len()) as u64;
        for (id, generation) in wanted {
            self.leases.entry(id).or_insert_with(|| {
                self.serial += 1;
                self.acquired += 1;
                Lease {
                    generation,
                    serial: self.serial,
                }
            });
        }
    }
    pub fn lease(&self, p: &str) -> Option<Lease> {
        self.leases.get(p).copied()
    }
    pub fn accepts(&self, p: &str, l: Lease) -> bool {
        self.lease(p) == Some(l)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hide_restore_and_invalidate() {
        let mut p = Presenter::default();
        p.sync([("A".into(), 1), ("B".into(), 2)]);
        let old = p.lease("A").unwrap();
        let b = p.lease("B").unwrap();
        p.sync([("B".into(), 2)]);
        assert!(!p.accepts("A", old));
        p.sync([("A".into(), 1), ("B".into(), 2)]);
        assert!(!p.accepts("A", old));
        assert!(p.accepts("B", b));
        let now = p.lease("A").unwrap();
        p.sync([("A".into(), 3)]);
        assert!(!p.accepts("A", now));
        p.sync([]);
        p.sync([]);
        assert_eq!((p.acquired, p.released), (4, 4));
    }
}
