// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! In-memory clipboards and hosts. Nothing here touches the clipboard of the person running it.
use super::*;

type Text = Option<String>;
#[derive(Default)]
struct Pc {
    sequence: u32,
    text: Text,
    writes: usize,
}
#[derive(Clone, Default)]
struct FakePc(Arc<Mutex<Pc>>);
impl FakePc {
    fn copy(&self, text: &str) {
        let mut pc = self.0.lock().unwrap();
        pc.sequence += 1;
        pc.text = Some(text.into());
    }
    fn text(&self) -> Text {
        self.0.lock().unwrap().text.clone()
    }
}
impl Local for FakePc {
    fn sequence(&mut self) -> u32 {
        self.0.lock().unwrap().sequence
    }
    fn read(&mut self) -> Option<Sample> {
        let pc = self.0.lock().unwrap();
        Some(Sample {
            sequence: pc.sequence,
            text: pc.text.clone().filter(|t| valid_text(t)),
        })
    }
    fn replace(&mut self, expected: u32, text: &str) -> bool {
        let mut pc = self.0.lock().unwrap();
        if pc.sequence != expected {
            return false;
        }
        // Windows moves the sequence on again when the clipboard closes.
        pc.sequence += 3;
        pc.text = Some(text.into());
        pc.writes += 1;
        true
    }
}
/// The revision rules of Helios `clipboard::state_t`.
#[derive(Default)]
struct Remote {
    revision: u64,
    text: Text,
    received: Vec<String>,
    requests: usize,
    status: u16,
    delay: Duration,
}
#[derive(Clone, Default)]
struct FakeHost(Arc<Mutex<Remote>>);
impl FakeHost {
    fn copy(&self, text: &str) {
        let mut host = self.0.lock().unwrap();
        if host.text.as_deref() != Some(text) {
            host.revision += 1;
            host.text = Some(text.into());
        }
    }
    fn received(&self) -> Vec<String> {
        self.0.lock().unwrap().received.clone()
    }
    fn requests(&self) -> usize {
        self.0.lock().unwrap().requests
    }
    fn text(&self) -> Text {
        self.0.lock().unwrap().text.clone()
    }
    fn answer(&self, version: &str, text: Option<&str>) -> (u16, String, Text) {
        let mut host = self.0.lock().unwrap();
        host.requests += 1;
        let current = format!("host:{}", host.revision);
        if host.status != 0 {
            return (host.status, current, None);
        }
        let Some(text) = text else {
            let shown = (version != current).then(|| host.text.clone()).flatten();
            return (200, current, shown);
        };
        if version != current {
            return (409, current, host.text.clone());
        }
        if host.text.as_deref() != Some(text) {
            host.revision += 1;
            host.text = Some(text.into());
            host.received.push(text.into());
        }
        (200, format!("host:{}", host.revision), host.text.clone())
    }
}
impl Host for FakeHost {
    fn exchange(&mut self, version: &str, text: Option<&str>) -> Reply {
        let delay = self.0.lock().unwrap().delay;
        std::thread::sleep(delay);
        match self.answer(version, text) {
            (404, ..) => Reply::Unsupported,
            (status @ (200 | 409), version, text) => Reply::Answer(Answer {
                version,
                text,
                conflict: status == 409,
            }),
            _ => Reply::Unavailable,
        }
    }
}
struct Rig {
    pc: FakePc,
    sync: Exchange,
}
impl Rig {
    fn new() -> Self {
        let pc = FakePc::default();
        // Never equal to a settled sequence, so every paste asks the exchange thread.
        let sync = Exchange::start(|| u32::MAX, pc.clone());
        Self { pc, sync }
    }
    fn open(&self, host: &FakeHost) -> Arc<Surface> {
        let surface = Arc::new(Surface::default());
        self.enter(host, &surface);
        surface
    }
    fn enter(&self, host: &FakeHost, surface: &Arc<Surface>) {
        let before = host.requests();
        self.sync.activate(Target {
            surface: surface.clone(),
            host: Box::new(host.clone()),
        });
        until(|| host.requests() > before);
    }
    fn chord(&self, surface: &Surface, vk: u16) {
        for (k, down) in [(0x11, true), (vk, true), (vk, false), (0x11, false)] {
            if !self.sync.key(k, down) {
                surface.input.lock().unwrap().push_back(Input::Key(k, down));
            }
        }
    }
}
fn until(done: impl Fn() -> bool) {
    let limit = Instant::now() + Duration::from_secs(8);
    while !done() {
        assert!(Instant::now() < limit, "timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}
/// Long enough for several polls.
fn settle() {
    std::thread::sleep(Duration::from_millis(750));
}
fn keys(surface: &Surface) -> Vec<(u16, bool)> {
    let queue = surface.input.lock().unwrap();
    queue
        .iter()
        .map(|e| match e {
            Input::Key(k, down) => (*k, *down),
            other => panic!("unexpected {other:?}"),
        })
        .collect()
}
const PASTE: [(u16, bool); 4] = [(0x11, true), (0x56, true), (0x56, false), (0x11, false)];

#[test]
fn copies_travel_both_ways_once_without_echo() {
    let rig = Rig::new();
    let host = FakeHost::default();
    let _s = rig.open(&host);
    settle();
    rig.pc.copy("첫 줄\r\nsecond 🙂");
    until(|| host.text().as_deref() == Some("첫 줄\r\nsecond 🙂"));
    host.copy("from host");
    until(|| rig.pc.text().as_deref() == Some("from host"));
    settle();
    assert_eq!(host.received().len(), 1);
    assert_eq!(rig.pc.0.lock().unwrap().writes, 1);
}
#[test]
fn entering_a_session_replaces_neither_clipboard() {
    let rig = Rig::new();
    let host = FakeHost::default();
    rig.pc.copy("mine");
    host.copy("theirs");
    let _s = rig.open(&host);
    settle();
    assert_eq!((rig.pc.text().as_deref(), host.text().as_deref()), (Some("mine"), Some("theirs")));
}
#[test]
fn paste_waits_until_the_host_has_the_text() {
    let rig = Rig::new();
    let host = FakeHost::default();
    host.0.lock().unwrap().delay = Duration::from_millis(80);
    rig.pc.copy("copied before");
    host.copy("old");
    let s = rig.open(&host);
    rig.chord(&s, 0x56);
    assert_eq!(keys(&s), [(0x11, true)]);
    until(|| keys(&s).len() == 4);
    assert_eq!(keys(&s), PASTE);
    assert_eq!(host.text().as_deref(), Some("copied before"));
    assert_eq!(rig.sync.failures(), 0);
}
#[test]
fn copy_then_paste_inside_the_host_uses_the_host_text() {
    let rig = Rig::new();
    let host = FakeHost::default();
    rig.pc.copy("older text on this PC");
    let s = rig.open(&host);
    rig.chord(&s, 0x43);
    host.copy("just copied there");
    rig.chord(&s, 0x56);
    until(|| keys(&s).len() == 8);
    settle();
    assert_eq!(host.text().as_deref(), Some("just copied there"));
    assert_eq!(rig.pc.text().as_deref(), Some("just copied there"));
    assert!(host.received().is_empty());
}
#[test]
fn text_from_one_host_never_reaches_another() {
    let rig = Rig::new();
    let (a, b) = (FakeHost::default(), FakeHost::default());
    b.copy("b's own");
    let _sa = rig.open(&a);
    settle();
    a.copy("secret of a");
    until(|| rig.pc.text().as_deref() == Some("secret of a"));
    let sb = rig.open(&b);
    rig.chord(&sb, 0x56);
    until(|| keys(&sb).len() == 4);
    // Another program that rewrites the same text does not change where it came from.
    rig.pc.copy("secret of a");
    settle();
    assert!(b.received().is_empty());
    assert_eq!(b.text().as_deref(), Some("b's own"));
    rig.pc.copy("typed here");
    until(|| b.text().as_deref() == Some("typed here"));
    let seen = a.requests();
    settle();
    assert_eq!(a.requests(), seen, "a session without the input is not asked");
}
#[test]
fn copy_right_before_leaving_still_arrives() {
    let rig = Rig::new();
    let host = FakeHost::default();
    let s = rig.open(&host);
    settle();
    rig.chord(&s, 0x43);
    rig.sync.deactivate();
    std::thread::sleep(Duration::from_millis(250));
    host.copy("late copy");
    until(|| rig.pc.text().as_deref() == Some("late copy"));
    std::thread::sleep(Duration::from_millis(200));
    let seen = host.requests();
    settle();
    assert_eq!(host.requests(), seen);
}
#[test]
fn disconnect_stops_everything() {
    let rig = Rig::new();
    let host = FakeHost::default();
    let s = rig.open(&host);
    settle();
    s.stop.store(true, Ordering::Release);
    rig.pc.copy("after the end");
    host.copy("also after the end");
    let seen = host.requests();
    settle();
    assert!(host.requests() <= seen + 1);
    assert_eq!(rig.pc.text().as_deref(), Some("after the end"));
    assert!(host.received().is_empty());
}
#[test]
fn answer_that_arrives_after_the_disconnect_is_dropped() {
    let rig = Rig::new();
    let host = FakeHost::default();
    let s = rig.open(&host);
    settle();
    rig.pc.copy("local");
    until(|| host.text().is_some());
    host.0.lock().unwrap().delay = Duration::from_millis(300);
    host.copy("too late");
    let seen = host.requests();
    until(|| host.requests() > seen);
    // The next answer is already on its way when the session ends.
    s.stop.store(true, Ordering::Release);
    let text = rig.pc.text();
    settle();
    assert_eq!(rig.pc.text(), text);
}
#[test]
fn limit_applies_in_bytes_and_a_large_copy_is_not_sent() {
    let rig = Rig::new();
    let host = FakeHost::default();
    let _s = rig.open(&host);
    settle();
    rig.pc.copy(&"가".repeat(MAX_TEXT / 3 + 1));
    settle();
    assert!(host.received().is_empty());
    let largest = "a".repeat(MAX_TEXT);
    rig.pc.copy(&largest);
    until(|| host.text().as_deref() == Some(&largest));
    assert!(!valid_text("a\0b"));
}
#[test]
fn local_copy_wins_over_a_simultaneous_host_copy() {
    let rig = Rig::new();
    let host = FakeHost::default();
    let _s = rig.open(&host);
    settle();
    host.copy("host");
    rig.pc.copy("pc");
    until(|| host.text() == rig.pc.text());
    settle();
    assert_eq!(host.text(), rig.pc.text());
}
#[test]
fn host_without_the_route_is_asked_once_and_never_delays_a_paste() {
    let rig = Rig::new();
    let host = FakeHost::default();
    host.0.lock().unwrap().status = 404;
    rig.pc.copy("text");
    let s = rig.open(&host);
    until(|| s.clipboard_unsupported.load(Ordering::Acquire));
    rig.chord(&s, 0x56);
    assert_eq!(keys(&s), PASTE);
    settle();
    assert_eq!(host.requests(), 1);
}
#[test]
fn failed_paste_drops_the_press_but_not_the_releases() {
    let rig = Rig::new();
    let host = FakeHost::default();
    let s = rig.open(&host);
    settle();
    host.0.lock().unwrap().status = 503;
    host.0.lock().unwrap().delay = Duration::from_millis(100);
    rig.pc.copy("never delivered");
    rig.chord(&s, 0x56);
    until(|| keys(&s).len() >= 3);
    // Either the poll or the paste met the failure first. Only the paste may be cancelled.
    if rig.sync.failures() == 1 {
        assert_eq!(keys(&s), [(0x11, true), (0x56, false), (0x11, false)]);
    } else {
        until(|| keys(&s).len() == 4);
        assert_eq!(keys(&s), PASTE);
    }
    // From now on the refusal is known, so typing is not held up.
    settle();
    s.input.lock().unwrap().clear();
    let failures = rig.sync.failures();
    rig.chord(&s, 0x56);
    until(|| keys(&s).len() == 4);
    assert_eq!(rig.sync.failures(), failures);
}
#[test]
fn leaving_while_a_paste_waits_never_types_into_the_next_session() {
    let rig = Rig::new();
    let (a, b) = (FakeHost::default(), FakeHost::default());
    let sa = rig.open(&a);
    settle();
    a.0.lock().unwrap().delay = Duration::from_millis(200);
    rig.pc.copy("text");
    rig.chord(&sa, 0x56);
    let sb = Arc::new(Surface::default());
    rig.enter(&b, &sb);
    settle();
    assert_eq!(keys(&sa), [(0x11, true)]);
    assert!(keys(&sb).is_empty());
}

/// The real channel against a TLS server that asks for the client certificate, as Helios does.
mod channel {
    use super::*;
    use crate::control::{ClipboardChannel, test_endpoint};
    use openssl::{
        asn1::Asn1Time, hash::MessageDigest, pkey::{PKey, Private}, rsa::Rsa,
        ssl::{SslAcceptor, SslMethod, SslVerifyMode}, x509::{X509, X509NameBuilder},
    };
    use std::{io::{BufRead, BufReader, Read, Write}, net::TcpListener};

    fn identity() -> (PKey<Private>, X509) {
        let key = PKey::from_rsa(Rsa::generate(2048).unwrap()).unwrap();
        let mut name = X509NameBuilder::new().unwrap();
        name.append_entry_by_text("CN", "test").unwrap();
        let name = name.build();
        let mut cert = X509::builder().unwrap();
        cert.set_version(2).unwrap();
        cert.set_subject_name(&name).unwrap();
        cert.set_issuer_name(&name).unwrap();
        cert.set_pubkey(&key).unwrap();
        cert.set_not_before(&Asn1Time::days_from_now(0).unwrap()).unwrap();
        cert.set_not_after(&Asn1Time::days_from_now(1).unwrap()).unwrap();
        cert.sign(&key, MessageDigest::sha256()).unwrap();
        (key, cert.build())
    }
    #[test]
    fn exchange_is_pinned_reuses_the_connection_and_reconnects() {
        let (server_key, server_cert) = identity();
        let (client_key, client_cert) = identity();
        let mut tls = SslAcceptor::mozilla_intermediate(SslMethod::tls()).unwrap();
        tls.set_private_key(&server_key).unwrap();
        tls.set_certificate(&server_cert).unwrap();
        let expected = client_cert.to_der().unwrap();
        tls.set_verify_callback(SslVerifyMode::PEER | SslVerifyMode::FAIL_IF_NO_PEER_CERT, move |_, x| {
            x.current_cert().is_some_and(|c| c.to_der().unwrap() == expected)
        });
        let tls = tls.build();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let host = FakeHost::default();
        let state = host.clone();
        let connections = Arc::new(AtomicU64::new(0));
        let accepted = connections.clone();
        std::thread::spawn(move || {
            for tcp in listener.incoming().flatten() {
                let Ok(stream) = tls.accept(tcp) else { continue };
                accepted.fetch_add(1, Ordering::Relaxed);
                let mut stream = BufReader::new(stream);
                // Two requests per connection, then the host closes it.
                for _ in 0..2 {
                    let mut length = 0;
                    loop {
                        let mut line = String::new();
                        if stream.read_line(&mut line).unwrap_or(0) == 0 {
                            break;
                        }
                        assert!(!line.starts_with("POST") || line == "POST /clipboard HTTP/1.1\r\n");
                        if let Some(n) = line.strip_prefix("Content-Length: ") {
                            length = n.trim().parse().unwrap();
                        }
                        if line == "\r\n" {
                            break;
                        }
                    }
                    if length == 0 {
                        break;
                    }
                    let mut body = vec![0; length];
                    stream.read_exact(&mut body).unwrap();
                    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
                    assert_eq!(body["protocol"], 1);
                    let (status, version, text) =
                        state.answer(body["version"].as_str().unwrap(), body["text"].as_str());
                    let reply = serde_json::json!({"protocol":1,"version":version,"text":text}).to_string();
                    write!(stream.get_mut(), "HTTP/1.1 {status} X\r\nContent-Length: {}\r\n\r\n{reply}", reply.len()).unwrap();
                }
            }
        });
        let mut channel = ClipboardChannel::new(test_endpoint(address, &client_key, &client_cert, &server_cert));
        let mut version = String::new();
        let texts = ["하나 \"two\"\r\n\t".to_string(), "\u{1}".repeat(MAX_TEXT), "x".into()];
        for text in &texts {
            for proposed in [None, Some(text.as_str())] {
                let Reply::Answer(answer) = channel.exchange(&version, proposed) else { panic!() };
                assert!(!answer.conflict);
                version = answer.version;
            }
        }
        assert_eq!(host.received(), texts);
        assert_eq!(connections.load(Ordering::Relaxed), 3);
        let Reply::Answer(stale) = channel.exchange("host:0", Some("stale")) else { panic!() };
        assert!(stale.conflict && stale.text.as_deref() == Some("x"));
        host.0.lock().unwrap().status = 404;
        assert!(matches!(channel.exchange("", None), Reply::Unsupported));
        host.0.lock().unwrap().status = 403;
        assert!(matches!(channel.exchange("", None), Reply::Unavailable));
        host.0.lock().unwrap().status = 0;
        // A different certificate at the same address gets nothing.
        let seen = host.requests();
        let mut wrong = ClipboardChannel::new(test_endpoint(address, &client_key, &client_cert, &identity().1));
        assert!(matches!(wrong.exchange("", Some("private")), Reply::Unavailable));
        assert_eq!(host.requests(), seen);
    }
}

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn CreateWindowStationW(n: *const u16, f: u32, a: u32, s: *const std::ffi::c_void) -> isize;
    fn SetProcessWindowStation(station: isize) -> i32;
    fn GetUserObjectInformationW(o: isize, i: i32, to: *mut u16, bytes: u32, need: *mut u32) -> i32;
}
/// Windows keeps one clipboard per window station, so a child process gets its own invisible one.
#[cfg(windows)]
#[test]
fn windows_clipboard_in_a_private_station() {
    use std::os::windows::process::CommandExt;
    if std::env::var_os("SELENE_PRIVATE_STATION").is_none() {
        let name = std::thread::current().name().unwrap().to_owned();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &name])
            .env("SELENE_PRIVATE_STATION", "1")
            .creation_flags(0x08000000)
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    // The unnamed station is shared by the whole logon session, also with a second test run.
    let lock = std::fs::File::create(std::env::temp_dir().join("selene-clipboard-test.lock")).unwrap();
    lock.lock().unwrap();
    unsafe {
        // Naming a station needs administrator rights. An unnamed one belongs to the logon session
        // and is never WinSta0, the one with the user's clipboard.
        let station = CreateWindowStationW(std::ptr::null(), 0, 0x3e, std::ptr::null());
        assert_ne!(station, 0, "{}", std::io::Error::last_os_error());
        assert_ne!(SetProcessWindowStation(station), 0);
        let mut name = [0u16; 64];
        assert_ne!(GetUserObjectInformationW(station, 2, name.as_mut_ptr(), 128, std::ptr::null_mut()), 0);
        assert!(!String::from_utf16_lossy(&name).starts_with("WinSta0"));
    }
    std::thread::spawn(|| {
        let mut desktop = Desktop;
        for text in ["한글 🙂\r\nline", "", &"b".repeat(MAX_TEXT)] {
            let before = desktop.sequence();
            assert!(desktop.replace(before, text));
            let now = desktop.read().unwrap();
            assert_eq!(now.text.as_deref(), Some(text));
            assert_eq!(now.sequence, desktop.sequence(), "reading must not look like a new copy");
            assert!(!desktop.replace(before, "stale"));
        }
        let now = desktop.sequence();
        assert!(desktop.replace(now, &"c".repeat(MAX_TEXT + 1)));
        assert_eq!(desktop.read().unwrap().text, None);
    })
    .join()
    .unwrap();
}
