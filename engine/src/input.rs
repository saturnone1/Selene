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
    Release,
}
pub(crate) struct Control {
    host: Host<UdpSocket>,
    peer: PeerID,
    key: [u8; 16],
    sequence: u32,
    keys: BTreeSet<u16>,
    buttons: BTreeSet<u8>,
    ping: Instant,
    hdr: Option<crate::hdr::Mode>,
}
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
                channel_limit: if controllers { 20 } else { 16 },
                ..Default::default()
            },
        )?;
        let peer = host
            .connect(address, if controllers { 20 } else { 16 }, data)?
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
            ping: Instant::now(),
            hdr: None,
        };
        control.send(0, 0x0302, &[0, 0])?;
        control.send(0, 0x0307, &[0])?;
        Ok(control)
    }
    fn send(&mut self, channel: u8, ty: u16, payload: &[u8]) -> Result<()> {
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
            .send(channel, &Packet::reliable(data))?;
        self.host.flush();
        Ok(())
    }
    /// Latest HDR mode announced by the host since the previous call.
    pub fn take_hdr(&mut self) -> Option<crate::hdr::Mode> {
        self.hdr.take()
    }
    pub fn request_idr(&mut self) -> Result<()> {
        self.send(0, 0x0302, &[0, 0])
    }
    pub fn tick(&mut self) -> Result<()> {
        while let Some(event) = self.host.service()? {
            match event {
                Event::Disconnect { .. } => return Err("control disconnected".into()),
                Event::Receive { packet, .. } => {
                    if let Some((crate::hdr::CONTROL_HDR_MODE, body)) =
                        decrypt_host_packet(&self.key, packet.data())
                    {
                        self.hdr = crate::hdr::parse_mode(&body).or(self.hdr);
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
            Input::Release => {
                for k in self.keys.clone() {
                    self.event(Input::Key(k, false))?
                }
                for b in self.buttons.clone() {
                    self.event(Input::Button(b, false))?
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
        self.send(channel, 0x0206, &payload)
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
