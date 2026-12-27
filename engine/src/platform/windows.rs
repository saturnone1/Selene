// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use super::Hardware;
use std::{error::Error, io, process::Command};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    },
    UI::{
        Input::XboxController::{XINPUT_STATE, XINPUT_VIBRATION, XInputGetState, XInputSetState},
        WindowsAndMessaging::{DispatchMessageW, PeekMessageW},
    },
};
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetThreadExecutionState(flags: u32) -> u32;
}
type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub const FFMPEG: &str = "ffmpeg.exe";
pub const HARDWARE: &[Hardware] = &[Hardware {
    name: "d3d11va",
    args: &["-hwaccel", "d3d11va", "-hwaccel_output_format", "d3d11"],
}];
pub const IDENTITY_FILE: &str = "identity.dpapi";
/// A session needs a WASAPI device.
pub const AUDIO_REQUIRED: bool = true;

pub fn quiet(command: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    command.creation_flags(0x08000000)
}

pub fn protect(data: &[u8], encrypt: bool) -> Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len().try_into()?,
        pbData: data.as_ptr().cast_mut(),
    };
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        let ok = if encrypt {
            CryptProtectData(
                &input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error().into());
        }
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData.cast());
        Ok(bytes)
    }
}

pub fn read_gamepad(slot: u8) -> Option<crate::gamepad::State> {
    let mut state: XINPUT_STATE = Default::default();
    if unsafe { XInputGetState(u32::from(slot), &mut state) } != 0 {
        return None;
    }
    let p = state.Gamepad;
    Some(crate::gamepad::State {
        buttons: p.wButtons.into(),
        triggers: [p.bLeftTrigger, p.bRightTrigger],
        sticks: [p.sThumbLX, p.sThumbLY, p.sThumbRX, p.sThumbRY],
    })
}

pub fn rumble_gamepad(slot: u8, low: u16, high: u16) {
    let effect = XINPUT_VIBRATION {
        wLeftMotorSpeed: low,
        wRightMotorSpeed: high,
    };
    unsafe {
        XInputSetState(u32::from(slot), &effect);
    }
}

/// Pump Win32 messages on the gamepad thread so SDL notices hotplugged devices.
pub fn pump_pad_messages() {
    unsafe {
        let mut message = std::mem::zeroed();
        while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, 1) != 0 {
            DispatchMessageW(&message);
        }
    }
}

/// Execution state belongs to the calling thread; use one instance from one thread.
#[derive(Default)]
pub struct KeepAwake(bool);
impl KeepAwake {
    pub fn set(&mut self, awake: bool) {
        if awake != self.0 {
            self.0 = unsafe {
                SetThreadExecutionState(if awake { 0x80000003 } else { 0x80000000 })
            } != 0
                && awake;
        }
    }
}
impl Drop for KeepAwake {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                SetThreadExecutionState(0x80000000);
            }
        }
    }
}

/// Wait for the desktop compositor. Negative results are HRESULT failures.
pub fn flush_compositor() -> i32 {
    unsafe { windows_sys::Win32::Graphics::Dwm::DwmFlush() }
}

/// Wake a native pane window after a new picture.
pub fn notify_window(window: usize) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
    unsafe { PostMessageW(window as _, WM_APP + 182, 0, 0) != 0 }
}

pub fn display_hdr(window: usize) -> Option<super::Display> {
    crate::hdr_output::display_of(window)
}

/// Whether Windows client-area animations are enabled.
pub fn animations_enabled() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };
    let mut enabled = 0i32;
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut enabled as *mut i32).cast(),
            0,
        ) != 0
            && enabled != 0
    }
}

pub mod files {
    use super::Result;
    use std::{
        fs::{File, Metadata, OpenOptions},
        os::windows::{
            fs::{MetadataExt, OpenOptionsExt},
            io::AsRawHandle,
        },
        path::Path,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_REPARSE_POINT, FileDispositionInfo, SetFileInformationByHandle,
    };

    /// Transfers use local drive paths only.
    pub fn local_path(path: &Path) -> bool {
        path.is_absolute()
            && matches!(path.components().next(), Some(std::path::Component::Prefix(p))
                if matches!(p.kind(), std::path::Prefix::Disk(_)))
    }
    fn remove_on_close(file: &File) -> std::io::Result<()> {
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
    /// Delete exactly the opened source, whatever its path now refers to.
    pub fn remove_source(file: &File, _path: &Path) -> std::io::Result<()> {
        remove_on_close(file)
    }
    /// Hold each directory against rename/deletion and reject junctions and links.
    pub fn guard_parents(path: &Path) -> Result<Vec<File>> {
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
        Ok(directories)
    }
    pub fn open_source(path: &Path, moving: bool) -> std::io::Result<File> {
        OpenOptions::new()
            .read(true)
            .share_mode(1)
            .access_mode(if moving {
                0x80000000 | 0x10000
            } else {
                0x80000000
            })
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
    }
    pub fn regular(meta: &Metadata) -> bool {
        meta.is_file() && meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0
    }
    pub fn sync_directory(dir: &Path) -> std::io::Result<()> {
        OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(dir)?
            .sync_all()
    }

    /// All staging and publication operations refer to the same exclusively opened file.
    pub struct Stage {
        file: File,
        published: bool,
    }
    impl Stage {
        pub fn new(parent: &Path) -> Result<Self> {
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
        pub fn file(&mut self) -> &mut File {
            &mut self.file
        }
        pub fn publish(&mut self, path: &Path) -> Result<()> {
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
}

pub mod discord {
    use std::{
        fs::{File, OpenOptions},
        io::{self, Read, Write},
        os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
    };
    use windows_sys::Win32::System::Pipes::{PIPE_NOWAIT, PeekNamedPipe, SetNamedPipeHandleState};

    pub struct Channel(File);
    impl Channel {
        /// `None` when this endpoint is absent or unusable.
        pub fn open(name: &str) -> Option<Self> {
            // The desktop IPC server needs no impersonation rights on the client.
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .security_qos_flags(windows_sys::Win32::Storage::FileSystem::SECURITY_SQOS_PRESENT)
                .open(format!(r"\\.\pipe\{name}"))
                .ok()?;
            let ready = unsafe {
                SetNamedPipeHandleState(
                    file.as_raw_handle(),
                    &PIPE_NOWAIT,
                    std::ptr::null(),
                    std::ptr::null(),
                )
            } != 0;
            ready.then_some(Self(file))
        }
        pub fn write(&mut self, frame: &[u8]) -> io::Result<usize> {
            self.0.write(frame)
        }
        /// Zero means idle. A closed server is an error.
        pub fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            // A nonblocking Windows pipe can report a successful zero-byte read when idle.
            // Peek distinguishes an idle connection from a closed server without blocking shutdown.
            let mut available = 0;
            if unsafe {
                PeekNamedPipe(
                    self.0.as_raw_handle(),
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
            if available == 0 {
                return Ok(0);
            }
            let size = buf.len().min(available as usize);
            let n = self.0.read(&mut buf[..size])?;
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            Ok(n)
        }
    }
}
