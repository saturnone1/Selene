// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Shared by Linux and macOS.
use super::Hardware;
use std::{error::Error, process::Command};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub const FFMPEG: &str = "ffmpeg";
pub const HARDWARE: &[Hardware] = &[];
/// PEM readable by the owner only. There is no per-user data protection service
/// that is present on every desktop, so this matches the earlier Qt client.
pub const IDENTITY_FILE: &str = "identity.pem";
/// Remote desktops and servers often have no sound card. Keep the picture.
pub const AUDIO_REQUIRED: bool = false;

pub fn quiet(command: &mut Command) -> &mut Command {
    command
}
/// Confidentiality comes from the 0600 mode that `tempfile` gives the published file.
pub fn protect(data: &[u8], _encrypt: bool) -> Result<Vec<u8>> {
    Ok(data.to_vec())
}
pub fn read_gamepad(_slot: u8) -> Option<crate::gamepad::State> {
    None
}
pub fn rumble_gamepad(_slot: u8, _low: u16, _high: u16) {}
pub fn pump_pad_messages() {}
#[derive(Default)]
pub struct KeepAwake;
impl KeepAwake {
    pub fn set(&mut self, _awake: bool) {}
}
/// Qt already waits for the display when it swaps buffers.
/// HDR output is not offered here.
pub fn display_hdr(_window: usize) -> Option<super::Display> {
    None
}
pub fn flush_compositor() -> i32 {
    0
}
pub fn notify_window(_window: usize) -> bool {
    false
}
pub fn animations_enabled() -> bool {
    true
}

pub mod files {
    use super::Result;
    use std::{
        fs::{File, Metadata},
        os::unix::fs::{MetadataExt, PermissionsExt},
        path::{Path, PathBuf},
    };

    pub fn local_path(path: &Path) -> bool {
        path.is_absolute()
    }
    /// Directory handles do not block renames here, and system paths such as /home
    /// or /tmp may be links. The no-clobber publication is what protects the target.
    pub fn guard_parents(path: &Path) -> Result<Vec<File>> {
        let dir = File::open(path.parent().ok_or("Select a file")?)?;
        if !dir.metadata()?.is_dir() {
            return Err("Select a file in a directory".into());
        }
        Ok(vec![dir])
    }
    pub fn open_source(path: &Path, _moving: bool) -> std::io::Result<File> {
        // Checked before opening: a FIFO would block, and a link is not a regular file.
        let before = std::fs::symlink_metadata(path)?;
        if !before.is_file() {
            return Err(std::io::Error::other("Select a regular file"));
        }
        let file = File::open(path)?;
        if !same(&before, &file.metadata()?) {
            return Err(std::io::Error::other("Source changed"));
        }
        Ok(file)
    }
    fn same(a: &Metadata, b: &Metadata) -> bool {
        (a.dev(), a.ino()) == (b.dev(), b.ino())
    }
    pub fn regular(meta: &Metadata) -> bool {
        meta.is_file()
    }
    /// Delete the path only while it still names the opened source.
    pub fn remove_source(file: &File, path: &Path) -> std::io::Result<()> {
        if !same(&std::fs::symlink_metadata(path)?, &file.metadata()?) {
            return Err(std::io::Error::other("source changed"));
        }
        std::fs::remove_file(path)
    }
    pub fn sync_directory(dir: &Path) -> std::io::Result<()> {
        File::open(dir)?.sync_all()
    }

    pub struct Stage {
        file: File,
        part: Option<tempfile::TempPath>,
        parent: PathBuf,
    }
    impl Stage {
        pub fn new(parent: &Path) -> Result<Self> {
            let (file, part) = tempfile::Builder::new()
                .prefix(".moonlight-")
                .suffix(".part")
                // The umask still applies: received files get the user's usual mode.
                .permissions(std::fs::Permissions::from_mode(0o666))
                .tempfile_in(parent)?
                .into_parts();
            Ok(Self {
                file,
                part: Some(part),
                parent: parent.to_owned(),
            })
        }
        pub fn file(&mut self) -> &mut File {
            &mut self.file
        }
        pub fn publish(&mut self, path: &Path) -> Result<()> {
            let part = self.part.take().ok_or("Already published")?;
            // Atomic, and fails when the destination exists.
            part.persist_noclobber(path)?;
            self.file.sync_all()?;
            sync_directory(&self.parent)?;
            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::io::Write;
        #[test]
        fn publication_never_replaces_and_a_dropped_stage_leaves_nothing() {
            let dir = tempfile::tempdir().unwrap();
            let target = dir.path().join("a");
            let mut stage = Stage::new(dir.path()).unwrap();
            stage.file().write_all(b"one").unwrap();
            stage.publish(&target).unwrap();
            let mut second = Stage::new(dir.path()).unwrap();
            second.file().write_all(b"two").unwrap();
            assert!(second.publish(&target).is_err());
            drop(second);
            drop(Stage::new(dir.path()).unwrap());
            assert_eq!(std::fs::read(&target).unwrap(), b"one");
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        }
        #[test]
        fn a_replaced_source_is_not_deleted() {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("source");
            std::fs::write(&path, "old").unwrap();
            let open = open_source(&path, true).unwrap();
            std::fs::rename(&path, dir.path().join("kept")).unwrap();
            std::fs::write(&path, "new").unwrap();
            assert!(remove_source(&open, &path).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), b"new");
            let link = dir.path().join("link");
            std::os::unix::fs::symlink(&path, &link).unwrap();
            assert!(open_source(&link, false).is_err());
        }
    }
}

pub mod discord {
    use std::{
        io::{self, Read, Write},
        os::unix::net::UnixStream,
        path::PathBuf,
    };

    pub struct Channel(UnixStream);
    impl Channel {
        pub fn open(name: &str) -> Option<Self> {
            let base = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
                .iter()
                .find_map(std::env::var_os)
                .map_or_else(|| PathBuf::from("/tmp"), PathBuf::from);
            // Native, Flatpak and Snap builds of Discord.
            ["", "app/com.discordapp.Discord", "snap.discord"]
                .iter()
                .find_map(|dir| {
                    let stream = UnixStream::connect(base.join(dir).join(name)).ok()?;
                    stream.set_nonblocking(true).ok()?;
                    Some(Self(stream))
                })
        }
        pub fn write(&mut self, frame: &[u8]) -> io::Result<usize> {
            self.0.write(frame)
        }
        pub fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            match self.0.read(buf) {
                Ok(0) => Err(io::ErrorKind::UnexpectedEof.into()),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(0),
                result => result,
            }
        }
    }
}
