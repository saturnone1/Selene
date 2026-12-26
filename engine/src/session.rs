// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use std::{
    collections::HashMap,
    io::{self, BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

/// Local stand-in for worker IPC. Payloads contain generation and sequence only.
pub fn fixture() {
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        if line == "exit" {
            break;
        }
        if line == "drop" {
            continue;
        }
        if writeln!(out, "{line}").and_then(|_| out.flush()).is_err() {
            break;
        }
    }
}
struct Worker {
    generation: u64,
    child: Child,
    replies: Receiver<(u64, u64)>,
    reader: Option<JoinHandle<()>>,
    sequence: u64,
    pending: Option<Instant>,
    ready: bool,
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(t) = self.reader.take() {
            let _ = t.join();
        }
    }
}
#[derive(Default)]
pub struct Supervisor {
    workers: HashMap<String, Worker>,
    intent: HashMap<String, PathBuf>,
    generation: u64,
    pub restarts: u64,
    pub ignored_replies: u64,
}
impl Supervisor {
    fn spawn(&mut self, id: &str, exe: &Path) -> io::Result<u64> {
        let mut child = Command::new(exe)
            .arg("--fixture-worker")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(0x08000000)
            .spawn()?;
        let output = child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        let reader = thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if let Some((g, s)) = line.split_once(' ')
                    && let (Ok(g), Ok(s)) = (g.parse(), s.parse())
                    && tx.send((g, s)).is_err()
                {
                    break;
                }
            }
        });
        self.generation += 1;
        self.workers.insert(
            id.into(),
            Worker {
                generation: self.generation,
                child,
                replies: rx,
                reader: Some(reader),
                sequence: 0,
                pending: None,
                ready: false,
            },
        );
        Ok(self.generation)
    }
    pub fn start(&mut self, id: &str, exe: &Path) -> io::Result<u64> {
        if let Some(w) = self.workers.get(id) {
            return Ok(w.generation);
        }
        let g = self.spawn(id, exe)?;
        self.intent.insert(id.into(), exe.into());
        Ok(g)
    }
    pub fn accepts(&self, id: &str, generation: u64) -> bool {
        self.workers
            .get(id)
            .is_some_and(|w| w.generation == generation)
    }
    pub fn ready(&self, id: &str) -> bool {
        self.workers.get(id).is_some_and(|w| w.ready)
    }
    pub fn ready_generation(&self, id: &str) -> Option<u64> {
        self.workers
            .get(id)
            .filter(|w| w.ready)
            .map(|w| w.generation)
    }
    pub fn running(&self, id: &str) -> bool {
        self.workers.contains_key(id)
    }
    pub fn stop(&mut self, id: &str) {
        self.intent.remove(id);
        self.workers.remove(id);
    }
    pub fn poll(&mut self) {
        self.tick(Instant::now())
    }
    pub fn tick(&mut self, now: Instant) {
        self.workers.retain(|_, w| {
            if !matches!(w.child.try_wait(), Ok(None)) {
                return false;
            }
            while let Ok((g, s)) = w.replies.try_recv() {
                if g == w.generation && s == w.sequence && w.pending.is_some() {
                    w.pending = None;
                    w.ready = true
                } else {
                    self.ignored_replies += 1;
                }
            }
            if let Some(since) = w.pending {
                return now.saturating_duration_since(since) < Duration::from_secs(3);
            }
            w.sequence += 1;
            w.pending = Some(now);
            w.child
                .stdin
                .as_mut()
                .is_some_and(|p| writeln!(p, "{} {}", w.generation, w.sequence).is_ok())
        });
        let retry: Vec<_> = self
            .intent
            .iter()
            .filter(|(id, _)| !self.workers.contains_key(*id))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        for (id, path) in retry {
            if self.spawn(&id, &path).is_ok() {
                self.restarts += 1
            }
        }
    }
    pub fn reconcile(&mut self, visible: &[String], keep: bool) {
        if !keep {
            self.intent.retain(|k, _| visible.contains(k));
            self.workers.retain(|k, _| visible.contains(k));
        }
    }
}
