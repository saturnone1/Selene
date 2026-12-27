// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! A minimal GameStream host for checks without a real PC. It pairs, launches
//! "Desktop", loops a short H.264 clip with silent Opus audio and prints every
//! input packet as one JSON line. Never bind it outside a test machine.
//!
//! Usage: test_host IP PORT CLIP. PORT is HTTP, PORT+1 HTTPS, then RTSP, audio,
//! video and control. Lines on stdin set the pairing PIN, or with "rumble LOW HIGH"
//! make the client's first controller vibrate.
use openssl::{
    asn1::Asn1Time,
    bn::BigNum,
    hash::MessageDigest,
    pkey::{PKey, Private},
    rsa::Rsa,
    sha::sha256,
    sign::{Signer, Verifier},
    ssl::{SslAcceptor, SslMethod, SslVerifyMode},
    symm::{Cipher, Crypter, Mode, decrypt_aead, encrypt, encrypt_aead},
    x509::{X509, X509NameBuilder},
};
use rusty_enet::{Event, Host as Enet, HostSettings, Packet};
use serde_json::json;
use std::{
    collections::HashMap,
    error::Error,
    io::{BufRead, BufReader, Read, Write},
    net::{IpAddr, TcpListener, UdpSocket},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Default)]
struct Pairing {
    key: Vec<u8>,
    client: Option<X509>,
    challenge: [u8; 16],
    proof: Vec<u8>,
    trusted: Option<Vec<u8>>,
}
#[derive(Default)]
struct Session {
    key: [u8; 16],
    key_id: u32,
    launched: bool,
    generation: u32,
}
struct Host {
    ip: IpAddr,
    port: u16,
    cert: X509,
    key: PKey<Private>,
    pin: Mutex<Option<String>>,
    pairing: Mutex<Pairing>,
    session: Mutex<Session>,
    rumble: Mutex<Option<[u16; 2]>>,
}

fn report(value: serde_json::Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{value}").and_then(|_| out.flush());
}
fn random() -> Result<[u8; 16]> {
    let mut bytes = [0; 16];
    openssl::rand::rand_bytes(&mut bytes)?;
    Ok(bytes)
}
fn certificate() -> Result<(X509, PKey<Private>)> {
    let key = PKey::from_rsa(Rsa::generate(2048)?)?;
    let mut name = X509NameBuilder::new()?;
    name.append_entry_by_text("CN", "Selene test host")?;
    let name = name.build();
    let mut cert = X509::builder()?;
    cert.set_version(2)?;
    let serial = BigNum::from_slice(&random()?)?.to_asn1_integer()?;
    cert.set_serial_number(&serial)?;
    cert.set_subject_name(&name)?;
    cert.set_issuer_name(&name)?;
    cert.set_pubkey(&key)?;
    cert.set_not_before(Asn1Time::days_from_now(0)?.as_ref())?;
    cert.set_not_after(Asn1Time::days_from_now(2)?.as_ref())?;
    cert.sign(&key, MessageDigest::sha256())?;
    Ok((cert.build(), key))
}
fn ecb(mode: Mode, key: &[u8], input: &[u8]) -> Result<Vec<u8>> {
    let mut ctx = Crypter::new(Cipher::aes_128_ecb(), mode, key, None)?;
    ctx.pad(false);
    let mut out = vec![0; input.len() + 16];
    let n = ctx.update(input, &mut out)?;
    let end = ctx.finalize(&mut out[n..])?;
    out.truncate(n + end);
    Ok(out)
}

impl Host {
    fn pair(&self, args: &HashMap<String, String>, secure: bool) -> Result<String> {
        let get = |key: &str| -> Result<Vec<u8>> {
            Ok(hex::decode(args.get(key).ok_or("missing field")?)?)
        };
        let mut state = self.pairing.lock().unwrap();
        if args.get("phrase").is_some_and(|p| p == "getservercert") {
            let deadline = Instant::now() + Duration::from_secs(60);
            let pin = loop {
                if let Some(pin) = self.pin.lock().unwrap().take() {
                    break pin;
                }
                if Instant::now() > deadline {
                    return Err("no PIN".into());
                }
                thread::sleep(Duration::from_millis(50));
            };
            state.key = sha256(&[get("salt")?, pin.into_bytes()].concat())[..16].to_vec();
            state.client = Some(X509::from_pem(&get("clientcert")?)?);
            return Ok(format!("<plaincert>{}</plaincert>", hex::encode(self.cert.to_pem()?)));
        }
        if args.contains_key("clientchallenge") {
            let challenge = ecb(Mode::Decrypt, &state.key, &get("clientchallenge")?)?;
            let digest = sha256(
                &[&challenge, self.cert.signature().as_slice(), &[9; 16]].concat(),
            );
            state.challenge = random()?;
            let reply = ecb(
                Mode::Encrypt,
                &state.key,
                &[&digest[..], &state.challenge].concat(),
            )?;
            return Ok(format!(
                "<challengeresponse>{}</challengeresponse>",
                hex::encode(reply)
            ));
        }
        if args.contains_key("serverchallengeresp") {
            state.proof = ecb(Mode::Decrypt, &state.key, &get("serverchallengeresp")?)?;
            let mut sign = Signer::new(MessageDigest::sha256(), &self.key)?;
            sign.update(&[9; 16])?;
            let secret = [&[9; 16][..], &sign.sign_to_vec()?].concat();
            return Ok(format!("<pairingsecret>{}</pairingsecret>", hex::encode(secret)));
        }
        if args.contains_key("clientpairingsecret") {
            let data = get("clientpairingsecret")?;
            let (secret, signature) = data.split_at(16);
            let client = state.client.clone().ok_or("no client")?;
            let public = client.public_key()?;
            let mut verify = Verifier::new(MessageDigest::sha256(), &public)?;
            verify.update(secret)?;
            let proof = sha256(
                &[&state.challenge, client.signature().as_slice(), secret].concat(),
            );
            if !verify.verify(signature)? || proof[..] != state.proof[..] {
                return Err("client proof rejected".into());
            }
            state.trusted = Some(client.to_der()?);
            report(json!({"event":"paired"}));
            return Ok(String::new());
        }
        if secure {
            return Ok(String::new());
        }
        Err("unknown pairing stage".into())
    }
    fn route(&self, target: &str, secure: bool) -> Result<String> {
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let args: HashMap<_, _> = query
            .split('&')
            .filter_map(|p| p.split_once('='))
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect();
        match (path, secure) {
            ("/serverinfo", _) => Ok(format!(
                "<hostname>Test host</hostname><uniqueid>test-host</uniqueid><PairStatus>{}</PairStatus><HttpsPort>{}</HttpsPort><currentgame>{}</currentgame><ServerCodecModeSupport>1</ServerCodecModeSupport>",
                u8::from(secure),
                self.port + 1,
                u8::from(self.session.lock().unwrap().launched)
            )),
            ("/pair", _) => Ok(format!("<paired>1</paired>{}", self.pair(&args, secure)?)),
            ("/applist", true) => Ok("<App><AppTitle>Desktop</AppTitle><ID>1</ID></App>".into()),
            ("/launch" | "/resume", true) => {
                let mut session = self.session.lock().unwrap();
                session.key = hex::decode(args.get("rikey").ok_or("no key")?)?
                    .try_into()
                    .map_err(|_| "key size")?;
                session.key_id = args.get("rikeyid").ok_or("no key ID")?.parse()?;
                session.launched = true;
                session.generation += 1;
                report(json!({"event":"launch","mode":args.get("mode")}));
                Ok(format!(
                    "<gamesession>1</gamesession><sessionUrl0>rtspenc://{}:{}</sessionUrl0>",
                    self.ip,
                    self.port + 2
                ))
            }
            ("/cancel", true) => {
                self.session.lock().unwrap().launched = false;
                Ok("<cancel>1</cancel>".into())
            }
            _ => Err("no route".into()),
        }
    }
    fn http(&self, stream: impl Read + Write, secure: bool) -> Result<()> {
        let mut reader = BufReader::new(stream);
        let mut request = String::new();
        reader.read_line(&mut request)?;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line)? < 3 {
                break;
            }
        }
        let target = request.split_whitespace().nth(1).ok_or("bad request")?;
        let (status, body) = match self.route(target, secure) {
            Ok(fields) => (200, fields),
            Err(e) => {
                eprintln!("{}: {e}", target.split('?').next().unwrap_or(""));
                (404, String::new())
            }
        };
        let body = format!("<?xml version=\"1.0\"?><root status_code=\"{status}\">{body}</root>");
        let stream = reader.get_mut();
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )?;
        stream.flush()?;
        Ok(())
    }
    fn https(self: &Arc<Self>) -> Result<()> {
        let mut acceptor = SslAcceptor::mozilla_intermediate(SslMethod::tls())?;
        acceptor.set_private_key(&self.key)?;
        acceptor.set_certificate(&self.cert)?;
        let host = self.clone();
        acceptor.set_verify_callback(
            SslVerifyMode::PEER | SslVerifyMode::FAIL_IF_NO_PEER_CERT,
            move |_, ctx| {
                let peer = ctx.current_cert().and_then(|c| c.to_der().ok());
                peer.is_some() && peer == host.pairing.lock().unwrap().trusted
            },
        );
        let acceptor = acceptor.build();
        for tcp in TcpListener::bind((self.ip, self.port + 1))?.incoming() {
            let tcp = tcp?;
            match acceptor.accept(tcp) {
                Ok(mut tls) => {
                    if let Err(e) = self.http(&mut tls, true) {
                        eprintln!("https: {e}");
                    }
                    let _ = tls.shutdown();
                }
                Err(e) => eprintln!("tls: {e}"),
            }
        }
        Ok(())
    }
    fn rtsp(&self) -> Result<()> {
        fn iv(seq: u32, origin: u8) -> [u8; 12] {
            let mut v = [0; 12];
            v[..4].copy_from_slice(&seq.to_le_bytes());
            v[10] = origin;
            v[11] = b'R';
            v
        }
        for tcp in TcpListener::bind((self.ip, self.port + 2))?.incoming() {
            let mut tcp = tcp?;
            let key = self.session.lock().unwrap().key;
            let mut head = [0; 24];
            tcp.read_exact(&mut head)?;
            let size = u32::from_be_bytes(head[..4].try_into()?) & 0x7fffffff;
            let seq = u32::from_be_bytes(head[4..8].try_into()?);
            let mut data = vec![0; size as usize];
            tcp.read_exact(&mut data)?;
            let gcm = Cipher::aes_128_gcm();
            let text = decrypt_aead(gcm, &key, Some(&iv(seq, b'C')), b"", &data, &head[8..])?;
            let text = String::from_utf8(text)?;
            let line = text.lines().next().unwrap_or("");
            let setup = |port: u16| {
                format!(
                    "Session: 1;timeout=90\r\nTransport: server_port={}\r\nX-SS-Ping-Payload: 0123456789ABCDEF\r\nX-SS-Connect-Data: 7\r\n",
                    self.port + port
                )
            };
            let (extra, body) = if line.starts_with("DESCRIBE") {
                (String::new(), "v=0\r\na=rtpmap:96 H264/90000\r\n")
            } else if line.contains("streamid=audio") {
                (setup(3), "")
            } else if line.contains("streamid=video") {
                (setup(4), "")
            } else if line.starts_with("SETUP") {
                (setup(5), "")
            } else {
                (String::new(), "")
            };
            let reply = format!("RTSP/1.0 200 OK\r\nCSeq: {seq}\r\n{extra}\r\n{body}");
            let mut tag = [0; 16];
            let iv = iv(seq, b'H');
            let cipher = encrypt_aead(gcm, &key, Some(&iv), b"", reply.as_bytes(), &mut tag)?;
            let size = cipher.len() as u32 | 0x80000000;
            tcp.write_all(&[&size.to_be_bytes()[..], &seq.to_be_bytes(), &tag, &cipher].concat())?;
        }
        Ok(())
    }
    fn control(&self) -> Result<()> {
        let socket = UdpSocket::bind((self.ip, self.port + 5))?;
        let settings = HostSettings {
            peer_limit: 4,
            channel_limit: 32,
            ..Default::default()
        };
        let mut enet = Enet::new(socket, settings).map_err(|_| "control socket")?;
        let mut seq = 0u32;
        loop {
            if let Some([low, high]) = self.rumble.lock().unwrap().take() {
                let mut plain = vec![];
                for word in [0x010b, 10, 0, 0, 0, low, high] {
                    plain.extend(u16::to_le_bytes(word));
                }
                let key = self.session.lock().unwrap().key;
                let (mut iv, mut tag) = ([0; 12], [0; 16]);
                iv[..4].copy_from_slice(&seq.to_le_bytes());
                iv[10..].copy_from_slice(b"HC");
                let gcm = Cipher::aes_128_gcm();
                let body = encrypt_aead(gcm, &key, Some(&iv), b"", &plain, &mut tag)?;
                let mut data = 1u16.to_le_bytes().to_vec();
                data.extend((body.len() as u16 + 20).to_le_bytes());
                data.extend(seq.to_le_bytes());
                data.extend([&tag[..], &body].concat());
                enet.broadcast(0, &Packet::reliable(data.as_slice()));
                seq += 1;
            }
            while let Some(event) = enet.service()? {
                match event {
                    Event::Connect { .. } => report(json!({"event":"control"})),
                    Event::Disconnect { .. } => report(json!({"event":"disconnect"})),
                    Event::Receive { packet, .. } => {
                        let data = packet.data();
                        let key = self.session.lock().unwrap().key;
                        let mut iv = [0; 12];
                        iv[..4].copy_from_slice(&data[4..8]);
                        iv[10..].copy_from_slice(b"CC");
                        let gcm = Cipher::aes_128_gcm();
                        let plain =
                            decrypt_aead(gcm, &key, Some(&iv), b"", &data[24..], &data[8..24])?;
                        // Input: size (BE), magic (LE), body.
                        if plain.len() >= 12 && plain[..2] == 0x0206u16.to_le_bytes() {
                            let magic = u32::from_le_bytes(plain[8..12].try_into()?);
                            report(json!({"event":"input","magic":magic,"body":hex::encode(&plain[12..])}));
                        }
                    }
                }
            }
            thread::sleep(Duration::from_millis(2));
        }
    }
    /// Send to whoever pinged last, at a steady rate.
    fn media(
        &self,
        port: u16,
        period: Duration,
        mut packets: impl FnMut(&Session, u32) -> Result<Vec<Vec<u8>>>,
    ) -> Result<()> {
        let socket = UdpSocket::bind((self.ip, self.port + port))?;
        socket.set_nonblocking(true)?;
        let (mut peer, mut seen, mut generation, mut n) = (None, Instant::now(), 0, 0u32);
        let mut next = Instant::now();
        loop {
            let mut ping = [0; 64];
            while let Ok((_, address)) = socket.recv_from(&mut ping) {
                peer = Some(address);
                seen = Instant::now();
            }
            if seen.elapsed() > Duration::from_secs(2) {
                peer = None;
            }
            if let Some(peer) = peer {
                let session = self.session.lock().unwrap();
                if generation != session.generation {
                    generation = session.generation;
                    n = 0;
                }
                let batch = packets(&session, n)?;
                drop(session);
                for packet in batch {
                    let _ = socket.send_to(&packet, peer);
                }
                n += 1;
            }
            next = (next + period).max(Instant::now());
            thread::sleep(next.saturating_duration_since(Instant::now()));
        }
    }
    fn video(&self, clip: Vec<u8>) -> Result<()> {
        let marker = [0, 0, 0, 1, 9];
        let mut starts: Vec<_> = (0..clip.len() - 5)
            .filter(|&i| clip[i..i + 5] == marker)
            .collect();
        starts.push(clip.len());
        let frames: Vec<_> = starts.windows(2).map(|w| &clip[w[0]..w[1]]).collect();
        let mut index = 0u32;
        self.media(4, Duration::from_millis(33), move |session, n| {
            const SIZE: usize = 1000;
            let frame = frames[n as usize % frames.len()];
            let mut data = vec![1, 0, 0, 0, 0, 0, 0, 0];
            data.extend_from_slice(frame);
            let count = data.len().div_ceil(SIZE);
            let tail = data.len() - (count - 1) * SIZE;
            data[4..6].copy_from_slice(&(tail as u16).to_le_bytes());
            data.chunks(SIZE)
                .enumerate()
                .map(|(i, chunk)| {
                    let mut plain = vec![0u8; 28];
                    plain[0] = 0x80;
                    plain[12..16].copy_from_slice(&(index << 8).to_le_bytes());
                    plain[16..20].copy_from_slice(&(n + 1).to_le_bytes());
                    plain[20] = 1 | if i == 0 { 4 } else { 0 } | if i + 1 == count { 2 } else { 0 };
                    let fec = ((count as u32) << 22) | ((i as u32) << 12);
                    plain[24..28].copy_from_slice(&fec.to_le_bytes());
                    plain.extend_from_slice(chunk);
                    index = (index + 1) & 0xffffff;
                    let mut iv = [0; 12];
                    iv[..4].copy_from_slice(&index.to_le_bytes());
                    iv[4..8].copy_from_slice(&n.to_le_bytes());
                    let mut tag = [0; 16];
                    let gcm = Cipher::aes_128_gcm();
                    let body = encrypt_aead(gcm, &session.key, Some(&iv), b"", &plain, &mut tag)?;
                    Ok([&iv[..], &[0; 4], &tag, &body].concat())
                })
                .collect()
        })
    }
    fn audio(&self) -> Result<()> {
        self.media(3, Duration::from_millis(20), |session, n| {
            let seq = n as u16;
            let mut iv = [0; 16];
            iv[..4].copy_from_slice(&session.key_id.wrapping_add(seq.into()).to_be_bytes());
            // 20 ms of stereo silence.
            let silence = [0xfc, 0xff, 0xfe];
            let body = encrypt(Cipher::aes_128_cbc(), &session.key, Some(&iv), &silence)?;
            let mut packet = vec![0x80, 97, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            packet[2..4].copy_from_slice(&seq.to_be_bytes());
            packet.extend(body);
            Ok(vec![packet])
        })
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let [_, ip, port, clip] = &args[..] else {
        return Err("usage: test_host IP PORT CLIP".into());
    };
    let clip = std::fs::read(clip)?;
    let (cert, key) = certificate()?;
    let host = Arc::new(Host {
        ip: ip.parse()?,
        port: port.parse()?,
        cert,
        key,
        pin: Mutex::default(),
        pairing: Mutex::default(),
        session: Mutex::default(),
        rumble: Mutex::default(),
    });
    let run = |name: &'static str, work: Box<dyn FnOnce(&Arc<Host>) -> Result<()> + Send>| {
        let host = host.clone();
        thread::spawn(move || {
            if let Err(e) = work(&host) {
                eprintln!("{name}: {e}");
                std::process::exit(1);
            }
        });
    };
    let http = TcpListener::bind((host.ip, host.port))?;
    run("https", Box::new(|h| h.https()));
    run("rtsp", Box::new(|h| h.rtsp()));
    run("control", Box::new(|h| h.control()));
    run("video", Box::new(move |h| h.video(clip)));
    run("audio", Box::new(|h| h.audio()));
    let web = host.clone();
    thread::spawn(move || {
        for tcp in http.incoming().flatten() {
            let host = web.clone();
            thread::spawn(move || {
                if let Err(e) = host.http(tcp, false) {
                    eprintln!("http: {e}");
                }
            });
        }
    });
    report(json!({"event":"ready"}));
    // Lives until the test closes stdin.
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if let Some(motors) = line.strip_prefix("rumble ") {
            let (low, high) = motors.split_once(' ').ok_or("rumble LOW HIGH")?;
            *host.rumble.lock().unwrap() = Some([low.parse()?, high.parse()?]);
        } else {
            *host.pin.lock().unwrap() = Some(line);
        }
    }
    Ok(())
}
