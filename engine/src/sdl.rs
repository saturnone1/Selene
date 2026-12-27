// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! The few SDL3 gamepad calls Selene uses, loaded at run time from the SDL3 library beside the engine.
#![allow(non_snake_case)]
use std::ffi::{c_char, c_int, c_void};

#[cfg(windows)]
type Handle = windows_sys::Win32::Foundation::HMODULE;
#[cfg(unix)]
type Handle = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Guid(pub [u8; 16]);
/// `SDL_GamepadBinding`: what a button or axis of the standard pad is read from.
#[repr(C)]
pub struct Binding {
    pub input_type: c_int,
    pub input: [c_int; 3],
    pub output_type: c_int,
    pub output: [c_int; 3],
}
pub enum Gamepad {}
pub enum Joystick {}

#[cfg(windows)]
pub(crate) unsafe fn symbol(library: Handle, name: &'static [u8]) -> Option<*const c_void> {
    use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
    let ptr = unsafe { GetProcAddress(library, name.as_ptr()) }?;
    Some(ptr as *const c_void)
}

#[cfg(unix)]
pub(crate) unsafe fn symbol(library: Handle, name: &'static [u8]) -> Option<*const c_void> {
    unsafe extern "C" {
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }
    let ptr = unsafe { dlsym(library, name.as_ptr().cast()) };
    (!ptr.is_null()).then_some(ptr.cast_const())
}

macro_rules! api {
    ($($name:ident($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        pub struct Api { $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }
        impl Api {
            unsafe fn bind(library: Handle) -> Option<Self> {
                Some(Self { $($name: unsafe {
                    std::mem::transmute::<*const c_void, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(
                        symbol(library, concat!(stringify!($name), "\0").as_bytes())?)
                },)* })
            }
        }
    };
}
api! {
    SDL_GetVersion() -> c_int;
    SDL_SetHint(*const c_char, *const c_char) -> bool;
    SDL_InitSubSystem(u32) -> bool;
    SDL_Quit();
    SDL_free(*mut c_void);
    SDL_FlushEvents(u32, u32);
    SDL_IOFromConstMem(*const c_void, usize) -> *mut c_void;
    SDL_AddGamepadMappingsFromIO(*mut c_void, bool) -> c_int;
    SDL_AddGamepadMapping(*const c_char) -> c_int;
    SDL_ReloadGamepadMappings() -> bool;
    SDL_GetGamepadMappingForGUID(Guid) -> *mut c_char;
    SDL_GUIDToString(Guid, *mut c_char, c_int);
    SDL_UpdateGamepads();
    SDL_UpdateJoysticks();
    SDL_SetGamepadEventsEnabled(bool);
    SDL_SetJoystickEventsEnabled(bool);
    SDL_GetGamepads(*mut c_int) -> *mut u32;
    SDL_GetJoysticks(*mut c_int) -> *mut u32;
    SDL_IsGamepad(u32) -> bool;
    SDL_GetJoystickGUIDForID(u32) -> Guid;
    SDL_GetJoystickNameForID(u32) -> *const c_char;
    SDL_OpenJoystick(u32) -> *mut Joystick;
    SDL_CloseJoystick(*mut Joystick);
    SDL_GetNumJoystickButtons(*mut Joystick) -> c_int;
    SDL_GetNumJoystickAxes(*mut Joystick) -> c_int;
    SDL_GetNumJoystickHats(*mut Joystick) -> c_int;
    SDL_GetJoystickButton(*mut Joystick, c_int) -> bool;
    SDL_GetJoystickAxis(*mut Joystick, c_int) -> i16;
    SDL_GetJoystickAxisInitialState(*mut Joystick, c_int, *mut i16) -> bool;
    SDL_GetJoystickHat(*mut Joystick, c_int) -> u8;
    SDL_GetGamepadNameForID(u32) -> *const c_char;
    SDL_GetGamepadTypeForID(u32) -> c_int;
    SDL_OpenGamepad(u32) -> *mut Gamepad;
    SDL_CloseGamepad(*mut Gamepad);
    SDL_SetGamepadPlayerIndex(*mut Gamepad, c_int) -> bool;
    SDL_GamepadConnected(*mut Gamepad) -> bool;
    SDL_GetGamepadProperties(*mut Gamepad) -> u32;
    SDL_GetBooleanProperty(u32, *const c_char, bool) -> bool;
    SDL_GetGamepadBindings(*mut Gamepad, *mut c_int) -> *mut *mut Binding;
    SDL_GamepadHasButton(*mut Gamepad, c_int) -> bool;
    SDL_GetGamepadButton(*mut Gamepad, c_int) -> bool;
    SDL_GetGamepadAxis(*mut Gamepad, c_int) -> i16;
    SDL_GetNumGamepadTouchpads(*mut Gamepad) -> c_int;
    SDL_GetNumGamepadTouchpadFingers(*mut Gamepad, c_int) -> c_int;
    SDL_GetGamepadTouchpadFinger(*mut Gamepad, c_int, c_int, *mut bool, *mut f32, *mut f32, *mut f32) -> bool;
    SDL_GamepadHasSensor(*mut Gamepad, c_int) -> bool;
    SDL_SetGamepadSensorEnabled(*mut Gamepad, c_int, bool) -> bool;
    SDL_GamepadSensorEnabled(*mut Gamepad, c_int) -> bool;
    SDL_GetGamepadSensorData(*mut Gamepad, c_int, *mut f32, c_int) -> bool;
    SDL_GetGamepadPowerInfo(*mut Gamepad, *mut c_int) -> c_int;
    SDL_RumbleGamepad(*mut Gamepad, u16, u16, u32) -> bool;
    SDL_RumbleGamepadTriggers(*mut Gamepad, u16, u16, u32) -> bool;
    SDL_SetGamepadLED(*mut Gamepad, u8, u8, u8) -> bool;
    SDL_SendGamepadEffect(*mut Gamepad, *const c_void, c_int) -> bool;
}

impl Api {
    /// Only an absolute path is ever loaded: `MOONLIGHT_SDL`, or the SDL3 library beside this module.
    pub fn load() -> Option<Self> {
        let library = open_library()?;
        let api = unsafe { Self::bind(library) }?;
        (unsafe { (api.SDL_GetVersion)() } >= 3_002_000).then_some(api)
    }
}

#[cfg(windows)]
pub(crate) fn open_library() -> Option<Handle> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::LibraryLoader::LoadLibraryExW;
    let path: std::path::PathBuf = match std::env::var_os("MOONLIGHT_SDL") {
        Some(path) => path.into(),
        None => module_path()?.with_file_name("SDL3.dll"),
    };
    if !path.is_absolute() {
        return None;
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // LOAD_LIBRARY_SEARCH_SYSTEM32: its own imports come from Windows only.
    let library = unsafe { LoadLibraryExW(wide.as_ptr(), std::ptr::null_mut(), 0x800) };
    (!library.is_null()).then_some(library)
}

#[cfg(windows)]
fn module_path() -> Option<std::path::PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleExW};
    let mut module: Handle = std::ptr::null_mut();
    let mut name = [0u16; 1024];
    let n = unsafe {
        // FROM_ADDRESS | UNCHANGED_REFCOUNT
        if GetModuleHandleExW(6, module_path as *const u16, &mut module) == 0 {
            return None;
        }
        GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32) as usize
    };
    (n > 0 && n < name.len()).then(|| std::ffi::OsString::from_wide(&name[..n]).into())
}

#[cfg(unix)]
pub(crate) fn open_library() -> Option<Handle> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    unsafe extern "C" {
        fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    }
    const RTLD_LAZY: c_int = 1;
    let file_name = if cfg!(target_os = "macos") {
        "libSDL3.dylib"
    } else {
        "libSDL3.so.0"
    };
    let path: std::path::PathBuf = match std::env::var_os("MOONLIGHT_SDL") {
        Some(path) => path.into(),
        None => module_path()?.with_file_name(file_name),
    };
    if !path.is_absolute() || !path.is_file() {
        return None;
    }
    let cpath = CString::new(path.as_os_str().as_bytes()).ok()?;
    let library = unsafe { dlopen(cpath.as_ptr(), RTLD_LAZY) };
    (!library.is_null()).then_some(library)
}

#[cfg(unix)]
fn module_path() -> Option<std::path::PathBuf> {
    use std::{ffi::CStr, os::unix::ffi::OsStrExt};
    #[repr(C)]
    struct DlInfo {
        dli_fname: *const c_char,
        dli_fbase: *mut c_void,
        dli_sname: *const c_char,
        dli_saddr: *mut c_void,
    }
    unsafe extern "C" {
        fn dladdr(addr: *const c_void, info: *mut DlInfo) -> c_int;
    }
    let mut info = DlInfo {
        dli_fname: std::ptr::null(),
        dli_fbase: std::ptr::null_mut(),
        dli_sname: std::ptr::null(),
        dli_saddr: std::ptr::null_mut(),
    };
    if unsafe { dladdr(module_path as *const c_void, &mut info) } == 0 || info.dli_fname.is_null() {
        return None;
    }
    let bytes = unsafe { CStr::from_ptr(info.dli_fname) }.to_bytes();
    Some(std::ffi::OsStr::from_bytes(bytes).into())
}
