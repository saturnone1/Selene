// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use serde_json::{Value, json};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    os::windows::io::AsRawHandle,
    sync::mpsc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::System::Pipes::{PIPE_NOWAIT, SetNamedPipeHandleState};

#[derive(Default)]
pub struct Presence {
    last: Option<String>,
    worker: Option<(mpsc::Sender<Option<String>>, std::thread::JoinHandle<()>)>,
}
impl Presence {
    pub fn update(&mut self, title: Option<&str>) {
        if self.last.as_deref() == title {
            return;
        }
        self.last = title.map(str::to_owned);
        if self.worker.is_none() && title.is_some() {
            let (tx, rx) = mpsc::channel();
            self.worker = Some((tx, std::thread::spawn(move || serve(rx))));
        }
        if let Some((tx, _)) = &self.worker {
            let _ = tx.send(self.last.clone());
        }
    }
}
impl Drop for Presence {
    fn drop(&mut self) {
        if let Some((tx, thread)) = self.worker.take() {
            drop(tx);
            let _ = thread.join();
        }
    }
}
struct Pipe {
    file: File,
    incoming: Vec<u8>,
    ready: bool,
}
impl Pipe {
    fn connect() -> io::Result<Self> {
        let names = if let Ok(name) = std::env::var("MOONLIGHT_TEST_DISCORD_PIPE") {
            if !name.starts_with("moonlight-fixture-")
                || name.len() > 96
                || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            vec![name]
        } else {
            (0..10).map(|i| format!("discord-ipc-{i}")).collect()
        };
        for name in names {
            use std::os::windows::fs::OpenOptionsExt;
            // The desktop IPC server needs no impersonation rights on the client.
            if let Ok(file) = OpenOptions::new()
                .read(true)
                .write(true)
                .security_qos_flags(windows_sys::Win32::Storage::FileSystem::SECURITY_SQOS_PRESENT)
                .open(format!(r"\\.\pipe\{name}"))
            {
                if unsafe {
                    SetNamedPipeHandleState(
                        file.as_raw_handle(),
                        &PIPE_NOWAIT,
                        std::ptr::null(),
                        std::ptr::null(),
                    )
                } == 0
                {
                    continue;
                }
                let mut pipe = Self {
                    file,
                    incoming: vec![],
                    ready: false,
                };
                pipe.send(0, &json!({"v":1,"client_id":"594668102021677159"}))?;
                return Ok(pipe);
            }
        }
        Err(io::ErrorKind::NotConnected.into())
    }
    fn send(&mut self, opcode: u32, value: &Value) -> io::Result<()> {
        let body = serde_json::to_vec(value)?;
        let mut frame = Vec::with_capacity(8 + body.len());
        frame.extend(opcode.to_le_bytes());
        frame.extend((body.len() as u32).to_le_bytes());
        frame.extend(body);
        if self.file.write(&frame)? != frame.len() {
            return Err(io::ErrorKind::WriteZero.into());
        }
        Ok(())
    }
    fn pump(&mut self) -> io::Result<()> {
        let mut buf = [0; 4096];
        // A nonblocking Windows pipe can report a successful zero-byte read when idle.
        // Peek distinguishes an idle connection from a closed server without blocking shutdown.
        let mut available = 0;
        if unsafe {
            windows_sys::Win32::System::Pipes::PeekNamedPipe(
                self.file.as_raw_handle(),
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                &mut available,
                std::ptr::null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        if available > 0 {
            let size = buf.len().min(available as usize);
            let n = self.file.read(&mut buf[..size])?;
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            self.incoming.extend(&buf[..n]);
        }
        while self.incoming.len() >= 8 {
            let tag = u32::from_le_bytes(self.incoming[..4].try_into().unwrap());
            let n = u32::from_le_bytes(self.incoming[4..8].try_into().unwrap()) as usize;
            if n > 16384 {
                return Err(io::ErrorKind::InvalidData.into());
            }
            if self.incoming.len() < 8 + n {
                break;
            }
            let msg: Value = serde_json::from_slice(&self.incoming[8..8 + n])?;
            self.incoming.drain(..8 + n);
            match tag {
                1 if msg["evt"] == "READY" => self.ready = true,
                1 if msg["evt"] == "ERROR" => return Err(io::ErrorKind::PermissionDenied.into()),
                2 => return Err(io::ErrorKind::ConnectionAborted.into()),
                3 => self.send(4, &msg)?,
                _ => {}
            }
        }
        Ok(())
    }
    fn activity(&mut self, title: Option<&str>, start: u64, seq: u64) -> io::Result<()> {
        let activity = title.map(|name| {
            let mut state = String::from("Streaming ");
            for c in name.chars().filter(|c| !c.is_control()) {
                if state.len() + c.len_utf8() > 128 {
                    break;
                }
                state.push(c)
            }
            json!({"state":state,"timestamps":{"start":start},"assets":{"large_image":"icon"}})
        });
        self.send(1,&json!({"cmd":"SET_ACTIVITY","args":{"pid":std::process::id(),"activity":activity},"nonce":seq.to_string()}))
    }
}
fn serve(rx: mpsc::Receiver<Option<String>>) {
    let mut pipe: Option<Pipe> = None;
    let mut desired = None;
    let mut dirty = false;
    let mut start = 0;
    let mut seq = 0;
    let mut retry = Instant::now();
    let mut opened = Instant::now();
    loop {
        let mut exit = false;
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(title) => {
                desired = title;
                dirty = true;
                start = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                desired = None;
                dirty = true;
                exit = true
            }
            _ => {}
        }
        if desired.is_some() && pipe.is_none() && Instant::now() >= retry {
            pipe = Pipe::connect().ok();
            opened = Instant::now();
            retry = opened + Duration::from_secs(5);
            dirty = true;
        }
        if let Some(p) = pipe.as_mut() {
            let ok = p.pump().is_ok() && (p.ready || opened.elapsed() < Duration::from_secs(3));
            if ok && p.ready && dirty {
                seq += 1;
                if p.activity(desired.as_deref(), start, seq).is_ok() {
                    dirty = false
                } else {
                    pipe = None;
                }
            } else if !ok {
                pipe = None;
            }
        }
        if desired.is_none() {
            pipe = None;
        }
        if exit {
            return;
        }
    }
}
