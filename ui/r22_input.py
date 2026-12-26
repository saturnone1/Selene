# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r22 real Moonlight.exe + sunshine-host fixture: input target protection. usage via r22_priv.py: BUILD OUT PROFILE HOST EVENTS"""
import os, sys, time, json, tempfile, re, ctypes as c
from pathlib import Path
sys.path.insert(0, "E:/Moonlight-142-QA-b81f")
import motion_test as m
from motion_test import k, H, D, api, u, w, I
m.iced = True
build, out, prof, host, events = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(sys.argv[3]), sys.argv[4], Path(sys.argv[5])
out.mkdir(parents=True, exist_ok=True)
post = api(u, "PostMessageW", I, H, w.UINT, w.WPARAM, w.LPARAM)
log = []
def note(*a):
    s = " ".join(str(x) for x in a); print(s, flush=True); log.append(s)
def check(label, cond, extra=""):
    note(("PASS " if cond else "FAIL ") + label, extra); return bool(cond)
class App:
    def __init__(self, cmd, cwd):
        self.proc = m.launch(cmd, cwd); self.h = None
        for _ in range(200):
            hs = m.windows()
            if hs: self.h = hs[0]; break
            time.sleep(.1)
        assert self.h; time.sleep(1.0)
    def resize(self, width, height):
        a, b = w.RECT(), w.RECT()
        api(u, "GetClientRect", I, H, c.POINTER(w.RECT))(self.h, c.byref(a))
        api(u, "GetWindowRect", I, H, c.POINTER(w.RECT))(self.h, c.byref(b))
        api(u, "SetWindowPos", I, H, H, I, I, I, I, D)(self.h, None, 0, 0, width + b.right - b.left - a.right, height + b.bottom - b.top - a.bottom, 4)
        time.sleep(.6); self.width, self.height = width, height
    def grab(self):
        r = w.RECT(); api(u, "GetClientRect", I, H, c.POINTER(w.RECT))(self.h, c.byref(r)); p = w.POINT()
        api(u, "ClientToScreen", I, H, c.POINTER(w.POINT))(self.h, c.byref(p))
        return m.shot(self.h, None).crop((p.x, p.y, p.x + r.right, p.y + r.bottom))
    def snap(self, n): i = self.grab(); i.save(out / (n + ".png")); return i
    def move(self, x, y): post(self.h, 512, 0, int(x) | (int(y) << 16)); time.sleep(.04)
    def click(self, x, y, delay=.4):
        self.move(x, y)
        for msg, flag in [(513, 1), (514, 0)]:
            post(self.h, msg, flag, int(x) | (int(y) << 16)); time.sleep(.04)
        time.sleep(delay)
    def down(self, vk): post(self.h, 256, vk, 1 | (vk << 16)); time.sleep(.05)
    def up(self, vk): post(self.h, 257, vk, 0xc0000001 | (vk << 16)); time.sleep(.05)
    def tap(self, vk, n=1):
        for _ in range(n): self.down(vk); self.up(vk); time.sleep(.03)
    def chord(self, letter):
        self.down(0x7B); self.down(letter); self.up(letter); self.up(0x7B); time.sleep(.6)
    def close(self):
        post(self.h, 16, 0, 0)
        api(k, "WaitForSingleObject", D, H, D)(self.proc, 10000)
def ev():
    rows = []
    try:
        for line in events.read_text(errors="ignore").splitlines():
            p = line.split()
            if len(p) >= 5: rows.append((p[1], int(p[2]), p[0]))
    except Exception: pass
    return rows
def mouse_downs():
    p = events.parent / "pointer.jsonl"
    try: return sum(1 for l in p.read_text().splitlines() if json.loads(l)[1] == 513)
    except Exception: return 0
def count(kind, code=None):
    return sum(1 for r in ev() if r[0] == kind and (code is None or r[1] == code))
STATE = Path("E:/Moonlight-QML-151/.cache/r22/state.json")
def page_state():
    for _ in range(20):
        try:
            d = json.loads(STATE.read_text())
            if len(d) >= 1: return d
        except Exception: pass
        time.sleep(.05)
    return {}
tmp = Path(tempfile.mkdtemp(prefix="r22in-"))
local = tmp / "local"; local.mkdir()
os.environ.update(LOCALAPPDATA=str(local), APPDATA=str(local), QT_QUICK_BACKEND="software", QML_DISABLE_DISK_CACHE="1")
os.environ["QTWEBENGINE_CHROMIUM_FLAGS"] = "--disable-gpu --no-sandbox"
exe = build / "Moonlight.exe"
for name in ("workspace.json.web-v2.json", "workspace.json"):
    f = prof / name
    if f.exists():
        d = json.loads(f.read_text(encoding="utf8")); d["absoluteMouseMode"] = True; d["systemKeys"] = "local"; f.write_text(json.dumps(d), encoding="utf8")
a = App([exe, "--profile", str(prof / "workspace.json"), "--connect-visible"], tmp)
a.resize(1000, 640)
ok = api(u, "SetThreadDesktop", I, H)(m.desk)
fg = api(u, "SetForegroundWindow", I, H)(a.h)
api(u, "SetActiveWindow", H, H)(a.h)
get = api(u, "GetForegroundWindow", H)
note("SetThreadDesktop", ok, "SetForegroundWindow", fg, "foreground is Moonlight", get() == a.h)
time.sleep(9)
img = a.snap("in-1-live")
bright = sum(1 for yy in range(200, 440, 8) for xx in range(10, 490, 8) if all(abs(p - q) < 40 for p, q in zip(img.getpixel((xx, yy))[:3], (255, 251, 237))))
check("PC fixture frames visible in the left tile, web in the right", bright > 100, bright)
base_press = count("2"); base_btn = mouse_downs()
# 1. first click starts input and is not forwarded
a.click(250, 320, .8)
a.snap('in-1b-after-start-click')
check("the click that starts input is not forwarded to the PC", mouse_downs() == base_btn, (mouse_downs(), base_btn))
# 2. keys: 12 taps arrive exactly once
p0 = count("2", 65); r0 = count("3", 65)
a.tap(0x41, 12); time.sleep(.8); a.snap('in-1c-after-keys')
dp, dr = count("2", 65) - p0, count("3", 65) - r0
check("12 key taps -> 12 presses, 12 releases on the PC (no loss, no duplicate)", dp == 12 and dr == 12, (dp, dr))
if os.environ.get('R23_RECAP'):
    a.tap(0x1B); time.sleep(1.0)
    a.click(250, 320, 2.0); time.sleep(1.0)
    q0 = count('2', 65); a.tap(0x41, 3); time.sleep(.8)
    note('DIAG recapture after Esc-release (no web involved): A presses', count('2', 65) - q0)
    a.snap('in-1g-recap-noweb')
    hp2 = count('2', 67); hr2 = count('3', 67)
    a.down(0x43); time.sleep(.5)
    check('held key C reached the PC (no web involved)', count('2', 67) - hp2 >= 1, count('2', 67) - hp2)
    a.chord(0x4D); time.sleep(.8)
    check('opening local control released the held key on the PC (explicit engine Release)', count('3', 67) - hr2 >= 1, count('3', 67) - hr2)
    a.snap('in-1h-local-menu-after-hold')
    a.up(0x43); a.tap(0x1B); time.sleep(.5)
# 3. mouse click in captured PC video
b0 = mouse_downs(); a.click(250, 320, .8)
check("click in captured PC video arrives once", mouse_downs() - b0 == 1, mouse_downs() - b0)
# 4. click the web tile: input moves to the web, the PC receives nothing more
wp = count("2")
if os.environ.get('R22_ESC'): a.tap(0x1B); time.sleep(1.5)
a.click(500 + 60, 58, 3.0)
for ch in (0x58, 0x59, 0x5A): a.tap(ch); time.sleep(.1)
time.sleep(1.2)
a.snap('in-1d-after-web-typing')
note('DIAG state after first typing', {k: v.get('v') for k, v in page_state().items()})
a.click(500 + 70, 58, 1.0)
for ch in (0x51, 0x52): a.tap(ch)
time.sleep(1.0)
note('DIAG state after second click+typing', {k: v.get('v') for k, v in page_state().items()})
st = page_state()
vals = {k: v.get("v") for k, v in st.items()}
check("keys typed after clicking the web tile reach the web page", any(v and "xyz" in v.lower() for v in vals.values()), vals)
check("and none of them reached the PC (misdelivery 0)", count("2") == wp, (count("2"), wp))
# 5. restart input, hold a key, open local control: the pressed key is released to the original target
a.click(250, 320, 2.0)
time.sleep(1.0)
a.snap('in-1e-recapture'); ap0 = count('2', 65); a.tap(0x41); time.sleep(.5)
note('DIAG recapture probe A press', count('2', 65) - ap0)
if count('2', 65) - ap0 == 0:
    md0 = mouse_downs(); a.click(250, 320, 2.0); note('DIAG third click forwarded to PC (means capture was active)', mouse_downs() - md0); time.sleep(1.0); ap1 = count('2', 65); a.tap(0x41); time.sleep(.5)
    note('DIAG second recapture click, A press', count('2', 65) - ap1)
    a.snap('in-1f-recapture2')
hp = count("2", 67); hr = count("3", 67)
a.down(0x43); time.sleep(.4)
check("held key reached the PC", count("2", 67) - hp >= 1, count("2", 67) - hp)
a.chord(0x4D)
time.sleep(.8)
rel = count("3", 67) - hr
check("opening local control released the pressed key on the PC", rel >= 1, rel)
a.snap("in-2-menu-with-input-line")
a.up(0x43)
a.tap(0x1B); time.sleep(.5)
after = count("2")
a.tap(0x42, 3); time.sleep(.5)
check("after local control the PC receives no key (input target released)", count("2") == after, (count("2"), after))
note("events", len(ev()))
(out / "in-log.txt").write_text("\n".join(log), encoding="utf8")
a.close()
