// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use moonlight_workspace::{control::TransferEndpoint, playback::Surface};
use openssl::sha::Sha256;
use std::os::windows::io::AsRawHandle;
use std::{
    error::Error,
    fs::OpenOptions,
    io::{Read, Seek, Write},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FileDispositionInfo, SetFileInformationByHandle,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CHUNK: usize = 65536;

pub enum Operation {
    Send(std::path::PathBuf, Option<String>),
    Forward(std::path::PathBuf, String, String),
    Receive(std::path::PathBuf, String),
    MoveToHost(std::path::PathBuf, Option<String>),
    MoveFromHost(std::path::PathBuf, String),
    SendText(String),
    ReceiveText(u32),
}
impl Operation {
    pub fn description(&self, label: &str) -> String {
        match self {
            Self::Send(..) | Self::Forward(..) => format!("Copy · This PC → {label}"),
            Self::Receive(..) => format!("Copy · {label} → this PC"),
            Self::MoveToHost(..) => format!("Move · This PC → {label}"),
            Self::MoveFromHost(..) => format!("Move · {label} → this PC"),
            Self::SendText(_) => format!("Plain text · This PC → {label}"),
            Self::ReceiveText(_) => format!("Plain text · {label} → this PC"),
        }
    }
}
pub enum Update {
    Progress(u64, u64),
    Text(u32, String),
    Verified(String),
    Retained,
    Unconfirmed,
    Done(&'static str, String),
}
pub struct Job {
    pub pane: String,
    pub description: String,
    pub surface: Arc<Surface>,
    cancel: Arc<AtomicBool>,
    pub rx: Receiver<Update>,
    worker: Option<std::thread::JoinHandle<()>>,
}
impl Job {
    pub fn canceled(&self) -> bool {
        self.cancel.load(Ordering::Acquire)
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }
    pub fn start(
        pane: String,
        surface: Arc<Surface>,
        endpoint: TransferEndpoint,
        operation: Operation,
        label: &str,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let mut job = Self {
            description: operation.description(label),
            pane,
            surface: surface.clone(),
            cancel: cancel.clone(),
            rx,
            worker: None,
        };
        job.worker = Some(std::thread::spawn(move || {
            let check = || -> Result<()> {
                if cancel.load(Ordering::Acquire) || surface.disconnected() {
                    Err("Canceled; source retained".into())
                } else {
                    Ok(())
                }
            };
            let mut bytes = [0; 16];
            let result = (|| -> Result<String> {
                openssl::rand::rand_bytes(&mut bytes)?;
                let op = hex::encode(bytes);
                let post = |cmd: &str, fields: &str, body: &[u8]| {
                    check()?;
                    endpoint.post(cmd, &op, fields, body)
                };
                let result = run(operation, post, check, &tx);
                match result {
                    Err(e) => match endpoint.post("cancel", &op, "", &[]) {
                        Ok(_) => Err(format!("{e}; host cleanup acknowledged").into()),
                        Err(_) => Err(format!("{e}; host cleanup unconfirmed").into()),
                    },
                    Ok(value) => Ok(value),
                }
            })();
            let update = match result {
                Ok(message) => Update::Done("done", message),
                Err(e) => Update::Done(if cancel.load(Ordering::Acquire) {"canceled"} else {"failed"}, format!("Transfer stopped: {e}")),
            };
            let _ = tx.send(update);
        }));
        job
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn remove_on_close(file: &std::fs::File) -> std::io::Result<()> {
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    if unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle(),
            FileDispositionInfo,
            (&disposition as *const FILE_DISPOSITION_INFO).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

// All staging and publication operations refer to the same exclusively opened file.
struct Stage {
    file: std::fs::File,
    published: bool,
}
impl Stage {
    fn new(parent: &std::path::Path) -> Result<Self> {
        let mut random = [0; 16];
        openssl::rand::rand_bytes(&mut random)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .access_mode(0xc0010000)
            .share_mode(0)
            .create_new(true)
            .open(parent.join(format!(".moonlight-{}.part", hex::encode(random))))?;
        Ok(Self {
            file,
            published: false,
        })
    }
    fn publish(&mut self, path: &std::path::Path) -> Result<()> {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::{FILE_RENAME_INFO, FileRenameInfo};
        let name: Vec<u16> = path.as_os_str().encode_wide().collect();
        let bytes = std::mem::offset_of!(FILE_RENAME_INFO, FileName) + 2 * (name.len() + 1);
        let mut storage = vec![
            0usize;
            bytes
                .max(size_of::<FILE_RENAME_INFO>())
                .div_ceil(size_of::<usize>())
        ];
        let info = storage.as_mut_ptr().cast::<FILE_RENAME_INFO>();
        unsafe {
            (*info).FileNameLength = (name.len() * 2) as u32;
            std::ptr::copy_nonoverlapping(
                name.as_ptr(),
                std::ptr::addr_of_mut!((*info).FileName).cast::<u16>(),
                name.len(),
            );
            if SetFileInformationByHandle(
                self.file.as_raw_handle(),
                FileRenameInfo,
                info.cast(),
                (storage.len() * size_of::<usize>()) as u32,
            ) == 0
            {
                return Err(std::io::Error::last_os_error().into());
            }
        }
        self.published = true;
        self.file.sync_all()?;
        Ok(())
    }
}
impl Drop for Stage {
    fn drop(&mut self) {
        if !self.published {
            let _ = remove_on_close(&self.file);
        }
    }
}

fn digest_file(file: &mut std::fs::File) -> Result<String> {
    file.rewind()?;
    let mut hash = Sha256::new();
    let mut buf = [0; CHUNK];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(hex::encode(hash.finish()))
}

pub fn validate_remote(name: &str) -> std::result::Result<(), String> {
    if name.is_empty()
        || name.len() > 255
        || matches!(name, "." | "..")
        || name
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'))
    {
        return Err("Enter a single remote filename without a directory".into());
    }
    Ok(())
}

fn run(
    operation: Operation,
    post: impl Fn(&str, &str, &[u8]) -> Result<Vec<u8>>,
    check: impl Fn() -> Result<()>,
    tx: &Sender<Update>,
) -> Result<String> {
    let progress = |done: u64, total: u64| {
        let _ = tx.send(Update::Progress(done, total));
    };
    let moving = matches!(
        operation,
        Operation::MoveToHost(..) | Operation::MoveFromHost(..)
    );
    let mut expected = None;
    let (path, send, remote) = match operation {
        Operation::Forward(p, n, digest) => {
            expected = Some(digest);
            (p, true, Some(n))
        }
        Operation::Send(p, n) | Operation::MoveToHost(p, n) => (p, true, n),
        Operation::Receive(p, n) | Operation::MoveFromHost(p, n) => (p, false, Some(n)),
        Operation::SendText(text) => {
            post("text-to-host", "", text.as_bytes())?;
            return Ok("Text sent".into());
        }
        Operation::ReceiveText(seq) => {
            let text = String::from_utf8(post("text-from-host", "", &[])?)?;
            if text.len() > 65536 || text.contains('\0') {
                return Err("Invalid text".into());
            }
            check()?;
            tx.send(Update::Text(seq, text))?;
            return Ok("Text received".into());
        }
    };
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .ok_or("Invalid filename")?;
    if !path.is_absolute()
        || !matches!(path.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)))
        || name.contains(':')
        || path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("Invalid file selection".into());
    }
    let remote = remote.as_deref().unwrap_or(name);
    validate_remote(remote)?;
    let mut fields = format!("&name={}", hex::encode(remote));
    if moving {
        let token = if send { "durable-put" } else { "removable-get" };
        let caps = post("capabilities", "", &[])?;
        if !std::str::from_utf8(&caps)?
            .split_ascii_whitespace()
            .any(|c| c == token)
        {
            return Err("Host grant does not permit this Move. Source retained".into());
        }
        fields.push_str("&mode=move");
    }
    // Hold each directory against rename/deletion and reject junctions and links.
    let mut directories = Vec::new();
    for dir in path
        .ancestors()
        .skip(1)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        let guard = OpenOptions::new()
            .read(true)
            .share_mode(3)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(dir)?;
        if guard.metadata()?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err("Reparse-point directory".into());
        }
        directories.push(guard);
    }
    let mut buf = [0; CHUNK];
    let (size, digest) = if send {
        let mut src = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .access_mode(if moving {
                0x80000000 | 0x10000
            } else {
                0x80000000
            })
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&path)?;
        let meta = src.metadata()?;
        if !meta.is_file() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err("Select a regular file".into());
        }
        let size = meta.len();
        let mut hash = Sha256::new();
        loop {
            check()?;
            let n = src.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
        }
        let digest = hex::encode(hash.finish());
        if expected.is_some_and(|v| v != digest) {
            return Err("Relay payload changed".into());
        }
        src.rewind()?;
        post(
            "put-begin",
            &format!("{fields}&size={size}&sha256={digest}"),
            &[],
        )?;
        let mut offset = 0;
        while offset < size {
            let n = src.read(&mut buf)?;
            if n == 0 {
                return Err("Source shortened".into());
            }
            post("put-chunk", &format!("&offset={offset}"), &buf[..n])?;
            offset += n as u64;
            progress(offset, size);
        }
        let commit = post("put-commit", "", &[])
            .or_else(|_| post("put-commit", "", &[]))
            .map_err(|e| { let _ = tx.send(Update::Unconfirmed); format!("Destination commit unconfirmed ({e})") })?;
        if commit != digest.as_bytes() {
            let _ = tx.send(Update::Unconfirmed);
            return Err("Destination receipt mismatch".into());
        }
        if moving {
            let mut recheck = || -> Result<()> {
                check()?;
                if src.metadata()?.modified()? != meta.modified()?
                    || digest_file(&mut src)? != digest
                {
                    return Err("source changed".into());
                }
                check()?;
                remove_on_close(&src)?;
                Ok(())
            };
            match recheck() {
                Ok(()) => return Ok(format!("Moved {size} bytes. SHA256 {digest}")),
                Err(e) => {
                    let _ = tx.send(Update::Retained);
                    return Ok(format!(
                        "Copied {size} bytes. SHA256 {digest}. Source retained: {e}"
                    ));
                }
            }
        }
        (size, digest)
    } else {
        if path.try_exists()? {
            return Err("Destination already exists".into());
        }
        let size = std::str::from_utf8(&post("get-begin", &fields, &[])?)?.parse::<u64>()?;
        let mut tmp = Stage::new(path.parent().ok_or("Select a destination")?)?;
        let mut offset = 0;
        let mut hash = Sha256::new();
        while offset < size {
            let chunk = post("get-chunk", &format!("&offset={offset}"), &[])?;
            if chunk.is_empty() || chunk.len() > CHUNK || chunk.len() as u64 > size - offset {
                return Err("Unexpected chunk size".into());
            }
            tmp.file.write_all(&chunk)?;
            hash.update(&chunk);
            offset += chunk.len() as u64;
            progress(offset, size);
        }
        let digest = hex::encode(hash.finish());
        if post("get-finish", "", &[])? != digest.as_bytes() {
            return Err("SHA256 mismatch".into());
        }
        tmp.file.sync_all()?;
        check()?;
        tmp.publish(&path)?;
        let _ = tx.send(Update::Verified(digest.clone()));
        if moving {
            // Keep a write/delete-denying handle until the host acknowledges deletion.
            let mut verify = || -> Result<()> {
                if digest_file(&mut tmp.file)? != digest {
                    return Err("local destination changed".into());
                }
                OpenOptions::new()
                    .read(true)
                    .write(true)
                    .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
                    .open(path.parent().ok_or("No destination directory")?)?
                    .sync_all()?;
                check()?;
                Ok(())
            };
            match verify() {
                Ok(()) => (),
                Err(e) => {
                    let _ = tx.send(Update::Retained);
                    return Err(format!("Copied {size} bytes. SHA256 {digest}. Source retained; durable publication unconfirmed: {e}").into());
                }
            };
            let result = post(
                "move-ack",
                &format!("&sha256={digest}"),
                b"durably-committed-delete-source",
            );
            let result = result.or_else(|_| {
                post(
                    "move-ack",
                    &format!("&sha256={digest}"),
                    b"durably-committed-delete-source",
                )
            });
            if result.is_ok_and(|ack| ack == digest.as_bytes()) {
                return Ok(format!("Moved {size} bytes. SHA256 {digest}"));
            }
            let _ = tx.send(Update::Unconfirmed);
            return Ok(format!(
                "Copied {size} bytes. SHA256 {digest}. Host source removal unconfirmed."
            ));
        }
        (size, digest)
    };
    Ok(format!(
        "Copied {size} bytes. SHA256 {digest}. Source retained."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    #[test]
    fn explicit_text_requests_use_only_the_requested_endpoint() {
        let endpoint = RefCell::new(Vec::new());
        let (tx, rx) = mpsc::channel();
        let sample = "isolated text · שלום · 한글";
        run(
            Operation::SendText(sample.to_owned()),
            |cmd, fields, bytes| {
                assert_eq!((cmd, fields), ("text-to-host", ""));
                endpoint.replace(bytes.to_vec());
                Ok(Vec::new())
            },
            || Ok(()),
            &tx,
        )
        .unwrap();
        assert_eq!(&*endpoint.borrow(), sample.as_bytes());
        run(
            Operation::ReceiveText(41),
            |cmd, fields, bytes| {
                assert_eq!((cmd, fields, bytes), ("text-from-host", "", &[][..]));
                Ok(endpoint.borrow().clone())
            },
            || Ok(()),
            &tx,
        )
        .unwrap();
        assert!(matches!(rx.try_recv(),Ok(Update::Text(41,text)) if text==sample));
        for bytes in [vec![0xff], vec![0], vec![b'x'; 65537]] {
            assert!(
                run(
                    Operation::ReceiveText(42),
                    |_, _, _| Ok(bytes.clone()),
                    || Ok(()),
                    &tx
                )
                .is_err()
            );
        }
        assert!(
            run(
                Operation::ReceiveText(43),
                |_, _, _| Ok(b"stale".to_vec()),
                || Err("session changed".into()),
                &tx
            )
            .is_err()
        );
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn selected_pane_round_trip_and_conflict() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("local.bin");
        let output = tmp.path().join("received.bin");
        let payload: Vec<u8> = (0..CHUNK + 123).map(|i| (i % 251) as u8).collect();
        std::fs::write(&source, &payload).unwrap();
        let panes: [RefCell<Vec<u8>>; 4] = Default::default();
        let dst = &panes[3];
        let digest = hex::encode(openssl::sha::sha256(&payload));
        let (tx, _) = mpsc::channel();
        let wire = |cmd: &str, fields: &str, data: &[u8]| -> Result<Vec<u8>> {
            match cmd {
                "put-begin" => {
                    assert!(fields.contains(&digest));
                    assert!(fields.starts_with(&format!("&name={}&", hex::encode("선택.bin"))));
                    Ok(vec![])
                }
                "put-chunk" => {
                    let mut bytes = dst.borrow_mut();
                    assert_eq!(fields, format!("&offset={}", bytes.len()));
                    bytes.extend_from_slice(data);
                    Ok(vec![])
                }
                "put-commit" | "get-finish" => {
                    Ok(hex::encode(openssl::sha::sha256(&dst.borrow())).into_bytes())
                }
                "get-begin" => {
                    assert_eq!(fields, format!("&name={}", hex::encode("선택.bin")));
                    Ok(dst.borrow().len().to_string().into_bytes())
                }
                "get-chunk" => {
                    let offset = fields.strip_prefix("&offset=").unwrap().parse::<usize>()?;
                    let bytes = dst.borrow();
                    Ok(bytes[offset..bytes.len().min(offset + CHUNK)].to_vec())
                }
                _ => panic!("unexpected command"),
            }
        };
        run(
            Operation::Send(source.clone(), Some("선택.bin".into())),
            wire,
            || Ok(()),
            &tx,
        )
        .unwrap();
        run(
            Operation::Receive(output.clone(), "선택.bin".into()),
            wire,
            || Ok(()),
            &tx,
        )
        .unwrap();
        assert!(
            output.exists(),
            "{:?}",
            std::fs::read_dir(tmp.path()).unwrap().collect::<Vec<_>>()
        );
        assert!(
            run(
                Operation::Receive(output.clone(), "선택.bin".into()),
                |_, _, _| panic!("conflict sent traffic"),
                || Ok(()),
                &tx
            )
            .is_err()
        );
        assert_eq!(std::fs::read(source).unwrap(), payload);
        assert_eq!(std::fs::read(output).unwrap(), payload);
        assert_eq!(panes.map(|p| p.borrow().len()), [0, 0, 0, payload.len()]);
    }
    #[test]
    fn move_requires_verified_durable_grant_and_keeps_source_on_uncertainty() {
        for state in ["denied", "mismatch", "lost", "committed"] {
            let tmp = tempfile::tempdir().unwrap();
            let src = tmp.path().join("disposable.txt");
            std::fs::write(&src, b"selected").unwrap();
            let (tx, _) = mpsc::channel();
            let result = run(
                Operation::MoveToHost(src.clone(), None),
                |cmd, fields, _| {
                    Ok(match cmd {
                        "capabilities" if state == "denied" => vec![],
                        "capabilities" => b"durable-put".to_vec(),
                        "put-begin" => {
                            assert!(fields.contains("&mode=move"));
                            assert!(fields.contains(&hex::encode("disposable.txt")));
                            vec![]
                        }
                        "put-chunk" => vec![],
                        "put-commit" if state == "lost" => return Err("ACK lost".into()),
                        "put-commit" if state == "mismatch" => vec![],
                        "put-commit" => hex::encode(openssl::sha::sha256(b"selected")).into_bytes(),
                        _ => panic!(),
                    })
                },
                || Ok(()),
                &tx,
            );
            assert_eq!(result.is_ok(), state == "committed");
            assert_eq!(src.exists(), state != "committed");
        }
    }
    #[test]
    fn failed_verification_or_cancel_cleans_download() {
        for cancel in [false, true] {
            let tmp = tempfile::tempdir().unwrap();
            let (tx, _) = mpsc::channel();
            let result = run(
                Operation::Receive(tmp.path().join("new.dat"), "new.dat".into()),
                |cmd, _, _| {
                    Ok(match cmd {
                        "get-begin" => b"3".to_vec(),
                        "get-chunk" => b"abc".to_vec(),
                        "get-finish" if cancel => {
                            hex::encode(openssl::sha::sha256(b"abc")).into_bytes()
                        }
                        "get-finish" => b"incorrect".to_vec(),
                        _ => panic!(),
                    })
                },
                || {
                    if cancel {
                        Err("canceled".into())
                    } else {
                        Ok(())
                    }
                },
                &tx,
            );
            assert!(result.is_err());
            assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 0);
        }
    }
}
