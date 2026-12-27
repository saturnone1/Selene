# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Compile the shaders next to this file: python ui/assets/hdr/build.py (needs PySide6)."""
from pathlib import Path
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
tool = shutil.which("pyside6-qsb", path=str(Path(sys.executable).parent)) or shutil.which("pyside6-qsb")
for source in sorted(here.glob("*.frag")):
    subprocess.run([tool, "--hlsl", "50", "--glsl", "300 es,330", "--msl", "20", "-o", f"{source}.qsb", str(source)], check=True)
