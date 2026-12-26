# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Render the Moonlight/Sunshine icon family. usage: python build_icons.py   (needs PySide6)
Writes transparent PNG-embedded ICOs (16 24 32 48 64 128 256) into ../assets/icon."""
import struct, sys, hashlib
from pathlib import Path
from PySide6.QtCore import QBuffer, QIODevice
from PySide6.QtGui import QGuiApplication, QImage, QPainter
from PySide6.QtSvg import QSvgRenderer
app = QGuiApplication([])
D = Path(__file__).resolve().parent.parent / "assets/icon"
S = [16, 24, 32, 48, 64, 128, 256]
def render(svg, n):
    r = QSvgRenderer(str(D / svg)); im = QImage(n, n, QImage.Format_ARGB32); im.fill(0)
    p = QPainter(im); p.setRenderHints(QPainter.Antialiasing | QPainter.SmoothPixmapTransform); r.render(p); p.end(); return im
def png(im):
    b = QBuffer(); b.open(QIODevice.WriteOnly); im.save(b, "PNG"); return bytes(b.data())
FAMILY = {"moonlight": ("moonlight-moon.svg", "moonlight-moon-small.svg"),
          "sunshine": ("sunshine-sun.svg", "sunshine-sun-small.svg"),
          "moonlight-sunshine": ("moonlight-icon.svg", "moonlight-icon-small.svg")}
for name, (big, small) in FAMILY.items():
    frames = [png(render(small if n <= 32 else big, n)) for n in S]
    off = 6 + 16 * len(S); ent = b""; body = b""
    for n, d in zip(S, frames):
        ent += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(d), off + len(body)); body += d
    (D / f"{name}.ico").write_bytes(struct.pack("<HHH", 0, 1, len(S)) + ent + body)
    for n, d in zip(S, frames):
        (D / f"{name}-{n}.png").write_bytes(d)
    print(name, hashlib.sha256((D / f"{name}.ico").read_bytes()).hexdigest())
