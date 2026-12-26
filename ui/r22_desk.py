# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Run a script on a private non-interactive Windows desktop with the real 'windows' Qt platform.
usage: r22_desk.py SCRIPT [args...]"""
import os, sys
from pathlib import Path
base = Path(__file__).resolve().parents[1]
if "--inner" not in sys.argv:
    sys.path.insert(0, "E:/Moonlight-142-QA-b81f")
    import motion_test as m
    from motion_test import api, k, D, H, I
    import ctypes as c
    h = m.launch([sys.executable, __file__, *sys.argv[1:], "--inner"], base / "ui")
    api(k, "WaitForSingleObject", D, H, D)(h, 1700000)
    code = D(); api(k, "GetExitCodeProcess", I, H, c.POINTER(D))(h, c.byref(code))
    sys.exit(code.value)
import subprocess
args = [a for a in sys.argv[1:] if a != "--inner"]
os.environ["QT_QPA_PLATFORM"] = "windows"
sys.exit(subprocess.run([str(base / ".venv/Scripts/python.exe"), *args], cwd=str(base / "ui")).returncode)
