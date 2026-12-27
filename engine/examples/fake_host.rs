// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! A test host on 127.0.0.1 that speaks enough of the GameStream protocol for one real session:
//! pairing, app list, launch, encrypted RTSP, one repeated picture, silence, the encrypted control
//! channel and Helios' `/clipboard`. It is never packaged and controls nothing on this PC.
//!
//! `fake_host PORT NAME [no-clipboard]`. It prints one JSON object per line for everything it
//! receives and takes JSON commands on stdin:
//! `{"pin":"1234"}`, `{"copy":"text"}`, `{"control":type,"hex":"payload"}`, `{"quit":true}`.
use openssl::{
    asn1::Asn1Time,
    hash::MessageDigest,
    pkey::{PKey, Private},
    rand::rand_bytes,
    rsa::Rsa,
    sha::sha256,
    sign::Signer,
    ssl::{SslAcceptor, SslMethod, SslVerifyMode},
    symm::{Cipher, Crypter, Mode, decrypt_aead, encrypt, encrypt_aead},
    x509::{X509, X509NameBuilder},
};
use serde_json::{Value as V, json};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener, UdpSocket},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

type Key = [u8; 16];
#[derive(Default)]
struct State {
    pin: Option<String>,
    secret: Vec<u8>,
    pair_key: Vec<u8>,
    session: Option<(Key, u32)>,
    app: u32,
    revision: u64,
    text: Option<String>,
    outgoing: Vec<(u16, Vec<u8>)>,
}
struct Host {
    name: String,
    clipboard: bool,
    hdr: bool,
    touch: bool,
    key: PKey<Private>,
    cert: X509,
    state: Mutex<State>,
    ports: [u16; 6],
}
const HTTP: usize = 0;
const HTTPS: usize = 1;
const RTSP: usize = 2;
const AUDIO: usize = 3;
const VIDEO: usize = 4;
const CONTROL: usize = 5;
const TOKEN: &str = "0123456789abcdef";

fn say(event: V) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{event}");
    let _ = out.flush();
}
fn ecb(mode: Mode, key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut ctx = Crypter::new(Cipher::aes_128_ecb(), mode, key, None).unwrap();
    ctx.pad(false);
    let mut out = vec![0; data.len() + 16];
    let n = ctx.update(data, &mut out).unwrap();
    let end = ctx.finalize(&mut out[n..]).unwrap();
    out.truncate(n + end);
    out
}
fn random() -> Key {
    let mut bytes = [0; 16];
    rand_bytes(&mut bytes).unwrap();
    bytes
}
fn xml(fields: &str) -> (u16, String) {
    (200, format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><root status_code=\"200\">{fields}</root>"))
}
impl Host {
    fn pair(&self, q: &HashMap<String, String>) -> (u16, String) {
        let bytes = |k: &str| q.get(k).and_then(|v| hex::decode(v).ok()).unwrap_or_default();
        if q.get("phrase").is_some_and(|p| p == "getservercert") {
            say(json!({"event":"pairing"}));
            let limit = Instant::now() + Duration::from_secs(60);
            let pin = loop {
                if let Some(pin) = self.state.lock().unwrap().pin.take() {
                    break pin;
                }
                if Instant::now() > limit {
                    return xml("<paired>0</paired>");
                }
                thread::sleep(Duration::from_millis(20));
            };
            self.state.lock().unwrap().pair_key =
                sha256(&[bytes("salt"), pin.into_bytes()].concat())[..16].to_vec();
            let cert = hex::encode(self.cert.to_pem().unwrap());
            return xml(&format!("<paired>1</paired><plaincert>{cert}</plaincert>"));
        }
        let mut state = self.state.lock().unwrap();
        if q.contains_key("clientchallenge") {
            let challenge = ecb(Mode::Decrypt, &state.pair_key, &bytes("clientchallenge"));
            state.secret = random().to_vec();
            let hash = sha256(&[&challenge, self.cert.signature().as_slice(), &state.secret].concat());
            let reply = ecb(Mode::Encrypt, &state.pair_key, &[hash.as_slice(), &random()].concat());
            return xml(&format!("<paired>1</paired><challengeresponse>{}</challengeresponse>", hex::encode(reply)));
        }
        if q.contains_key("serverchallengeresp") {
            let mut sign = Signer::new(MessageDigest::sha256(), &self.key).unwrap();
            sign.update(&state.secret).unwrap();
            let proof = [state.secret.clone(), sign.sign_to_vec().unwrap()].concat();
            return xml(&format!("<paired>1</paired><pairingsecret>{}</pairingsecret>", hex::encode(proof)));
        }
        xml("<paired>1</paired>")
    }
    fn clipboard(&self, body: &[u8]) -> (u16, String) {
        if !self.clipboard {
            return (404, "{}".into());
        }
        let Ok(request) = serde_json::from_slice::<V>(body) else {
            return (400, "{}".into());
        };
        let mut state = self.state.lock().unwrap();
        let current = |s: &State| format!("fake:{}", s.revision);
        let version = request["version"].as_str().unwrap_or("").to_owned();
        let mut status = 200;
        if let Some(text) = request["text"].as_str() {
            if version != current(&state) {
                status = 409;
            } else if state.text.as_deref() != Some(text) {
                state.revision += 1;
                state.text = Some(text.into());
                say(json!({"event":"clipboard","text":text}));
            }
        }
        let shown = (request["text"].is_string() || version != current(&state)).then(|| state.text.clone());
        (status, json!({"protocol":1,"version":current(&state),"text":shown.flatten()}).to_string())
    }
    fn answer(&self, target: &str, body: &[u8], secure: bool) -> (u16, String) {
        let url = url::Url::parse(&format!("http://h{target}")).unwrap();
        let q: HashMap<_, _> = url.query_pairs().into_owned().collect();
        let route = url.path().trim_matches('/');
        if !secure && !matches!(route, "serverinfo" | "pair") {
            return (404, String::new());
        }
        match route {
            "serverinfo" => {
                let app = self.state.lock().unwrap().app;
                xml(&format!(
                    "<hostname>{}</hostname><uniqueid>{}</uniqueid><appversion>7.1.431.-1</appversion><HttpsPort>{}</HttpsPort><ExternalPort>{}</ExternalPort><ServerCodecModeSupport>{}</ServerCodecModeSupport><PairStatus>{}</PairStatus><currentgame>{app}</currentgame><state>SUNSHINE_SERVER_{}</state>",
                    self.name, self.name, self.ports[HTTPS], self.ports[HTTP], if self.hdr { 0x20001 } else { 1 }, u8::from(secure), if app == 0 { "FREE" } else { "BUSY" }
                ))
            }
            "pair" => self.pair(&q),
            "applist" => xml(
                "<App><AppTitle>Desktop</AppTitle><ID>1</ID><IsHdrSupported>0</IsHdrSupported></App><App><AppTitle>Test &amp; Game</AppTitle><ID>2</ID><IsHdrSupported>1</IsHdrSupported></App>",
            ),
            "launch" | "resume" => {
                let key = q.get("rikey").and_then(|k| hex::decode(k).ok()).and_then(|k| Key::try_from(k).ok());
                let id = q.get("rikeyid").and_then(|k| k.parse().ok());
                let (Some(key), Some(id)) = (key, id) else {
                    return (400, String::new());
                };
                let shown: serde_json::Map<String, V> = q
                    .iter()
                    .filter(|(k, _)| !matches!(k.as_str(), "rikey" | "rikeyid" | "uniqueid" | "uuid"))
                    .map(|(k, v)| (k.clone(), json!(v)))
                    .collect();
                say(json!({"event":route,"query":shown}));
                let mut state = self.state.lock().unwrap();
                state.session = Some((key, id));
                state.app = q.get("appid").and_then(|a| a.parse().ok()).unwrap_or(state.app);
                xml(&format!(
                    "<gamesession>1</gamesession><sessionUrl0>rtspenc://127.0.0.1:{}</sessionUrl0>",
                    self.ports[RTSP]
                ))
            }
            "cancel" => {
                self.state.lock().unwrap().app = 0;
                say(json!({"event":"cancel"}));
                xml("<cancel>1</cancel>")
            }
            "clipboard" => self.clipboard(body),
            _ => (404, String::new()),
        }
    }
    fn serve(&self, stream: impl Read + Write, secure: bool) {
        let mut stream = BufReader::new(stream);
        loop {
            let (mut target, mut length, mut keep) = (String::new(), 0usize, false);
            loop {
                let mut line = String::new();
                if stream.read_line(&mut line).unwrap_or(0) == 0 {
                    return;
                }
                let line = line.trim_end();
                if target.is_empty() {
                    target = line.split(' ').nth(1).unwrap_or("/").into();
                    keep = line.ends_with("HTTP/1.1");
                } else if let Some((k, v)) = line.split_once(':') {
                    if k.eq_ignore_ascii_case("content-length") {
                        length = v.trim().parse().unwrap_or(0);
                    }
                    keep &= !(k.eq_ignore_ascii_case("connection") && v.trim() == "close");
                } else {
                    break;
                }
            }
            let mut body = vec![0; length.min(8 << 20)];
            if stream.read_exact(&mut body).is_err() {
                return;
            }
            let (status, reply) = self.answer(&target, &body, secure);
            let head = format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\n\r\n", reply.len());
            if stream.get_mut().write_all(&[head.as_bytes(), reply.as_bytes()].concat()).is_err() || !keep {
                return;
            }
        }
    }
    fn rtsp(self: &Arc<Self>, listener: TcpListener, udp: [UdpSocket; 2]) {
        let nonce = |seq: u32, origin: u8| {
            let mut v = [0; 12];
            v[..4].copy_from_slice(&seq.to_le_bytes());
            v[10] = origin;
            v[11] = b'R';
            v
        };
        for mut stream in listener.incoming().flatten() {
            let mut head = [0; 24];
            let Some((key, id)) = self.state.lock().unwrap().session else { continue };
            if stream.read_exact(&mut head).is_err() {
                continue;
            }
            let size = u32::from_be_bytes(head[..4].try_into().unwrap()) & 0x7fff_ffff;
            let seq = u32::from_be_bytes(head[4..8].try_into().unwrap());
            let mut data = vec![0; size.min(1 << 20) as usize];
            if stream.read_exact(&mut data).is_err() {
                continue;
            }
            let Ok(plain) =
                decrypt_aead(Cipher::aes_128_gcm(), &key, Some(&nonce(seq, b'C')), b"", &data, &head[8..])
            else {
                continue;
            };
            let request = String::from_utf8_lossy(&plain).into_owned();
            let mut words = request.split_whitespace();
            let (method, target) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
            let port = |i: usize| format!("Session: 1;timeout=90\r\nTransport: server_port={}\r\nX-SS-Ping-Payload: {TOKEN}\r\nX-SS-Connect-Data: 7\r\n", self.ports[i]);
            let describe_body = format!(
                "v=0\r\na=x-ss-general.featureFlags:{}\r\na=x-ss-general.encryptionSupported:7\r\na=fmtp:97 surround-params=21101\r\n{}",
                if self.touch { 3 } else { 2 },
                if self.hdr { "a=rtpmap:98 AV1/90000\r\n" } else { "" }
            );
            let (extra, body) = match (method, target) {
                ("DESCRIBE", _) => (String::new(), describe_body.as_str()),
                ("SETUP", t) if t.contains("audio") => (port(AUDIO), ""),
                ("SETUP", t) if t.contains("video") => (port(VIDEO), ""),
                ("SETUP", _) => (port(CONTROL), ""),
                _ => (String::new(), ""),
            };
            if method == "PLAY" {
                let (host, udp) = (self.clone(), udp.each_ref().map(|s| s.try_clone().unwrap()));
                thread::spawn(move || host.media(udp, key, id));
            }
            let reply = format!("RTSP/1.0 200 OK\r\nCSeq: {seq}\r\n{extra}\r\n{body}");
            let mut tag = [0; 16];
            let sealed =
                encrypt_aead(Cipher::aes_128_gcm(), &key, Some(&nonce(seq, b'H')), b"", reply.as_bytes(), &mut tag)
                    .unwrap();
            let size = (sealed.len() as u32 | 0x8000_0000).to_be_bytes();
            let _ = stream.write_all(&[size.as_slice(), &seq.to_be_bytes(), &tag, &sealed].concat());
        }
    }
    fn media(&self, [audio, video]: [UdpSocket; 2], key: Key, id: u32) {
        let picture: &[u8] = if self.hdr {
            include_bytes!("../tests/media/hdr10.obu")
        } else {
            include_bytes!("../src/decoder-probe.h264")
        };
        let mut to: [Option<SocketAddr>; 2] = [None; 2];
        for s in [&audio, &video] {
            s.set_nonblocking(true).unwrap();
        }
        let mut n = 0u32;
        while self.state.lock().unwrap().session == Some((key, id)) {
            for (i, s) in [&audio, &video].into_iter().enumerate() {
                let mut ping = [0; 64];
                while let Ok((len, from)) = s.recv_from(&mut ping) {
                    if ping[..len].starts_with(TOKEN.as_bytes()) {
                        to[i] = Some(from);
                    }
                }
            }
            if let Some(to) = to[1] {
                let mut packet = vec![0; 16];
                packet[0] = 0x90;
                packet[2..4].copy_from_slice(&(n as u16).to_be_bytes());
                packet.extend((n << 8).to_le_bytes());
                packet.extend((n + 1).to_le_bytes());
                packet.extend([7, 0, 0, 0]);
                packet.extend((1u32 << 22).to_le_bytes());
                let mut frame = [1, 0, 0, 0, 0, 0, 0, 0];
                frame[4..6].copy_from_slice(&((picture.len() + 8) as u16).to_le_bytes());
                packet.extend(frame);
                packet.extend(picture);
                let (mut iv, mut tag) = ([0; 12], [0; 16]);
                iv[..4].copy_from_slice(&n.to_le_bytes());
                iv[11] = b'V';
                let sealed = encrypt_aead(Cipher::aes_128_gcm(), &key, Some(&iv), b"", &packet, &mut tag).unwrap();
                let _ = video.send_to(&[iv.as_slice(), &n.to_le_bytes(), &tag, &sealed].concat(), to);
            }
            if let Some(to) = to[0] {
                let mut iv = [0; 16];
                iv[..4].copy_from_slice(&id.wrapping_add(n & 0xffff).to_be_bytes());
                let sealed = encrypt(Cipher::aes_128_cbc(), &key, Some(&iv), &[0xfc, 0xff, 0xfe]).unwrap();
                let mut packet = vec![0x80, 97];
                packet.extend((n as u16).to_be_bytes());
                packet.extend([0; 8]);
                packet.extend(sealed);
                let _ = audio.send_to(&packet, to);
            }
            n += 1;
            thread::sleep(Duration::from_millis(33));
        }
    }
    fn control(&self, socket: UdpSocket) {
        use rusty_enet::{Event, Host as Enet, HostSettings, Packet};
        let mut enet = Enet::new(
            socket,
            HostSettings { peer_limit: 4, channel_limit: 48, ..Default::default() },
        )
        .unwrap();
        let mut peer = None;
        let mut sequence = 0u32;
        let nonce = |seq: u32, origin: u8| {
            let mut v = [0; 12];
            v[..4].copy_from_slice(&seq.to_le_bytes());
            v[10] = origin;
            v[11] = b'C';
            v
        };
        loop {
            while let Ok(Some(event)) = enet.service() {
                match event {
                    Event::Connect { peer: p, .. } => {
                        peer = Some(p.id());
                        say(json!({"event":"connected"}));
                    }
                    Event::Disconnect { peer: p, .. } => {
                        if peer == Some(p.id()) {
                            peer = None;
                            self.state.lock().unwrap().session = None;
                        }
                        say(json!({"event":"disconnected"}));
                    }
                    Event::Receive { packet, channel_id, .. } => {
                        let data = packet.data();
                        let Some((key, _)) = self.state.lock().unwrap().session else { continue };
                        if data.len() < 28 {
                            continue;
                        }
                        let seq = u32::from_le_bytes(data[4..8].try_into().unwrap());
                        let Ok(plain) = decrypt_aead(Cipher::aes_128_gcm(), &key, Some(&nonce(seq, b'C')), b"", &data[24..], &data[8..24]) else {
                            say(json!({"event":"bad-packet"}));
                            continue;
                        };
                        let kind = u16::from_le_bytes([plain[0], plain[1]]);
                        // Pings and picture requests would drown everything else.
                        if !matches!(kind, 0x0200 | 0x0302 | 0x0307) {
                            say(json!({"event":"control","type":kind,"channel":channel_id,"hex":hex::encode(&plain[4..])}));
                        }
                    }
                }
            }
            let (outgoing, session) = {
                let mut state = self.state.lock().unwrap();
                (std::mem::take(&mut state.outgoing), state.session)
            };
            if let (Some(peer), Some((key, _))) = (peer, session) {
                for (kind, payload) in outgoing {
                    let plain = [&kind.to_le_bytes()[..], &(payload.len() as u16).to_le_bytes(), &payload].concat();
                    let mut tag = [0; 16];
                    let sealed = encrypt_aead(Cipher::aes_128_gcm(), &key, Some(&nonce(sequence, b'H')), b"", &plain, &mut tag).unwrap();
                    let packet = [&1u16.to_le_bytes()[..], &((sealed.len() + 20) as u16).to_le_bytes(), &sequence.to_le_bytes(), &tag, &sealed].concat();
                    sequence += 1;
                    let _ = enet.peer_mut(peer).send(0, &Packet::reliable(packet));
                }
            }
            thread::sleep(Duration::from_millis(2));
        }
    }
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let port: u16 = args.get(1).and_then(|p| p.parse().ok()).expect("fake_host PORT NAME [no-clipboard]");
    let key = PKey::from_rsa(Rsa::generate(2048).unwrap()).unwrap();
    let mut name = X509NameBuilder::new().unwrap();
    name.append_entry_by_text("CN", "Sunshine Gamestream Host").unwrap();
    let name = name.build();
    let mut cert = X509::builder().unwrap();
    cert.set_version(2).unwrap();
    cert.set_subject_name(&name).unwrap();
    cert.set_issuer_name(&name).unwrap();
    cert.set_pubkey(&key).unwrap();
    cert.set_not_before(&Asn1Time::days_from_now(0).unwrap()).unwrap();
    cert.set_not_after(&Asn1Time::days_from_now(2).unwrap()).unwrap();
    cert.sign(&key, MessageDigest::sha256()).unwrap();
    let cert = cert.build();
    let mut tls = SslAcceptor::mozilla_intermediate(SslMethod::tls()).unwrap();
    tls.set_private_key(&key).unwrap();
    tls.set_certificate(&cert).unwrap();
    tls.set_verify_callback(SslVerifyMode::PEER | SslVerifyMode::FAIL_IF_NO_PEER_CERT, |_, _| true);
    let tls = Arc::new(tls.build());
    let tcp = [port, 0, 0].map(|p| TcpListener::bind(("127.0.0.1", p)).unwrap());
    let udp = [(); 3].map(|_| UdpSocket::bind("127.0.0.1:0").unwrap());
    let t = tcp.each_ref().map(|l| l.local_addr().unwrap().port());
    let u = udp.each_ref().map(|s| s.local_addr().unwrap().port());
    let host = Arc::new(Host {
        name: args.get(2).cloned().unwrap_or("Fake".into()),
        clipboard: !args.iter().any(|a| a == "no-clipboard"),
        hdr: args.iter().any(|a| a == "hdr"),
        touch: !args.iter().any(|a| a == "no-touch"),
        key,
        cert,
        state: Mutex::default(),
        ports: [t[0], t[1], t[2], u[0], u[1], u[2]],
    });
    let [plain, secure, rtsp] = tcp;
    let [audio, video, control] = udp;
    let h = host.clone();
    thread::spawn(move || {
        for s in plain.incoming().flatten() {
            let h = h.clone();
            thread::spawn(move || h.serve(s, false));
        }
    });
    let h = host.clone();
    thread::spawn(move || {
        for s in secure.incoming().flatten() {
            let (h, tls) = (h.clone(), tls.clone());
            thread::spawn(move || {
                if let Ok(s) = tls.accept(s) {
                    h.serve(s, true);
                }
            });
        }
    });
    let h = host.clone();
    thread::spawn(move || h.rtsp(rtsp, [audio, video]));
    let h = host.clone();
    thread::spawn(move || h.control(control));
    say(json!({"event":"ready","port":host.ports[HTTP]}));
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(command) = serde_json::from_str::<V>(&line) else { continue };
        let mut state = host.state.lock().unwrap();
        if let Some(pin) = command["pin"].as_str() {
            state.pin = Some(pin.into());
        }
        if let Some(text) = command["copy"].as_str() {
            state.revision += 1;
            state.text = Some(text.into());
        }
        if let (Some(kind), Some(data)) = (command["control"].as_u64(), command["hex"].as_str()) {
            state.outgoing.push((kind as u16, hex::decode(data).unwrap_or_default()));
        }
        if command["quit"] == true {
            break;
        }
    }
}
