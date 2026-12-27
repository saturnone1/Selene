# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Portable copies keep settings and pairings in their own folder.

A file named portable.dat next to the program turns this on. Everything goes to "data" beside it.
"""
import os
from pathlib import Path
import sys

MARKER, DATA = "portable.dat", "data"


def program_folder():
    """The folder the user carries. None when started from source."""
    if not getattr(sys, "frozen", False):
        return None
    # An AppImage runs from a read-only mount. The runtime names the file the user started.
    return Path(os.environ.get("APPIMAGE") or sys.executable).resolve().parent


def data_folder():
    folder = program_folder()
    return folder / DATA if folder and (folder / MARKER).is_file() else None


def enter(data):
    """Call before the engine and Qt start."""
    os.environ["SELENE_PORTABLE"] = "1"  # The engine then stores a client key that opens on any PC.
    os.environ.setdefault("QML_DISK_CACHE_PATH", str(data / "cache"))


class Notice:
    """Tell the user once per folder what sharing it means."""

    def __init__(self, data):
        self.file = data / "notice-shown"

    def due(self):
        return not self.file.exists()

    def shown(self):
        try:
            self.file.parent.mkdir(parents=True, exist_ok=True)
            self.file.touch()
        except OSError:
            pass  # It appears again next time.
