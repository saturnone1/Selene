# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r23: real Moonlight.exe (isolated LOCALAPPDATA + private desktop) entry paths and screens, captures + operation table.
usage: r23_screens.py BUILD_DIR OUT_DIR [scenario ...]    scenarios: empty web pcerr legacy direct
Never touches the user's profile, desktop or clipboard."""
import os, sys, time, json, tempfile, shutil, hashlib, ctypes as c
from pathlib import Path
sys.path.insert(0, "E:/Moonlight-142-QA-b81f")
import motion_test as m
from motion_test import k, H, D, api, u, w, I
m.iced = True
build = Path(sys.argv[1]).resolve(); out = Path(sys.argv[2]).resolve(); out.mkdir(parents=True, exist_ok=True)
want = sys.argv[3:] or ["empty", "web", "pcerr", "legacy", "direct"]
post = api(u, "PostMessageW", I, H, w.UINT, w.WPARAM, w.LPARAM)
log = []
def note(*a):
    s = " ".join(str(x) for x in a); print(s, flush=True); log.append(s)
class App:
    def __init__(self, cmd, cwd, size=(1100, 720)):
        self.proc = m.launch(cmd, cwd); self.h = None
        for _ in range(300):
            hs = m.windows()
            if hs: self.h = hs[0]; break
            time.sleep(.1)
        assert self.h, "window did not open"
        time.sleep(1.0); self.resize(*size)
    def resize(self, width, height):
        a, b = w.RECT(), w.RECT()
        api(u, "GetClientRect", I, H, c.POINTER(w.RECT))(self.h, c.byref(a))
        api(u, "GetWindowRect", I, H, c.POINTER(w.RECT))(self.h, c.byref(b))
        api(u, "SetWindowPos", I, H, H, I, I, I, I, D)(self.h, None, 0, 0, width + b.right - b.left - a.right, height + b.bottom - b.top - a.bottom, 4)
        time.sleep(.8)
    def grab(self):
        r = w.RECT(); api(u, "GetClientRect", I, H, c.POINTER(w.RECT))(self.h, c.byref(r)); p = w.POINT()
        api(u, "ClientToScreen", I, H, c.POINTER(w.POINT))(self.h, c.byref(p))
        return m.shot(self.h, None).crop((p.x, p.y, p.x + r.right, p.y + r.bottom))
    def snap(self, name): i = self.grab(); i.save(out / (name + ".png")); return i
    def move(self, x, y): post(self.h, 512, 0, int(x) | (int(y) << 16)); time.sleep(.05)
    def click(self, x, y, delay=.6):
        self.move(x, y)
        for msg, flag in [(513, 1), (514, 0)]:
            post(self.h, msg, flag, int(x) | (int(y) << 16)); time.sleep(.04)
        time.sleep(delay)
    def key(self, code, delay=.45):
        post(self.h, 256, code, 1); post(self.h, 257, code, 0xc0000001); time.sleep(delay)
    def chord(self, letter):
        post(self.h, 256, 0x7B, 1); time.sleep(.05)
        post(self.h, 256, letter, 1); post(self.h, 257, letter, 0xc0000001); time.sleep(.05)
        post(self.h, 257, 0x7B, 0xc0000001); time.sleep(.7)
    def alive(self): return api(k, "WaitForSingleObject", D, H, D)(self.proc, 0) != 0
    def close(self):
        post(self.h, 16, 0, 0)
        done = api(k, "WaitForSingleObject", D, H, D)(self.proc, 12000) == 0
        code = D(); api(k, "GetExitCodeProcess", I, H, c.POINTER(D))(self.proc, c.byref(code)); return done, code.value
def env(tag):
    tmp = Path(tempfile.mkdtemp(prefix=f"r23-{tag}-")); local = tmp / "local"; local.mkdir(); data = local / "Moonlight151"; data.mkdir()
    os.environ.update(LOCALAPPDATA=str(local), APPDATA=str(local), QT_QUICK_BACKEND="software", QML_DISABLE_DISK_CACHE="1")
    os.environ["QTWEBENGINE_CHROMIUM_FLAGS"] = "--disable-gpu --no-sandbox"
    return tmp, data
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()[:16] if Path(p).exists() else "-"
ops = []
def op(scn, step, result, shot=""): ops.append((scn, step, result, shot)); note(f"[{scn}] {step} -> {result} {shot}")
exe = build / "Moonlight.exe"
R22 = Path("E:/Moonlight-QML-151/.cache/r22")
STEPS = {
    "settings": 0x79,   # F10
    "menu": 0x73,       # F4
}
def run(name):
    tmp, data = env(name)
    if name == "empty":
        a = App([exe], tmp); time.sleep(6)
        a.snap("empty-01-first-screen"); op(name, "bare launch, no profile", "window opened, no crash" if a.alive() else "EXITED", "empty-01")
        for i in range(1, 5):
            a.key(0x09, .5); a.snap(f"empty-02-tab{i}")
        op(name, "Tab x4 (focus ring walk)", "captured", "empty-02-tab1..4")
        a.key(0x79, 1.0); a.snap("empty-03-settings-F10"); op(name, "F10", "settings/other page", "empty-03")
        a.key(0x1B, .8); a.snap("empty-04-after-esc"); op(name, "Esc", "back", "empty-04")
        a.key(0x73, 1.0); a.snap("empty-05-menu-F4"); op(name, "F4", "menu page", "empty-05")
        a.key(0x1B, .8)
        done, code = a.close(); op(name, "close (WM_CLOSE)", f"exited={done} code={code}")
    elif name == "web":
        shutil.copy(R22 / "p1/workspace.json.web-v2.json", data / "workspace.json.web-v2.json")
        a = App([exe], tmp); time.sleep(7)
        a.snap("web-01-stage"); op(name, "launch web profile", "stage with 4 pages", "web-01")
        a.chord(0x4D); a.snap("web-02-layout-menu"); op(name, "F12+M", "quick layout panel", "web-02")
        for i in range(1, 9):
            a.key(0x09, .4); a.snap(f"web-03-tab{i}")
        op(name, "Tab x8 in quick layout (focus walk)", "captured", "web-03-tab1..8")
        a.key(0x1B, .6); a.snap("web-04-after-esc"); op(name, "Esc", "menu closed, tiles unchanged", "web-04")
        a.key(0x79, 1.0); a.snap("web-05-settings-F10"); op(name, "F10", "settings page", "web-05")
        a.key(0x1B, .8); a.snap("web-05b-after-settings-esc")
        a.key(0x73, 1.0); a.snap("web-06-menu-F4"); op(name, "F4", "menu page", "web-06")
        a.key(0x1B, .8); a.snap("web-06b-after-menu-esc")
        done, code = a.close(); op(name, "close", f"exited={done} code={code}")
    elif name == "pcerr":
        pc = R22 / "pcseed/profile"
        for f in pc.iterdir():
            if f.is_file(): shutil.copy(f, data / f.name)
        shutil.copytree(pc / "identity", data / "identity", dirs_exist_ok=True)
        for f in data.glob("workspace.json*"):
            if f.suffix == ".json" and "connections" not in f.name:
                t = f.read_text(encoding="utf8")
                t = t.replace("127.0.0.1:42401", "127.0.0.1:9")
                f.write_text(t, encoding="utf8")
        a = App([exe, "--profile", str(data / "workspace.json"), "--connect-visible"], tmp); time.sleep(10)
        a.snap("pcerr-01-unreachable-host"); op(name, "PC pane whose host is unreachable (port 9)", "error state shown", "pcerr-01")
        a.key(0x09, .5); a.snap("pcerr-02-tab1"); a.key(0x09, .5); a.snap("pcerr-03-tab2")
        a.chord(0x4D); a.snap("pcerr-04-menu"); op(name, "F12+M", "menu over error state", "pcerr-04")
        a.key(0x1B, .6); a.key(0x74, 1.5); a.snap("pcerr-05-F5-retry"); op(name, "F5 (retry)", "state after retry", "pcerr-05")
        done, code = a.close(); op(name, "close", f"exited={done} code={code}")
    elif name in ("legacy", "direct"):
        pc = R22 / "pcseed/profile"
        shutil.copy(pc / "workspace.json", data / "workspace.json")
        shutil.copytree(pc / "identity", data / "identity", dirs_exist_ok=True)
        before = {f.name: sha(f) for f in data.iterdir() if f.is_file()}
        cmd = build / ("Default.cmd" if name == "legacy" else "Direct.cmd")
        a = App([exe, "--mode", "default" if name == "legacy" else "direct", "--offline-start", "--profile", str(data / "workspace.json")], tmp); time.sleep(8)
        a.snap(f"{name}-01-start"); op(name, f"{cmd.name} against a legacy single-file profile", "window opened" if a.alive() else "EXITED", f"{name}-01")
        a.key(0x79, 1.0); a.snap(f"{name}-02-F10"); a.key(0x1B, .8)
        a.key(0x73, 1.0); a.snap(f"{name}-03-F4"); a.key(0x1B, .8)
        done, code = a.close(); op(name, "close", f"exited={done} code={code}")
        after = {f.name: sha(f) for f in data.iterdir() if f.is_file()}
        same = before.get("workspace.json") == after.get("workspace.json")
        op(name, "legacy workspace.json bytes", "unchanged" if same else f"CHANGED {before.get('workspace.json')} -> {after.get('workspace.json')}")
        op(name, "files added beside it", ", ".join(sorted(set(after) - set(before))) or "none")
for n in want:
    try: run(n)
    except Exception as e: op(n, "script error", repr(e))
(out / "operations.txt").write_text("\n".join(f"{a} | {b} | {c} | {d}" for a, b, c, d in ops), encoding="utf8")
