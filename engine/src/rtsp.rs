// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Encrypted Sunshine RTSP session description after an authenticated launch.
use openssl::symm::{Cipher, decrypt_aead, encrypt_aead};
use std::{
    error::Error,
    io::{Read, Write},
    net::{IpAddr, SocketAddr, TcpStream},
    time::Duration,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn iv(seq: u32, origin: u8) -> [u8; 12] {
    let mut v = [0; 12];
    v[..4].copy_from_slice(&seq.to_le_bytes());
    v[10] = origin;
    v[11] = b'R';
    v
}
struct Session<'a> {
    cancel: Option<crate::control::Cancellation>,
    endpoint: SocketAddr,
    key: &'a [u8; 16],
    seq: u32,
    id: String,
}
impl Session<'_> {
    fn request(&mut self, method: &str, target: &str, extra: &str, body: &str) -> Result<String> {
        self.seq = self.seq.checked_add(1).ok_or("sequence exhausted")?;
        let seq = self.seq;
        let key = self.key;
        let endpoint = self.endpoint;
        let session = if self.id.is_empty() {
            String::new()
        } else {
            format!("Session: {}\r\n", self.id)
        };
        let message = format!(
            "{method} {target} RTSP/1.0\r\nCSeq: {seq}\r\nX-GS-ClientVersion: 14\r\nHost: {}\r\n{session}{extra}\r\n{body}",
            endpoint.ip()
        );
        let mut tag = [0; 16];
        let ciphertext = encrypt_aead(
            Cipher::aes_128_gcm(),
            key,
            Some(&iv(seq, b'C')),
            b"",
            message.as_bytes(),
            &mut tag,
        )?;
        let mut stream = TcpStream::connect_timeout(&endpoint, Duration::from_secs(5))?;
        if let Some(cancel) = &self.cancel {
            crate::control::Abort::watch(cancel, &stream)?;
        }
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let size = ciphertext.len() as u32 | 0x80000000;
        stream.write_all(
            &[
                size.to_be_bytes().as_slice(),
                &seq.to_be_bytes(),
                &tag,
                &ciphertext,
            ]
            .concat(),
        )?;
        let mut header = [0; 24];
        stream.read_exact(&mut header)?;
        let size = u32::from_be_bytes(header[..4].try_into()?);
        if !(0x80000001..=0x80100000).contains(&size) {
            return Err("invalid encrypted RTSP length".into());
        }
        let host_seq = u32::from_be_bytes(header[4..8].try_into()?);
        let mut data = vec![0; (size & 0x7fffffff) as usize];
        stream.read_exact(&mut data)?;
        let plain = decrypt_aead(
            Cipher::aes_128_gcm(),
            key,
            Some(&iv(host_seq, b'H')),
            b"",
            &data,
            &header[8..],
        )?;
        let (head, _) = std::str::from_utf8(&plain)?
            .split_once("\r\n\r\n")
            .ok_or("invalid RTSP response")?;
        if !head.starts_with("RTSP/1.0 200 ")
            || !head
                .lines()
                .filter_map(|l| l.split_once(':'))
                .any(|(k, v)| k.eq_ignore_ascii_case("CSeq") && v.trim().parse::<u32>() == Ok(seq))
        {
            let status = head
                .split_whitespace()
                .nth(1)
                .and_then(|code| code.parse::<u16>().ok());
            return Err(format!(
                "RTSP {method} rejected or out of sequence (status {status:?}, request {seq})"
            )
            .into());
        }
        Ok(String::from_utf8(plain)?)
    }
}
fn header<'a>(response: &'a str, name: &str) -> Result<&'a str> {
    response
        .lines()
        .take_while(|l| !l.is_empty())
        .filter_map(|l| l.split_once(':'))
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.trim())
        .ok_or_else(|| format!("missing RTSP header {name}").into())
}
pub fn describe(
    ip: IpAddr,
    url: &str,
    key: &[u8; 16],
    capture: Option<(crate::media::Sink<'_>, u32)>,
) -> Result<usize> {
    let endpoint: SocketAddr = url
        .strip_prefix("rtspenc://")
        .ok_or("peer did not negotiate encrypted RTSP")?
        .trim_end_matches('/')
        .parse()?;
    if endpoint.ip() != ip {
        return Err("RTSP address differs from approved host".into());
    }
    let mut session = Session {
        cancel: match &capture {
            Some((crate::media::Sink::Live(s), _)) => Some(s.cancel.clone()),
            _ => None,
        },
        endpoint,
        key,
        seq: 0,
        id: String::new(),
    };
    session.request("OPTIONS", url, "", "")?;
    let description = session.request("DESCRIBE", url, "Accept: application/sdp\r\n", "")?;
    let sdp = description
        .split_once("\r\n\r\n")
        .map(|(_, body)| body)
        .filter(|b| !b.is_empty())
        .ok_or("missing SDP")?;
    if let Some((dir, key_id)) = capture {
        let channels = match &dir {
            crate::media::Sink::Live(s) => s.settings.channels,
            _ => 2,
        };
        if let crate::media::Sink::Live(s) = &dir {
            s.host_features
                .store(host_features(sdp), std::sync::atomic::Ordering::Release);
        }
        let speakers = crate::media::Speakers::from_sdp(channels, sdp)?;
        let format = match &dir {
            crate::media::Sink::Live(s) => {
                s.video_format.load(std::sync::atomic::Ordering::Acquire)
            }
            _ => 0,
        };
        if (format == 1
            && !sdp.contains("sprop-parameter-sets=AAAAAU")
            && !sdp.contains("H265/90000"))
            || (format == 2 && !sdp.contains("AV1/90000"))
        {
            return Err("RTSP description does not offer the requested video codec".into());
        }
        let setup = "Transport: unicast;X-GS-ClientPort=50000-50001\r\n";
        let audio = session.request("SETUP", "streamid=audio/0/0", setup, "")?;
        session.id = header(&audio, "Session")?
            .split(';')
            .next()
            .unwrap_or("")
            .to_string();
        let video = session.request("SETUP", "streamid=video/0/0", setup, "")?;
        let control = session.request("SETUP", "streamid=control/13/0", setup, "")?;
        let control_port = header(&control, "Transport")?
            .strip_prefix("server_port=")
            .ok_or("invalid control port")?
            .parse()?;
        let connect_data = header(&control, "X-SS-Connect-Data")?.parse()?;
        let connect = |response: &str| -> Result<_> {
            let port = header(response, "Transport")?
                .strip_prefix("server_port=")
                .ok_or("invalid media port")?
                .parse()?;
            let token: [u8; 16] = header(response, "X-SS-Ping-Payload")?
                .as_bytes()
                .try_into()?;
            let socket =
                std::net::UdpSocket::bind(if ip.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" })?;
            socket.connect(SocketAddr::new(ip, port))?;
            Ok((socket, token))
        };
        let a = connect(&audio)?;
        let v = connect(&video)?;
        let announce = match &dir {
            crate::media::Sink::Live(surface) => {
                let mut settings = surface.settings.clone();
                settings.hdr = surface.hdr();
                settings.announce_for(format)
            }
            _ => crate::stream_settings::StreamSettings::default().announce(),
        };
        let headers = format!(
            "Content-Type: application/sdp\r\nContent-Length: {}\r\n",
            announce.len()
        );
        session.request("ANNOUNCE", "streamid=control/13/0", &headers, &announce)?;
        session.request("PLAY", "/", "", "")?;
        let controllers = matches!(&dir,crate::media::Sink::Live(s) if s.settings.controller);
        let control = crate::input::Control::open(
            SocketAddr::new(ip, control_port),
            connect_data,
            *key,
            controllers,
        )?;
        crate::media::capture(dir, key, key_id, a, v, control, speakers)?;
    }
    Ok(sdp.len())
}
/// Optional input messages the host understands: 1 pen and touch, 2 controller touch and motion.
fn host_features(sdp: &str) -> u32 {
    sdp.lines()
        .find_map(|line| line.trim().strip_prefix("a=x-ss-general.featureFlags:"))
        .and_then(|flags| flags.trim().parse().ok())
        .unwrap_or(0)
}
#[test]
fn features_come_from_the_session_description() {
    assert_eq!(host_features("v=0\r\na=x-ss-general.featureFlags:3 \r\na=other:1"), 3);
    assert_eq!(host_features("v=0\r\na=x-ss-general.featureFlags:oops"), 0);
    assert_eq!(host_features(""), 0);
}
