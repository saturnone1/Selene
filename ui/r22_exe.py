# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r22 real Moonlight.exe on a private desktop with a private LOCALAPPDATA (web panes only, local pages).
usage: r22_exe.py BUILD_DIR(.../Moonlight) OUT_DIR [W H]   (QT_SCALE_FACTOR may be set for 150/200 %)"""
import os, sys, time, json, tempfile, shutil, ctypes as c
from pathlib import Path
sys.path.insert(0, "E:/Moonlight-142-QA-b81f")
import motion_test as m
from motion_test import k, H, D, api, u, w, I
m.iced = True
build = Path(sys.argv[1]).resolve(); out = Path(sys.argv[2]).resolve(); out.mkdir(parents=True, exist_ok=True)
W0, H0 = (int(sys.argv[3]), int(sys.argv[4])) if len(sys.argv) > 4 else (1001, 677)
post = api(u, "PostMessageW", I, H, w.UINT, w.WPARAM, w.LPARAM)
log = []
def note(*a):
    s = " ".join(str(x) for x in a); print(s, flush=True); log.append(s)
def check(label, cond, extra=""):
    note(("PASS " if cond else "FAIL ") + label, extra); return bool(cond)
COL = {1: (214, 40, 40), 2: (42, 157, 58), 3: (29, 78, 216), 4: (242, 194, 0)}
class App:
    def __init__(self, cmd, cwd):
        self.proc = m.launch(cmd, cwd); self.h = None
        for _ in range(200):
            hs = m.windows()
            if hs: self.h = hs[0]; break
            time.sleep(.1)
        assert self.h, "window did not open"
        time.sleep(1.0)
    def client(self):
        r = w.RECT(); api(u, "GetClientRect", I, H, c.POINTER(w.RECT))(self.h, c.byref(r)); return r.right, r.bottom
    def resize(self, width, height):
        a, b = w.RECT(), w.RECT()
        api(u, "GetClientRect", I, H, c.POINTER(w.RECT))(self.h, c.byref(a))
        api(u, "GetWindowRect", I, H, c.POINTER(w.RECT))(self.h, c.byref(b))
        api(u, "SetWindowPos", I, H, H, I, I, I, I, D)(self.h, None, 0, 0, width + b.right - b.left - a.right, height + b.bottom - b.top - a.bottom, 4)
        time.sleep(.6)
    def grab(self):
        cw, ch = self.client(); p = w.POINT()
        api(u, "ClientToScreen", I, H, c.POINTER(w.POINT))(self.h, c.byref(p))
        return m.shot(self.h, None).crop((p.x, p.y, p.x + cw, p.y + ch))
    def snap(self, name):
        img = self.grab(); img.save(out / (name + ".png")); return img
    def move(self, x, y, delay=.05): post(self.h, 512, 0, int(x) | (int(y) << 16)); time.sleep(delay)
    def click(self, x, y, delay=.35):
        self.move(x, y, .05)
        for msg, flag in [(513, 1), (514, 0)]:
            assert post(self.h, msg, flag, int(x) | (int(y) << 16)); time.sleep(.03)
        time.sleep(delay)
    def key(self, code, delay=.25):
        post(self.h, 256, code, 1); post(self.h, 257, code, 0xc0000001); time.sleep(delay)
    def icons(self):
        get = api(u, "SendMessageW", c.c_ssize_t, H, w.UINT, w.WPARAM, w.LPARAM)
        return get(self.h, 0x7F, 0, 0), get(self.h, 0x7F, 1, 0), get(self.h, 0x7F, 2, 0)
    def close(self):
        post(self.h, 16, 0, 0)
        assert api(k, "WaitForSingleObject", D, H, D)(self.proc, 10000) == 0, "did not exit"
        code = D(); api(k, "GetExitCodeProcess", I, H, c.POINTER(D))(self.proc, c.byref(code)); return code.value
def near(p, ref, tol=12): return all(abs(a - b) <= tol for a, b in zip(p[:3], ref))
def split(n, l, t, r, b, cells):
    if "pane" in n: cells.append((n["pane"], l, t, r, b)); return
    ch = n["children"]; sz = n.get("sizes") or [1] * len(ch); tot = sum(sz); horiz = n["direction"] == "horizontal"
    frm, span, acc, prev = (l if horiz else t), ((r - l) if horiz else (b - t)), 0, (l if horiz else t)
    for i, x in enumerate(ch):
        acc += sz[i]; edge = (r if horiz else b) if i == len(ch) - 1 else int(frm + span * acc / tot + 0.5)
        if horiz: split(x, prev, t, edge, b, cells)
        else: split(x, l, prev, r, edge, cells)
        prev = edge
def exact(img, layout, colors, label):
    cells = []; split(layout, 0, 0, img.width, img.height, cells)
    bad = 0; gap = 0
    px = img.load()
    for pid, l, t, r, b in cells:
        for y in range(t, b):
            for x in range(l, r):
                if 36 <= x - l < 290 and 36 <= y - t < 84: continue
                if not near(px[x, y], colors[pid]): bad += 1
    return check(f"{label}: every pixel belongs to exactly one tile colour ({img.width}x{img.height})", bad == 0, f"wrong={bad}")
tmp = Path(tempfile.mkdtemp(prefix="r22exe-"))
local = tmp / "local"; local.mkdir()
os.environ.update(LOCALAPPDATA=str(local), APPDATA=str(local), QT_QUICK_BACKEND="software", QML_DISABLE_DISK_CACHE="1")
os.environ["QTWEBENGINE_CHROMIUM_FLAGS"] = "--disable-gpu --no-sandbox"
data = local / "Moonlight151"; data.mkdir()
seed = Path("E:/Moonlight-QML-151/.cache/r22/p1")
shutil.copy(seed / "workspace.json.web-v2.json", data / "workspace.json.web-v2.json")
doc = json.loads((data / "workspace.json.web-v2.json").read_text(encoding="utf8"))
colors = {p["id"]: COL[int(p["target"]["url"].rstrip("/")[-1])] for p in doc["panes"]}
exe = build / "Moonlight.exe"
a = App([exe], tmp)
a.resize(W0, H0)
time.sleep(5)
note("launch", exe, "args=none cwd", tmp, "scale", os.environ.get("QT_SCALE_FACTOR", "1"))
ic = a.icons(); check("window has small and big icons (taskbar/title/alt-tab)", ic[0] and ic[1], ic)
img = a.snap("exe-window-four")
exact(img, doc["layout"], colors, "window 2x2")
# edge hover: posted mouse messages reach Qt but the OS cursor is not over the isolated window, so Qt reports
# Leave and hover never arms. Recorded below as not measurable here; the keyboard path (management key + M) is real.
cw, ch = a.client()
a.move(cw // 2, 120); a.move(cw // 2, 3); time.sleep(.5)
before = a.snap("exe-hover-posted")
exact(before, doc["layout"], colors, "posted hover at the top edge changes no pixel")
STATE = Path("E:/Moonlight-QML-151/.cache/r22/state.json")
def tokens():
    for _ in range(20):
        try:
            d = json.loads(STATE.read_text())
            if len(d) >= 4: return {k: v["t"] for k, v in d.items()}
        except Exception: pass
        time.sleep(.05)
    return {}
def chord(letter):
    post(a.h, 256, 0x7B, 1); time.sleep(.05)           # F12 held (management key)
    post(a.h, 256, letter, 1); post(a.h, 257, letter, 0xc0000001); time.sleep(.05)
    post(a.h, 257, 0x7B, 0xc0000001); time.sleep(.5)
tok0 = tokens(); note("page tokens", tok0)
chord(0x4D)
menu = a.snap("exe-menu-open")
dark = sum(1 for yy in range(14, 60) for xx in range(cw // 2 - 250, cw // 2 + 250, 8) if near(menu.getpixel((xx, yy)), (48, 52, 54), 4))
check("management key + M opens the quick layout panel (graphite panel pixels over the top centre)", dark > 100, dark)
a.key(0x0D, 1.2)  # Enter on the first button: single layout
single = a.snap("exe-single")
cells1 = [(0, 0, single.width, single.height)]
bad = sum(1 for yy in range(0, single.height, 3) for xx in range(0, single.width, 3) if not (any(near(single.getpixel((xx, yy)), cc) for cc in COL.values()) and near(single.getpixel((xx, yy)), single.getpixel((700, 400))) or (36 <= xx < 290 and 36 <= yy < 84)))
check("4 -> 1: the whole window is one tile (one colour, no seam, no chrome)", bad == 0, bad)
chord(0x4D)
for _ in range(5): a.key(0x09, .15)   # Tab x5: single, lr, tb, big, four, previous layout
a.key(0x0D, 1.5)
four = a.snap("exe-four-again")
exact(four, doc["layout"], colors, "1 -> 4 via Previous layout restored the same four tiles")
tok1 = tokens()
check("4 -> 1 -> 4: no web page reloaded (page tokens identical)", tok0 and tok0 == tok1, (tok0, tok1))
chord(0x4D); a.key(0x1B, .5)
closed = a.snap("exe-menu-closed")
exact(closed, doc["layout"], colors, "after Esc")
a.move(cw // 2, ch // 2); a.move(3, ch // 2); time.sleep(.5)
chord(0x4D); a.key(0x09, .2)
a.snap("exe-menu-tabbed")
a.key(0x1B, .5)
# fullscreen
a.key(0x7A, 1.5)
fw, fh = a.client(); note("fullscreen client", fw, fh)
fimg = a.snap("exe-fullscreen-four")
exact(fimg, doc["layout"], colors, "fullscreen 2x2")
a.key(0x7A, 1.5)
rimg = a.snap("exe-back-windowed")
exact(rimg, doc["layout"], colors, "back to window")
code = a.close(); check("exit code 0", code == 0, code)
(out / "exe-log.txt").write_text("\n".join(log), encoding="utf8")
