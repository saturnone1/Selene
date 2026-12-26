# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Real Moonlight.exe on a private desktop with a private LOCALAPPDATA. No user desktop, clipboard or install is touched.
usage: r21_exe.py BUILD_DIR(…/Moonlight) OUT_DIR"""
import os, sys, time, json, tempfile, subprocess, ctypes as c
from pathlib import Path
sys.path.insert(0, "E:/Moonlight-142-QA-b81f")
import motion_test as m
from motion_test import k, H, D, api, u, w, I
m.iced = True
build = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve(); out.mkdir(parents=True, exist_ok=True)
post = api(u, "PostMessageW", I, H, w.UINT, w.WPARAM, w.LPARAM)
log = []
def note(*a):
    s = " ".join(str(x) for x in a); print(s, flush=True); log.append(s)

class App:
    def __init__(self, cmd, cwd):
        self.proc = m.launch(cmd, cwd)
        self.h = None
        for _ in range(150):
            hs = m.windows()
            if hs: self.h = hs[0]; break
            time.sleep(.1)
        assert self.h, "window did not open"
        time.sleep(.8)
        self.resize(960, 640)
    def resize(self, width, height):
        a, b = w.RECT(), w.RECT()
        api(u, "GetClientRect", I, H, c.POINTER(w.RECT))(self.h, c.byref(a))
        api(u, "GetWindowRect", I, H, c.POINTER(w.RECT))(self.h, c.byref(b))
        self.width, self.height = width, height
        api(u, "SetWindowPos", I, H, H, I, I, I, I, D)(self.h, None, 0, 0, width + b.right - b.left - a.right, height + b.bottom - b.top - a.bottom, 4)
        time.sleep(.4)
        p = w.POINT()
        api(u, "ClientToScreen", I, H, c.POINTER(w.POINT))(self.h, c.byref(p))
        self.offset = (p.x, p.y)
    def grab(self):
        x, y = self.offset
        return m.shot(self.h, None).crop((x, y, x + self.width, y + self.height))
    def snap(self, name):
        img = self.grab(); img.save(out / (name + ".png")); return img
    def click(self, x, y, delay=.3):
        for msg, flag in [(512, 0), (513, 1), (514, 0)]:
            assert post(self.h, msg, flag, x | (y << 16)); time.sleep(.02)
        time.sleep(delay)
    def key(self, code):
        post(self.h, 256, code, 1); post(self.h, 257, code, 0xc0000001); time.sleep(.2)
    def type(self, text):
        for ch in text: post(self.h, 258, ord(ch), 1)
        time.sleep(.15)
    def close(self):
        post(self.h, 16, 0, 0)
        assert api(k, "WaitForSingleObject", D, H, D)(self.proc, 8000) == 0, "did not exit"
        code = D(); api(k, "GetExitCodeProcess", I, H, c.POINTER(D))(self.proc, c.byref(code))
        return code.value

def near(p, ref, tol=60): return all(abs(a - b) <= tol for a, b in zip(p[:3], ref))
tmp = Path(tempfile.mkdtemp(prefix="r21exe-"))
local = tmp / "local"; local.mkdir()
other = tmp / "elsewhere"; other.mkdir()
os.environ.update(LOCALAPPDATA=str(local), APPDATA=str(local), QT_QUICK_BACKEND="software", QML_DISABLE_DISK_CACHE="1")
os.environ["QTWEBENGINE_CHROMIUM_FLAGS"] = "--disable-gpu --no-sandbox"
data = local / "Moonlight151"
exe = build / "Moonlight.exe"
# 1. no-arg launch from an unrelated working directory: new profile shows three first-run paths
a = App([exe], other)
a.snap("exe-1-welcome")
note("launch", exe, "args=none", "cwd", other, "title ok")
note("files after bare launch", sorted(x.name for x in data.iterdir()) if data.exists() else "no data dir")
# 2. web path only: URL then Enter, no PC registration
a.click(655, 220); a.type("http://127.0.0.1:18081/"); a.key(13)
time.sleep(6)
img = a.snap("exe-2-web-rendered")
note("web pixel", img.getpixel((480, 300)), "expected red page")
assert near(img.getpixel((480, 300)), (214, 40, 40)), img.getpixel((480, 300))
side = data / "workspace.json.web-v2.json"
note("files after web", sorted(x.name for x in data.iterdir()), "identity entries", sorted(x.name for x in (data / "identity").iterdir()) if (data / "identity").exists() else None)
assert side.exists() and not (data / "workspace.json").exists()
note("exit", a.close())
before = side.read_bytes()
# 3. cold restart from the build folder as cwd
a = App([exe], build)
time.sleep(6)
img = a.snap("exe-3-cold-restart")
note("restart pixel", img.getpixel((480, 300)))
assert near(img.getpixel((480, 300)), (214, 40, 40))
note("exit", a.close(), "sibling unchanged by restart", side.read_bytes() == before)
# 4. legacy entries: Default.cmd and Direct.cmd against a legacy PC profile
legacy = tmp / "legacy"; legacy.mkdir()
doc = {"version": 1, "defaults": {}, "language": "ko", "registeredHosts": {"192.0.2.14:47989": {"name": "편집실 A"}},
       "panes": [{"id": "A", "host": "192.0.2.14:47989", "app": "Desktop"}, {"id": "B"}],
       "layout": {"direction": "horizontal", "sizes": [1, 1], "children": [{"pane": "A"}, {"pane": "B"}]}, "presets": [], "activePane": "A"}
(legacy / "work.json").write_text(json.dumps(doc), encoding="utf8")
raw = (legacy / "work.json").read_bytes()
for mode in ("Default", "Direct"):
    a = App([os.environ["COMSPEC"], "/d", "/c", build / (mode + ".cmd"), "--profile", legacy / "work.json", "--identity-dir", legacy / "identity"], other)
    time.sleep(2)
    a.snap("exe-4-legacy-" + mode)
    note(mode, "exit", a.close(), "legacy profile unchanged", (legacy / "work.json").read_bytes() == raw, "sibling", (legacy / "work.json.web-v2.json").exists())
r = subprocess.run([os.environ["COMSPEC"], "/d", "/c", str(build / "Default.cmd"), "--applist", "127.0.0.1:1", str(legacy / "identity")], capture_output=True, timeout=30, cwd=str(other))
note("Default.cmd --applist routed to moon151-cli, rc", r.returncode, (r.stderr or r.stdout)[:80])
(out / "exe-log.txt").write_text("\n".join(log), encoding="utf8")
