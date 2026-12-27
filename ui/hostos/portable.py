# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Services shared by Linux and macOS, built on Qt and POSIX."""
import ctypes as c
import fcntl
import os
from pathlib import Path
import sys

from PySide6.QtCore import QLocale
from PySide6.QtGui import QGuiApplication
from PySide6.QtQuick import QQuickView

from . import keymap, qt_clipboard as clipboard

__all__ = ["data_dir", "load_engine", "text_scale", "motion_off", "ui_language", "capture_target",
           "foreground", "virtual_key", "lock_file", "clipboard", "console"]


def data_dir():
    if sys.platform == "darwin":
        return Path.home() / "Library/Application Support"
    base = os.environ.get("XDG_DATA_HOME", "")
    return Path(base) if os.path.isabs(base) else Path.home() / ".local/share"


def load_engine(folder):
    os.environ["MOONLIGHT_FFMPEG"] = str(folder / "ffmpeg")
    name = "libmoon151.dylib" if sys.platform == "darwin" else "libmoon151.so"
    return c.CDLL(str(folder / name)), ()


def console():
    """Whether the caller can read what this program prints."""
    return sys.stderr is not None


def text_scale():
    return 1.0  # Qt's default font already carries the desktop text size.


def motion_off():
    return os.environ.get("GTK_ENABLE_ANIMATIONS") == "0"


def ui_language():
    names = QLocale.system().uiLanguages()
    return names[0] if names else "en"


def capture_target(window):
    """Fields that let the engine capture the pointer on supported display servers."""
    if sys.platform.startswith("linux") and QGuiApplication.platformName() == "xcb":
        return dict(hwnd=int(window.winId()), fullscreen=window.visibility() == QQuickView.FullScreen)
    return None


def foreground():
    return None


def virtual_key(event):
    return keymap.translate(int(event.key()), int(event.nativeScanCode()), int(event.nativeVirtualKey()))


def lock_file(file):
    fcntl.flock(file.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
