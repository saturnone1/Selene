# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Windows services."""
import ctypes as c
import msvcrt
import os
from pathlib import Path
import platform
import sys
import winreg

from PySide6.QtGui import QGuiApplication
from PySide6.QtQuick import QQuickView

import plain_clipboard as clipboard

__all__ = ["data_dir", "load_engine", "text_scale", "motion_off", "ui_language", "capture_target",
           "foreground", "virtual_key", "lock_file", "clipboard", "console"]


def data_dir():
    return Path(os.environ["LOCALAPPDATA"])


def load_engine(folder):
    """Return the engine library and the handles that must live as long as it does."""
    search = os.add_dll_directory(str(folder))
    os.environ["MOONLIGHT_FFMPEG"] = str(folder / "ffmpeg.exe")
    arch = "arm64" if platform.machine().upper() == "ARM64" else "x64"
    crypto = c.WinDLL(str(folder / f"libcrypto-3-{arch}.dll"), winmode=0x900)
    ssl = c.WinDLL(str(folder / f"libssl-3-{arch}.dll"), winmode=0x900)
    return c.CDLL(str(folder / "moon151.dll"), winmode=0x900), (search, crypto, ssl)


def console():
    """Selene.exe is a windowed program and starts without output. Take the file or pipe the caller
    gave it, or else the console it was started from. False: nobody can read it."""
    kernel = c.WinDLL("kernel32", use_last_error=True)
    kernel.GetStdHandle.restype = c.c_void_p
    kernel.GetFileType.argtypes = [c.c_void_p]
    attached, seen = False, True
    for name, number in (("stdout", -11), ("stderr", -12)):
        if getattr(sys, name) is not None:
            continue
        handle = kernel.GetStdHandle(number)
        if handle and kernel.GetFileType(handle) in (1, 3):  # disk, pipe
            stream = open(msvcrt.open_osfhandle(handle, os.O_TEXT), "w", errors="replace", buffering=1)
        else:
            attached = attached or bool(kernel.AttachConsole(-1))
            seen = seen and attached
            stream = open("CONOUT$" if attached else os.devnull, "w", errors="replace", buffering=1)
        setattr(sys, name, stream)
    return seen


def text_scale():
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Accessibility") as key:
            return winreg.QueryValueEx(key, "TextScaleFactor")[0]/100
    except (OSError, TypeError):
        return 1.0


def motion_off():
    # Windows 'Animation effects' off means reduced motion; never animate then.
    try:
        flag = c.c_int(1)
        if c.windll.user32.SystemParametersInfoW(0x1042, 0, c.byref(flag), 0):
            return not flag.value
    except Exception:
        pass
    return False


def ui_language():
    tag = c.create_unicode_buffer(85)
    api = c.windll.kernel32
    api.LCIDToLocaleName(api.GetUserDefaultUILanguage(), tag, len(tag), 0)
    return tag.value


def capture_target(window):
    """Fields that let the engine capture the pointer and system keys of this window."""
    if QGuiApplication.platformName() != "windows":
        return None
    return dict(hwnd=int(window.winId()), fullscreen=window.visibility() == QQuickView.FullScreen)


def foreground():
    get = c.windll.user32.GetForegroundWindow
    get.restype = c.c_void_p
    return get()


def virtual_key(event):
    return event.nativeVirtualKey()


def lock_file(file):
    """Take the lock or raise OSError. Closing the file releases it."""
    msvcrt.locking(file.fileno(), msvcrt.LK_NBLCK, 1)
