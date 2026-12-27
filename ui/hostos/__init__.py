# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Operating system services used by the workspace UI.

Each target module supplies the same names:
data_dir, load_engine, text_scale, motion_off, ui_language, capture_target,
foreground, virtual_key, lock_file, clipboard, console.
"""
import sys

if sys.platform == "win32":
    from .windows import *
else:
    from .portable import *
