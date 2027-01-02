// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Reliable encrypted input for one approved Sunshine session.
use openssl::symm::{Cipher, encrypt_aead};
use rusty_enet::{Event, Host, HostSettings, Packet, PeerID};
use std::{
    collections::BTreeSet,
    error::Error,
    net::{SocketAddr, UdpSocket},
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
#[derive(Clone, Copy, Debug)]
pub enum Input {
    Key(u16, bool),
    Button(u8, bool),
    Position(i16, i16),
    Relative(i16, i16),
    Wheel(i16, bool),
    Gamepad(u8, u16, crate::gamepad::State),
    Extra(u8, crate::gamepad::Extra),
    Touch(crate::touchpad::TouchPoint),
    Release,
}
pub(crate) struct Control {
    host: Host<UdpSocket>,
    peer: PeerID,
    key: [u8; 16],
    sequence: u32,
    keys: BTreeSet<u16>,
    buttons: BTreeSet<u8>,
    touches: BTreeSet<u32>,
    ping: Instant,
    hdr: Option<crate::hdr::Mode>,
    feedback: Vec<(u16, crate::gamepad::Feedback)>,
}
/// 16 general channels, then one per controller for its buttons and one for its sensors.
const CONTROLLER_CHANNELS: usize = 48;
impl Control {
    pub fn open(address: SocketAddr, data: u32, key: [u8; 16], controllers: bool) -> Result<Self> {
        let sock = UdpSocket::bind(if address.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        })?;
        let mut host = Host::new(
            sock,
            HostSettings {
                peer_limit: 1,
                channel_limit: if controllers { CONTROLLER_CHANNELS } else { 16 },
                ..Default::default()
            },
        )?;
        let peer = host
            .connect(address, if controllers { CONTROLLER_CHANNELS } else { 16 }, data)?
            .id();
        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            if matches!(host.service()?, Some(Event::Connect { .. })) {
                break;
            }
            if Instant::now() >= deadline {
                return Err("control connection timed out".into());
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        let mut control = Self {
            host,
            peer,
            key,
            sequence: 0,
            keys: Default::default(),
            buttons: Default::default(),
            touches: Default::default(),
            ping: Instant::now(),
            hdr: None,
            feedback: vec![],
        };
        control.send(0, 0x0302, &[0, 0])?;
        control.send(0, 0x0307, &[0])?;
        Ok(control)
    }
    fn send(&mut self, channel: u8, ty: u16, payload: &[u8]) -> Result<()> {
        self.post(channel, ty, payload, true)
    }
    /// An unreliable message may be lost, but it never delays the ones after it.
    fn post(&mut self, channel: u8, ty: u16, payload: &[u8], reliable: bool) -> Result<()> {
        let seq = self.sequence;
        self.sequence = self
            .sequence
            .checked_add(1)
            .ok_or("control sequence exhausted")?;
        let mut iv = [0; 12];
        iv[..4].copy_from_slice(&seq.to_le_bytes());
        iv[10..].copy_from_slice(b"CC");
        let mut tag = [0; 16];
        let plain = [
            ty.to_le_bytes().as_slice(),
            &(payload.len() as u16).to_le_bytes(),
            payload,
        ]
        .concat();
        let cipher = encrypt_aead(
            Cipher::aes_128_gcm(),
            &self.key,
            Some(&iv),
            b"",
            &plain,
            &mut tag,
        )?;
        let len = u16::try_from(cipher.len() + 20)?;
        let data = [
            1u16.to_le_bytes().as_slice(),
            &len.to_le_bytes(),
            &seq.to_le_bytes(),
            &tag,
            &cipher,
        ]
        .concat();
        let channel = if usize::from(channel) < self.host.peer(self.peer).channel_count() {
            channel
        } else {
            0
        };
        self.host
            .peer_mut(self.peer)
            .send(channel, &if reliable { Packet::reliable(data) } else { Packet::unreliable(data) })?;
        self.host.flush();
        Ok(())
    }
    /// Latest HDR mode announced by the host since the previous call.
    pub fn take_hdr(&mut self) -> Option<crate::hdr::Mode> {
        self.hdr.take()
    }
    /// Rumble and other pad requests of the host since the previous call.
    pub fn take_feedback(&mut self) -> Vec<(u16, crate::gamepad::Feedback)> {
        std::mem::take(&mut self.feedback)
    }
    pub fn request_idr(&mut self) -> Result<()> {
        self.send(0, 0x0302, &[0, 0])
    }
    pub fn tick(&mut self) -> Result<()> {
        while let Some(event) = self.host.service()? {
            match event {
                Event::Disconnect { .. } => return Err("control disconnected".into()),
                Event::Receive { packet, .. } => {
                    match decrypt_host_packet(&self.key, packet.data()) {
                        Some((crate::hdr::CONTROL_HDR_MODE, body)) => {
                            self.hdr = crate::hdr::parse_mode(&body).or(self.hdr);
                        }
                        Some((ty, body)) => {
                            if let Some((slot, feedback)) = crate::gamepad::Feedback::parse(ty, &body) {
                                crate::gamepad::store(&mut self.feedback, slot, feedback);
                            }
                        }
                        None => {}
                    }
                }
                _ => {}
            }
        }
        if self.ping.elapsed() > Duration::from_millis(100) {
            self.send(0, 0x0200, &[4, 0, 0, 0, 0, 0, 0, 0])?;
            self.ping = Instant::now();
        }
        Ok(())
    }
    pub fn event(&mut self, event: Input) -> Result<()> {
        let mut reliable = true;
        let (magic, channel, body): (u32, u8, Vec<u8>) = match event {
            Input::Key(k, down) => {
                let changed = if down {
                    self.keys.insert(k)
                } else {
                    self.keys.remove(&k)
                };
                if !changed {
                    return Ok(());
                }
                let mods = [(0x10, 1), (0x11, 2), (0x12, 4), (0x5b, 8), (0x5c, 8)]
                    .iter()
                    .fold(
                        0,
                        |m, (key, bit)| if self.keys.contains(key) { m | bit } else { m },
                    );
                (
                    if down { 3 } else { 4 },
                    2,
                    [&[0u8][..], &k.to_le_bytes(), &[mods, 0, 0]].concat(),
                )
            }
            Input::Button(b, down) => {
                let changed = if down {
                    self.buttons.insert(b)
                } else {
                    self.buttons.remove(&b)
                };
                if !changed {
                    return Ok(());
                }
                (if down { 8 } else { 9 }, 3, vec![b])
            }
            Input::Wheel(amount, true) => (0x55000001, 3, amount.to_be_bytes().to_vec()),
            Input::Wheel(amount, false) => (
                10,
                3,
                [amount, amount, 0]
                    .iter()
                    .flat_map(|v| v.to_be_bytes())
                    .collect(),
            ),
            Input::Relative(x, y) => (7, 3, [x.to_be_bytes(), y.to_be_bytes()].concat()),
            Input::Position(x, y) => (
                5,
                3,
                [x, y, 0, 1279, 719]
                    .iter()
                    .flat_map(|v| v.to_be_bytes())
                    .collect(),
            ),
            Input::Gamepad(slot, mask, state) => (12, 16 + slot, state.wire(slot, mask)),
            Input::Extra(slot, extra) => {
                let (magic, channel, body, keep) = extra.wire(slot);
                reliable = keep;
                (magic, channel, body)
            }
            Input::Touch(point) => {
                // A finger that was cancelled on focus loss may still be on the screen: the host
                // would take its later moves for a new contact, so drop them until it goes down again.
                if matches!(
                    point.event,
                    crate::touchpad::TOUCH_EVENT_MOVE
                        | crate::touchpad::TOUCH_EVENT_UP
                        | crate::touchpad::TOUCH_EVENT_CANCEL
                ) && !self.touches.contains(&point.pointer_id)
                {
                    return Ok(());
                }
                match point.event {
                    crate::touchpad::TOUCH_EVENT_DOWN => {
                        self.touches.insert(point.pointer_id);
                    }
                    crate::touchpad::TOUCH_EVENT_UP | crate::touchpad::TOUCH_EVENT_CANCEL => {
                        self.touches.remove(&point.pointer_id);
                    }
                    crate::touchpad::TOUCH_EVENT_CANCEL_ALL => {
                        self.touches.clear();
                    }
                    _ => {}
                }
                let (magic, channel, body, keep) = point.wire();
                reliable = keep;
                (magic, channel, body)
            }
            Input::Release => {
                for k in self.keys.clone() {
                    self.event(Input::Key(k, false))?
                }
                for b in self.buttons.clone() {
                    self.event(Input::Button(b, false))?
                }
                if !self.touches.is_empty() {
                    self.event(Input::Touch(crate::touchpad::TouchPoint::cancel_all()))?
                }
                return Ok(());
            }
        };
        let payload = [
            ((body.len() + 4) as u32).to_be_bytes().as_slice(),
            &magic.to_le_bytes(),
            &body,
        ]
        .concat();
        self.post(channel, 0x0206, &payload, reliable)
    }
}
/// Decrypt one host-to-client encrypted control packet into its message type and payload.
fn decrypt_host_packet(key: &[u8; 16], data: &[u8]) -> Option<(u16, Vec<u8>)> {
    if data.len() < 8 + 16 || u16::from_le_bytes([data[0], data[1]]) != 1 {
        return None;
    }
    let seq: [u8; 4] = data[4..8].try_into().ok()?;
    let mut iv = [0; 12];
    iv[..4].copy_from_slice(&seq);
    iv[10..].copy_from_slice(b"HC");
    let plain = openssl::symm::decrypt_aead(
        Cipher::aes_128_gcm(),
        key,
        Some(&iv),
        b"",
        &data[24..],
        &data[8..24],
    )
    .ok()?;
    let ty = u16::from_le_bytes([*plain.first()?, *plain.get(1)?]);
    let len = usize::from(u16::from_le_bytes([*plain.get(2)?, *plain.get(3)?]));
    Some((ty, plain.get(4..4 + len)?.to_vec()))
}
#[cfg(test)]
mod hdr_control_tests {
    use super::*;
    fn host_packet(key: &[u8; 16], seq: u32, ty: u16, payload: &[u8]) -> Vec<u8> {
        let mut iv = [0; 12];
        iv[..4].copy_from_slice(&seq.to_le_bytes());
        iv[10..].copy_from_slice(b"HC");
        let plain = [&ty.to_le_bytes()[..], &(payload.len() as u16).to_le_bytes(), payload].concat();
        let mut tag = [0; 16];
        let cipher = encrypt_aead(Cipher::aes_128_gcm(), key, Some(&iv), b"", &plain, &mut tag).unwrap();
        [&1u16.to_le_bytes()[..], &((cipher.len() + 20) as u16).to_le_bytes(), &seq.to_le_bytes(), &tag, &cipher].concat()
    }
    #[test]
    fn decrypts_hdr_mode_and_rejects_tampering_or_wrong_key() {
        let key = [7; 16];
        let mut body = vec![1u8];
        body.extend([0u8; 26]);
        let mut packet = host_packet(&key, 9, crate::hdr::CONTROL_HDR_MODE, &body);
        let (ty, got) = decrypt_host_packet(&key, &packet).unwrap();
        assert_eq!(ty, crate::hdr::CONTROL_HDR_MODE);
        assert!(crate::hdr::parse_mode(&got).unwrap().enabled);
        assert!(decrypt_host_packet(&[8; 16], &packet).is_none());
        *packet.last_mut().unwrap() ^= 1;
        assert!(decrypt_host_packet(&key, &packet).is_none());
        assert!(decrypt_host_packet(&key, &[1, 0, 0]).is_none());
    }
    fn decrypt_client_packet(key: &[u8; 16], data: &[u8]) -> Option<(u16, Vec<u8>)> {
        if data.len() < 24 || u16::from_le_bytes([data[0], data[1]]) != 1 {
            return None;
        }
        let seq: [u8; 4] = data[4..8].try_into().ok()?;
        let mut iv = [0; 12];
        iv[..4].copy_from_slice(&seq);
        iv[10..].copy_from_slice(b"CC");
        let plain = openssl::symm::decrypt_aead(
            Cipher::aes_128_gcm(),
            key,
            Some(&iv),
            b"",
            &data[24..],
            &data[8..24],
        )
        .ok()?;
        let ty = u16::from_le_bytes([*plain.first()?, *plain.get(1)?]);
        let len = usize::from(u16::from_le_bytes([*plain.get(2)?, *plain.get(3)?]));
        Some((ty, plain.get(4..4 + len)?.to_vec()))
    }
    #[test]
    fn enet_control_round_trips_controller_input_and_host_feedback() {
        let key = [0x42u8; 16];
        let server_sock = UdpSocket::bind("127.0.0.1:0").unwrap();
        let addr = server_sock.local_addr().unwrap();
        let mut server = Host::new(
            server_sock,
            HostSettings {
                peer_limit: 1,
                channel_limit: CONTROLLER_CHANNELS,
                ..Default::default()
            },
        )
        .unwrap();
        let server_thread = std::thread::spawn(move || {
            let mut peer_id = None;
            let mut got_magics = Vec::new();
            let mut sent_feedback = false;
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline && got_magics.len() < 4 {
                if let Ok(Some(ev)) = server.service() {
                    match ev {
                        Event::Connect { peer, .. } => peer_id = Some(peer.id()),
                        Event::Receive { packet, .. } => {
                            if let Some((0x0206, body)) = decrypt_client_packet(&key, packet.data())
                                && body.len() >= 8
                            {
                                let magic = u32::from_le_bytes(body[4..8].try_into().unwrap());
                                got_magics.push(magic);
                                if !sent_feedback && let Some(pid) = peer_id {
                                    let rumble = host_packet(
                                        &key,
                                        1,
                                        0x010b,
                                        &[0, 0, 0, 0, 0, 0, 0x10, 0x20, 0x30, 0x40],
                                    );
                                    let trig = host_packet(
                                        &key,
                                        2,
                                        0x5500,
                                        &[0, 0, 0x05, 0x06, 0x07, 0x08],
                                    );
                                    let led = host_packet(&key, 3, 0x5502, &[0, 0, 9, 8, 7]);
                                    for pkt in [rumble, trig, led] {
                                        server.peer_mut(pid).send(0, &Packet::reliable(pkt)).unwrap();
                                    }
                                    server.flush();
                                    sent_feedback = true;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            got_magics
        });

        let mut control = Control::open(addr, 7, key, true).unwrap();
        control
            .event(Input::Extra(
                0,
                crate::gamepad::Extra::Arrival(crate::gamepad::Info {
                    kind: crate::gamepad::PLAYSTATION,
                    capabilities: crate::gamepad::RUMBLE | crate::gamepad::RGB_LED,
                    buttons: 0xf3ff,
                }),
            ))
            .unwrap();
        control
            .event(Input::Gamepad(
                0,
                1,
                crate::gamepad::State { buttons: 0x1000, triggers: [0, 255], sticks: [10, 20, 0, 0] },
            ))
            .unwrap();
        control
            .event(Input::Extra(
                0,
                crate::gamepad::Extra::Motion { kind: 2, value: [1.0, 2.0, 3.0] },
            ))
            .unwrap();
        control
            .event(Input::Extra(
                0,
                crate::gamepad::Extra::Battery { state: 3, percent: 88 },
            ))
            .unwrap();

        let mut feedback = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(5);
        while feedback.len() < 3 && Instant::now() < deadline {
            control.tick().unwrap();
            feedback.extend(control.take_feedback());
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(feedback.contains(&(0, crate::gamepad::Feedback::Rumble(0x2010, 0x4030))));
        assert!(feedback.contains(&(0, crate::gamepad::Feedback::Triggers(0x0605, 0x0807))));
        assert!(feedback.contains(&(0, crate::gamepad::Feedback::Led([9, 8, 7]))));

        let magics = server_thread.join().unwrap();
        assert_eq!(magics, vec![0x55000004, 12, 0x55000006, 0x55000007]);
    }
    #[test]
    fn enet_control_sends_native_touch_and_cancels_all_on_release() {
        let key = [0x55u8; 16];
        let server_sock = UdpSocket::bind("127.0.0.1:0").unwrap();
        let addr = server_sock.local_addr().unwrap();
        let mut server = Host::new(
            server_sock,
            HostSettings { peer_limit: 1, channel_limit: CONTROLLER_CHANNELS, ..Default::default() },
        )
        .unwrap();
        let server_thread = std::thread::spawn(move || {
            let mut got = Vec::new();
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline && got.len() < 5 {
                if let Ok(Some(Event::Receive { packet, channel_id, .. })) = server.service()
                    && let Some((0x0206, body)) = decrypt_client_packet(&key, packet.data())
                    && body.len() >= 16
                {
                    let magic = u32::from_le_bytes(body[4..8].try_into().unwrap());
                    let ev = body[8];
                    let pid = u32::from_le_bytes(body[12..16].try_into().unwrap());
                    got.push((channel_id, magic, ev, pid));
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            got
        });
        let mut control = Control::open(addr, 7, key, true).unwrap();
        let down1 = crate::touchpad::TouchPoint {
            event: crate::touchpad::TOUCH_EVENT_DOWN,
            pointer_id: 1,
            x: 0.2,
            y: 0.3,
            pressure: 0.8,
            major: 0.05,
            minor: 0.04,
            rotation: crate::touchpad::TOUCH_ROT_UNKNOWN,
        };
        let down2 = crate::touchpad::TouchPoint { pointer_id: 2, x: 0.7, y: 0.8, ..down1 };
        let move1 = crate::touchpad::TouchPoint { event: crate::touchpad::TOUCH_EVENT_MOVE, x: 0.25, ..down1 };
        control.event(Input::Touch(down1)).unwrap();
        control.event(Input::Touch(down2)).unwrap();
        control.event(Input::Touch(move1)).unwrap();
        // Focus loss while both fingers are still down must emit CANCEL_ALL.
        control.event(Input::Release).unwrap();
        // The finger is still on the glass after coming back: nothing until it goes down again.
        control.event(Input::Touch(move1)).unwrap();
        control.event(Input::Touch(crate::touchpad::TouchPoint { event: crate::touchpad::TOUCH_EVENT_UP, ..down1 })).unwrap();
        control.event(Input::Touch(crate::touchpad::TouchPoint { pointer_id: 3, ..down1 })).unwrap();
        let got = server_thread.join().unwrap();
        assert_eq!(
            got,
            vec![
                (5, crate::touchpad::TOUCH_MAGIC, crate::touchpad::TOUCH_EVENT_DOWN, 1),
                (5, crate::touchpad::TOUCH_MAGIC, crate::touchpad::TOUCH_EVENT_DOWN, 2),
                (5, crate::touchpad::TOUCH_MAGIC, crate::touchpad::TOUCH_EVENT_MOVE, 1),
                (5, crate::touchpad::TOUCH_MAGIC, crate::touchpad::TOUCH_EVENT_CANCEL_ALL, 0),
                (5, crate::touchpad::TOUCH_MAGIC, crate::touchpad::TOUCH_EVENT_DOWN, 3),
            ]
        );
    }
}
impl Drop for Control {
    fn drop(&mut self) {
        let _ = self.event(Input::Release);
        self.host.peer_mut(self.peer).disconnect_later(0);
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(200) {
            if matches!(
                self.host.service(),
                Ok(Some(Event::Disconnect { .. })) | Err(_)
            ) {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}
