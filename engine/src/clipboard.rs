// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Automatic plain-text clipboard exchange with the one session that has the input.
//!
//! The protocol and the revision rules come from the old Qt client (`clipboardsync.cpp`,
//! `clipboardstate.h`): `POST /clipboard` with the last seen revision and an optional new text.
//! One thread owns the exchange, so neither the UI nor the media loop waits for the host.
//! Text is held in memory only and never logged.
use crate::{input::Input, playback::Surface};
use std::{
    collections::{BTreeSet, VecDeque},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

/// Same limit as the host, in UTF-8 bytes.
pub const MAX_TEXT: usize = 1024 * 1024;
const POLL: Duration = Duration::from_millis(300);
const SAMPLE: Duration = Duration::from_millis(100);
const RETRY: Duration = Duration::from_secs(2);
const PASTE_LIMIT: Duration = Duration::from_secs(5);
const COPY_WINDOW: Duration = Duration::from_millis(1500);
const HELD_KEYS: usize = 128;

pub fn valid_text(text: &str) -> bool {
    text.len() <= MAX_TEXT && !text.contains('\0')
}
pub struct Answer {
    pub version: String,
    pub text: Option<String>,
    pub conflict: bool,
}
pub enum Reply {
    Answer(Answer),
    /// The host has no clipboard route (Sunshine, GeForce Experience, older Helios).
    Unsupported,
    Unavailable,
}
pub trait Host: Send {
    fn exchange(&mut self, version: &str, text: Option<&str>) -> Reply;
}
#[derive(Clone, Default)]
pub struct Sample {
    pub sequence: u32,
    /// None for other formats, invalid text or text above the limit.
    pub text: Option<String>,
}
pub trait Local {
    fn sequence(&mut self) -> u32;
    fn read(&mut self) -> Option<Sample>;
    /// Replace the text only if nobody changed the clipboard since `expected`.
    fn replace(&mut self, expected: u32, text: &str) -> bool;
}
pub struct Target {
    pub surface: Arc<Surface>,
    pub host: Box<dyn Host>,
}

struct Flow {
    target: Target,
    version: String,
    ready: bool,
    sequence: u32,
    pending: Option<String>,
    /// The text was already here when the session got the input. Only a paste sends it.
    unsent: bool,
    by_paste: bool,
    failed: bool,
    next: Instant,
    copied: Option<Instant>,
    leave: Option<Instant>,
}
impl Flow {
    fn over(&self) -> bool {
        self.target.surface.disconnected()
            || self.target.surface.clipboard_unsupported.load(Ordering::Acquire)
    }
    fn settled(&self) -> bool {
        self.pending.is_none() && !self.unsent
    }
}

struct Worker<L> {
    local: L,
    now: Sample,
    /// Last text taken from a host. It is never sent on: that host has it, others must not get it.
    imported: Option<String>,
    stopped: Arc<AtomicBool>,
}
impl<L: Local> Worker<L> {
    fn look(&mut self) {
        if self.local.sequence() != self.now.sequence
            && let Some(sample) = self.local.read()
        {
            self.now = sample;
        }
    }
    fn own_text(&self) -> bool {
        self.now.text.is_some() && self.now.text != self.imported
    }
    fn begin(&mut self, target: Target, at: Instant) -> Flow {
        self.look();
        Flow {
            unsent: self.own_text(),
            target,
            version: String::new(),
            ready: false,
            sequence: self.now.sequence,
            pending: None,
            by_paste: false,
            failed: false,
            next: at,
            copied: None,
            leave: None,
        }
    }
    /// Notice a copy made on this PC while the session has the input.
    fn observe(&mut self, flow: &mut Flow) {
        self.look();
        if self.now.sequence == flow.sequence {
            return;
        }
        flow.sequence = self.now.sequence;
        flow.unsent = false;
        flow.by_paste = false;
        flow.pending = self.own_text().then(|| self.now.text.clone()).flatten();
    }
    fn paste(&mut self, flow: &mut Flow) {
        self.observe(flow);
        if flow.unsent && flow.pending.is_none() {
            flow.pending = self.now.text.clone();
            flow.by_paste = true;
        }
    }
    fn exchange(&mut self, flow: &mut Flow) {
        let text = if flow.ready && flow.leave.is_none() {
            flow.pending.clone()
        } else {
            None
        };
        let reply = flow.target.host.exchange(&flow.version, text.as_deref());
        flow.next = Instant::now() + POLL;
        // A closed session may not change this PC any more, whatever it answered.
        if flow.target.surface.disconnected() || self.stopped.load(Ordering::Acquire) {
            return;
        }
        let answer = match reply {
            Reply::Answer(answer) => answer,
            Reply::Unsupported => {
                flow.target
                    .surface
                    .clipboard_unsupported
                    .store(true, Ordering::Release);
                return;
            }
            Reply::Unavailable => {
                flow.failed = true;
                flow.next = Instant::now() + RETRY;
                return;
            }
        };
        flow.failed = false;
        let first = !std::mem::replace(&mut flow.ready, true);
        let changed = answer.conflict || answer.version != flow.version;
        let previous = std::mem::replace(&mut flow.version, answer.version);
        if let Some(sent) = &text {
            if !answer.conflict || answer.text.as_ref() == Some(sent) {
                flow.pending = None;
                flow.unsent = false;
                return;
            }
            if flow.by_paste {
                // The host copied something after this session got the input. That is newer.
                flow.pending = None;
                flow.unsent = false;
            } else {
                flow.next = Instant::now();
            }
        }
        // The first answer only sets the baseline, unless the user copied there and left at once.
        if (first && !(flow.leave.is_some() && flow.copied.is_some())) || !changed {
            if first && answer.text.is_some() && answer.text == self.now.text {
                flow.unsent = false;
            }
            return;
        }
        let Some(remote) = answer.text else { return };
        if flow.pending.is_some() && flow.leave.is_none() && !flow.by_paste {
            return;
        }
        flow.copied = None;
        self.look();
        if self.now.sequence != flow.sequence {
            return; // A newer copy on this PC wins.
        }
        if self.now.text.as_ref() != Some(&remote) {
            if !self.local.replace(flow.sequence, &remote) {
                // Another program held the clipboard. Ask for the same text again.
                flow.version = previous;
                return;
            }
            self.imported = Some(remote);
            // Windows adds text formats when the clipboard closes, which moves the sequence on.
            self.look();
            if self.now.text != self.imported {
                return; // Someone copied right after the write. `observe` picks that up.
            }
        }
        flow.sequence = self.now.sequence;
        flow.pending = None;
        flow.unsent = false;
    }
}

#[derive(Default)]
struct Inner {
    change: Option<Option<Target>>,
    surface: Option<Arc<Surface>>,
    modifiers: BTreeSet<u16>,
    copied: Option<Instant>,
    copied_before_change: Option<Instant>,
    holding: Option<Instant>,
    held: VecDeque<Input>,
}
#[derive(Default)]
struct Shared {
    inner: Mutex<Inner>,
    wake: Condvar,
    /// Clipboard sequence already shared with the active host; 0 when unknown.
    settled: AtomicU32,
    failures: AtomicU64,
    stopped: Arc<AtomicBool>,
}
impl Shared {
    /// Let the waiting keys go. After a failure the key presses are dropped: pasting whatever
    /// the host had before would be wrong. Releases always pass so no key sticks.
    /// `since` names the paste, so an answer for an old session cannot free a newer one.
    fn let_go(&self, since: Instant, failed: bool) {
        let mut inner = self.inner.lock().unwrap();
        if inner.holding != Some(since) {
            return;
        }
        inner.holding = None;
        let keys = std::mem::take(&mut inner.held);
        if failed {
            self.failures.fetch_add(1, Ordering::Relaxed);
        }
        if let Some(surface) = &inner.surface {
            surface
                .input
                .lock()
                .unwrap()
                .extend(keys.into_iter().filter(|k| !failed || matches!(k, Input::Key(_, false))));
        }
    }
}

pub struct Exchange {
    shared: Arc<Shared>,
    sequence: fn() -> u32,
}
impl Exchange {
    pub fn start(sequence: fn() -> u32, local: impl Local + Send + 'static) -> Self {
        let shared = Arc::new(Shared::default());
        let state = shared.clone();
        std::thread::spawn(move || run(&state, local));
        Self { shared, sequence }
    }
    pub fn activate(&self, target: Target) {
        let mut inner = self.shared.inner.lock().unwrap();
        self.shared.settled.store(0, Ordering::Release);
        inner.surface = Some(target.surface.clone());
        inner.holding = None;
        inner.held.clear();
        inner.modifiers.clear();
        inner.copied_before_change = inner.copied.take().or(inner.copied_before_change);
        inner.change = Some(Some(target));
        self.shared.wake.notify_all();
    }
    /// Input left the session. One last read picks up what was just copied there.
    pub fn deactivate(&self) {
        let mut inner = self.shared.inner.lock().unwrap();
        if inner.surface.take().is_none() {
            return;
        }
        inner.holding = None;
        inner.held.clear();
        inner.modifiers.clear();
        inner.copied_before_change = inner.copied.take().or(inner.copied_before_change);
        inner.change = Some(None);
        self.shared.wake.notify_all();
    }
    /// Pastes cancelled because the host did not take the text.
    pub fn failures(&self) -> u64 {
        self.shared.failures.load(Ordering::Relaxed)
    }
    /// Returns true when the key waits here until the host has the text to paste.
    pub fn key(&self, vk: u16, down: bool) -> bool {
        let mut inner = self.shared.inner.lock().unwrap();
        if inner.surface.is_none() {
            return false;
        }
        let family = match vk {
            0x10 | 0xa0 | 0xa1 => 0x10,
            0x11 | 0xa2 | 0xa3 => 0x11,
            0x12 | 0xa4 | 0xa5 => 0x12,
            0x5b | 0x5c => 0x5b,
            _ => 0,
        };
        if family != 0 {
            if down {
                inner.modifiers.insert(family);
            } else {
                inner.modifiers.remove(&family);
            }
        }
        let only = |k: u16| inner.modifiers.len() == 1 && inner.modifiers.contains(&k);
        let ctrl = inner.modifiers.contains(&0x11)
            && !inner.modifiers.contains(&0x12)
            && !inner.modifiers.contains(&0x5b);
        let copy = down
            && ((ctrl && matches!(vk, 0x43 | 0x58)) || (only(0x11) && vk == 0x2d) || (only(0x10) && vk == 0x2e));
        let paste = down && ((ctrl && vk == 0x56) || (only(0x10) && vk == 0x2d));
        if copy {
            inner.copied = Some(Instant::now());
            self.shared.wake.notify_all();
        }
        if let Some(since) = inner.holding {
            inner.held.push_back(Input::Key(vk, down));
            if inner.held.len() >= HELD_KEYS {
                drop(inner);
                self.shared.let_go(since, true);
            }
            return true;
        }
        let supported = inner
            .surface
            .as_ref()
            .is_some_and(|s| !s.clipboard_unsupported.load(Ordering::Acquire));
        if !paste || !supported || (self.sequence)() == self.shared.settled.load(Ordering::Acquire) {
            return false;
        }
        inner.holding = Some(Instant::now());
        inner.held.push_back(Input::Key(vk, down));
        self.shared.wake.notify_all();
        true
    }
}
impl Drop for Exchange {
    /// The thread ends by itself. Waiting for a slow host here would freeze the window.
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::Release);
        self.shared.wake.notify_all();
    }
}

fn run<L: Local>(shared: &Shared, local: L) {
    let mut worker = Worker {
        local,
        now: Sample::default(),
        imported: None,
        stopped: shared.stopped.clone(),
    };
    let mut flow: Option<Flow> = None;
    let mut leaving: Option<Flow> = None;
    loop {
        // Reading the clipboard can wait for the program that owns it, which may be this window's
        // own thread. Never do that with the lock held, because that thread needs it for a key.
        let (change, copied_before, copied, holding) = {
            let mut inner = shared.inner.lock().unwrap();
            let change = inner.change.take();
            let before = change.is_some().then(|| inner.copied_before_change.take()).flatten();
            (change, before, inner.copied.take(), inner.holding)
        };
        if let Some(target) = change {
            if let Some(mut old) = flow.take() {
                old.copied = copied_before.or(old.copied);
                let now = Instant::now();
                old.leave = Some(now + if old.copied.is_some() { COPY_WINDOW } else { Duration::ZERO });
                old.pending = None;
                old.next = now;
                leaving = Some(old);
            }
            flow = target.map(|t| worker.begin(t, Instant::now()));
        }
        if let (Some(at), Some(flow)) = (copied, &mut flow) {
            flow.copied = Some(at);
            // What is on this PC is older than the copy just made over there.
            flow.unsent = false;
            flow.next = flow.next.min(at + SAMPLE);
        }
        if let Some(old) = &mut leaving {
            if old.over() {
                leaving = None;
            } else if Instant::now() >= old.next {
                let version = old.version.clone();
                worker.exchange(old);
                old.next = Instant::now() + SAMPLE;
                if old.failed || old.version != version || old.leave.is_none_or(|t| Instant::now() >= t) {
                    leaving = None;
                }
            }
        }
        if flow.as_ref().is_some_and(Flow::over) {
            flow = None;
        }
        if let Some(active) = &mut flow {
            if holding.is_some() {
                worker.paste(active);
            } else {
                worker.observe(active);
            }
            // A host that already refused cannot hold up typing. Its own clipboard is pasted.
            let refused = active.failed;
            if (active.pending.is_some() && !refused) || Instant::now() >= active.next {
                worker.exchange(active);
            }
            let settled = if active.settled() { active.sequence } else { 0 };
            shared.settled.store(settled, Ordering::Release);
            if let Some(since) = holding {
                let done = active.pending.is_none() || active.over();
                let failed = active.failed || since.elapsed() >= PASTE_LIMIT;
                if done || refused || failed {
                    if active.by_paste {
                        active.pending = None;
                    }
                    shared.let_go(since, !done && !refused);
                }
            }
        } else if let Some(since) = holding {
            shared.let_go(since, false);
        }
        let inner = shared.inner.lock().unwrap();
        if shared.stopped.load(Ordering::Acquire) {
            return;
        }
        if inner.change.is_some() || inner.copied.is_some() || inner.holding.is_some() {
            continue;
        }
        let due = [flow.as_ref(), leaving.as_ref()]
            .into_iter()
            .flatten()
            .map(|f| f.next.saturating_duration_since(Instant::now()))
            .min();
        match due {
            Some(due) => drop(shared.wake.wait_timeout(inner, due.min(SAMPLE)).unwrap()),
            None => drop(shared.wake.wait(inner).unwrap()),
        }
    }
}

#[cfg(windows)]
pub use windows_clipboard::{Desktop, sequence};
#[cfg(windows)]
mod windows_clipboard {
    use super::{MAX_TEXT, Sample, valid_text};
    use std::ptr::null_mut;
    use windows_sys::Win32::{
        Foundation::{GlobalFree, HWND},
        System::{
            DataExchange::{
                CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber,
                IsClipboardFormatAvailable, OpenClipboard, SetClipboardData,
            },
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock},
        },
        UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE},
    };
    const UNICODE_TEXT: u32 = 13;

    pub fn sequence() -> u32 {
        unsafe { GetClipboardSequenceNumber() }
    }
    struct Open;
    impl Open {
        fn new(window: HWND) -> Option<Self> {
            for attempt in 0..5 {
                if attempt > 0 {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                if unsafe { OpenClipboard(window) } != 0 {
                    return Some(Self);
                }
            }
            None
        }
    }
    impl Drop for Open {
        fn drop(&mut self) {
            unsafe {
                CloseClipboard();
            }
        }
    }
    /// The write needs an owner window. It lives for the write only, because an owner without a
    /// message loop would stall the next program that empties the clipboard.
    struct Owner(HWND);
    impl Owner {
        fn new() -> Option<Self> {
            let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
            let window = unsafe {
                CreateWindowExW(
                    0,
                    class.as_ptr(),
                    null_mut(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                )
            };
            (!window.is_null()).then_some(Self(window))
        }
    }
    impl Drop for Owner {
        fn drop(&mut self) {
            unsafe {
                DestroyWindow(self.0);
            }
        }
    }
    /// The clipboard of the Windows session this program runs in.
    pub struct Desktop;
    impl Desktop {
        unsafe fn text() -> Option<String> {
            unsafe {
                let data = GetClipboardData(UNICODE_TEXT);
                if data.is_null() {
                    return None;
                }
                let units = GlobalSize(data) / 2;
                // UTF-8 never needs fewer bytes than UTF-16 has units.
                if units == 0 || units > MAX_TEXT + 1 {
                    return None;
                }
                let raw = GlobalLock(data).cast::<u16>();
                if raw.is_null() {
                    return None;
                }
                let raw = std::slice::from_raw_parts(raw, units);
                let text = String::from_utf16(raw.split(|c| *c == 0).next().unwrap_or_default());
                GlobalUnlock(data);
                text.ok().filter(|t| valid_text(t))
            }
        }
    }
    impl super::Local for Desktop {
        fn sequence(&mut self) -> u32 {
            sequence()
        }
        fn read(&mut self) -> Option<Sample> {
            // Do not take the clipboard from other programs when there is no text to read.
            let before = sequence();
            if unsafe { IsClipboardFormatAvailable(UNICODE_TEXT) } == 0 {
                return Some(Sample { sequence: before, text: None });
            }
            let _open = Open::new(null_mut())?;
            Some(Sample {
                sequence: sequence(),
                text: unsafe { Self::text() },
            })
        }
        fn replace(&mut self, expected: u32, text: &str) -> bool {
            self.write(expected, text).is_some()
        }
    }
    impl Desktop {
        fn write(&self, expected: u32, text: &str) -> Option<()> {
            let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
            let owner = Owner::new()?;
            let _open = Open::new(owner.0)?;
            if sequence() != expected {
                return None;
            }
            unsafe {
                let data = GlobalAlloc(GMEM_MOVEABLE, units.len() * 2);
                if data.is_null() {
                    return None;
                }
                let to = GlobalLock(data).cast::<u16>();
                if to.is_null() {
                    GlobalFree(data);
                    return None;
                }
                std::ptr::copy_nonoverlapping(units.as_ptr(), to, units.len());
                GlobalUnlock(data);
                if EmptyClipboard() == 0 || SetClipboardData(UNICODE_TEXT, data).is_null() {
                    GlobalFree(data);
                    return None;
                }
            }
            Some(())
        }
    }
}

#[cfg(unix)]
pub use unix_clipboard::{Desktop, sequence};
#[cfg(unix)]
mod unix_clipboard {
    use super::Sample;

    pub fn sequence() -> u32 {
        0
    }
    /// Background engine clipboard sync is Windows-only for now; explicit transfers use Qt clipboard.
    pub struct Desktop;
    impl super::Local for Desktop {
        fn sequence(&mut self) -> u32 {
            0
        }
        fn read(&mut self) -> Option<Sample> {
            Some(Sample { sequence: 0, text: None })
        }
        fn replace(&mut self, _expected: u32, _text: &str) -> bool {
            false
        }
    }
}

#[cfg(test)]
#[path = "clipboard_tests.rs"]
mod tests;
