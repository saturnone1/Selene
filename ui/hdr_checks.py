# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""HDR output check of the real workspace on Direct3D 11, on a hidden desktop (Windows).

    python ui/hdr_checks.py [refused|vulkan]

The engine is replaced, and it says the monitor is in HDR mode. On an SDR monitor Qt does not offer the
scRGB swap chain, and the first part checks that the window is then left alone. After that the check
claims support. `refused` checks that the workspace goes on in SDR when Qt still creates an 8-bit swap
chain. The default run ignores that too, so the scene is rendered as for HDR and read back from the
8-bit swap chain. `vulkan` checks only the tone mapping. Run it on an HDR monitor to exercise the real one.
"""
import copy
import ctypes
import http.server
import json
import os
from pathlib import Path
import struct
import sys
import tempfile
import threading

UI = Path(__file__).resolve().parent
sys.path.insert(0, str(UI))


def hidden_desktop():
    """A desktop that is never switched to: its windows paint, but nobody sees them."""
    user = ctypes.WinDLL("user32", use_last_error=True)
    user.CreateDesktopW.restype = ctypes.c_void_p
    user.CreateDesktopW.argtypes = [ctypes.c_wchar_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint, ctypes.c_uint, ctypes.c_void_p]
    user.SetThreadDesktop.argtypes = [ctypes.c_void_p]
    desktop = user.CreateDesktopW(f"SeleneHdr{os.getpid()}", None, None, 0, 0x1FF, None)
    assert desktop and user.SetThreadDesktop(desktop), ctypes.get_last_error()


hidden_desktop()
TMP_DIR = tempfile.TemporaryDirectory(prefix="selene-hdr-", ignore_cleanup_errors=True)
TMP = Path(TMP_DIR.name)
os.environ.update(LOCALAPPDATA=str(TMP), APPDATA=str(TMP), QT_QPA_PLATFORM="windows", QSG_RHI_BACKEND="vulkan" if "vulkan" in sys.argv[1:] else "d3d11",
                  QML_DISABLE_DISK_CACHE="1", QT_FORCE_STDERR_LOGGING="1", QT_SCALE_FACTOR="1", QTWEBENGINE_CHROMIUM_FLAGS="--disable-gpu",
                  QTWEBENGINE_DISABLE_SANDBOX="1")  # it cannot start on a hidden desktop; only the page below is loaded
REFUSED = "refused" in sys.argv[1:]
VULKAN = "vulkan" in sys.argv[1:]

import PySide6
import PySide6.QtQuick
for dll in Path(PySide6.__file__).parent.glob("Qt6Q*.dll"):
    try:
        ctypes.WinDLL(str(dll))
    except OSError:
        pass
from PySide6.QtCore import Q_ARG, QTimer, QPointF
from PySide6.QtGui import QGuiApplication, QImage
from PySide6.QtTest import QTest
import hdr
import main as M



class Page(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = b"<!doctype html><body style='background:#808080'></body>"
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Page)
threading.Thread(target=server.serve_forever, daemon=True).start()
HOST = "192.0.2.10:47989"
NITS = (50, 100, 203, 1000)
DOC = dict(version=1, started=True, language="en", activePane="A", panes=[
               dict(id="A", host=HOST, app="Desktop", name="PC A"),
               dict(id="B", name="Web", target=dict(kind="web", url=f"http://127.0.0.1:{server.server_port}/"))],
           layout=dict(direction="horizontal", sizes=[1, 1], children=[dict(pane="A"), dict(pane="B")]), defaults={"video-fit": "stretch", "hdr": "true"}, presets=[], appearance=dict(fontSize=18, theme="dark"))
STATE = dict(ok=True, selected="A", active="", releasing="", sessions=[
    dict(id="A", generation=1, slot=0, ready=True, finished=False, address=HOST, app="Desktop", appId=1, frames=1, hdr=True, hdrPeak=1000)])
DISPLAY = dict(ok=True, hdr=True, white=80.0, peak=1000.0)
OUTPUT, errors, swaps = [], [], []


def pq(nits):
    y = (nits / 10000) ** 0.1593017578125
    return ((0.8359375 + 18.8515625 * y) / (1 + 18.6875 * y)) ** 78.84375


def picture():
    # Four grey bars, limited range, as packed by the engine.
    words = [round(64 + 876 * pq(n)) | 512 << 10 | 512 << 20 | 3 << 30 for n in NITS]
    row = b"".join(struct.pack("<I", w) * 16 for w in words)
    return QImage(row * 32, 64, 32, 256, QImage.Format_RGBA8888_Premultiplied).copy()


def fake_call(self, obj):
    op = obj["op"]
    if op == "init":
        return dict(ok=True, doc=copy.deepcopy(DOC))
    if op == "state":
        return copy.deepcopy(STATE)
    if op == "display":
        return dict(DISPLAY)
    if op == "hdrOutput":
        OUTPUT.append(obj["on"])
    return dict(ok=True, doc=copy.deepcopy(DOC)) if op in ("apply", "save") else dict(ok=True)


def fake_start(self):
    self.view.sceneGraphInvalidated.connect(lambda: swaps.append(1))
    self.timer.start(50)
    self.poll()
    self.completed.emit("init", json.dumps(self.call(dict(op="init"))))
    self.provider.data["0/1"] = picture()
    self.frame.emit("A", "image://stream/0/1/1pq", 64, 32)
    QTimer.singleShot(200, lambda: guard(self))


def find(obj, test, seen=None):
    seen = set() if seen is None else seen
    if obj in seen:
        return None
    seen.add(obj)
    if test(obj):
        return obj
    for child in list(obj.children()) + (list(obj.childItems()) if hasattr(obj, "childItems") else []):
        hit = find(child, test, seen)
        if hit:
            return hit


def tone_mapped(nits, peak=1000):
    # `tone_map` in engine/src/hdr.rs for grey.
    m, w = nits / 203, peak / 203
    return min(1, m * (1 + m / (w * w)) / (1 + m))


def linear(value):
    v = value / 255
    return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4


def srgb(l):
    return 255 * (l * 12.92 if l <= 0.0031308 else 1.055 * l ** (1 / 2.4) - 0.055)


def near(got, want, what, slack=2):
    print(f"{what}: {got} (expected {want:.0f})", flush=True)
    assert abs(got - want) <= slack, f"{what}: got {got}, expected {want:.1f}"


def bars(bridge):
    shot = bridge.view.grabWindow()
    item = find(bridge.view.rootObject(), lambda o: o.property("pq") is True and o.isVisible() and o.width() > 200)
    assert item, "no packed picture is shown"
    at = [item.mapToScene(QPointF(item.width() * (i + .5) / 4, item.height() * .6)) for i in range(4)]
    dpr = shot.devicePixelRatio() if shot.devicePixelRatio() != 1 else shot.width() / bridge.view.width()
    return shot, [shot.pixelColor(int(p.x() * dpr), int(p.y() * dpr)).green() for p in at]


def web_grey(bridge):
    pane = find(bridge.view.rootObject(), lambda o: o.objectName() == "webPane:B")
    assert pane, "web pane missing"
    shot = bridge.view.grabWindow()
    p = pane.mapToScene(QPointF(pane.width() / 2, pane.height() * .8)) * (shot.width() / bridge.view.width())
    return shot.pixelColor(int(p.x()), int(p.y())).green()


def guard(bridge):
    try:
        checks(bridge)
        print("hdr_checks ok", flush=True)
    except Exception as exc:
        import traceback
        traceback.print_exc()
        errors.append(exc)
    QGuiApplication.exit(0)  # quit() asks the windows first, and a detached one refuses


def checks(bridge):
    view = bridge.view
    workspace = find(view.rootObject(), lambda o: o.objectName() == "workspace")
    workspace.setProperty("page", 1)
    handle = int(view.winId())
    QTest.qWait(2500)
    near(web_grey(bridge), 128, "web page before")
    if VULKAN:
        assert not swaps and OUTPUT == [True], (swaps, OUTPUT)
        for nits, value in zip(NITS, bars(bridge)[1]):
            near(value, srgb(tone_mapped(nits)), f"{nits} nits tone mapped", 3)
        return
    real = hdr.takes_scrgb(view)
    print("this monitor takes scRGB:", real, flush=True)
    if not real:
        assert not swaps and not bridge.hdr.states and OUTPUT == [True], (swaps, bridge.hdr.states, OUTPUT)
        hdr.takes_scrgb = lambda window: True
        if not REFUSED:
            hdr.is_scrgb = lambda window: True
    for _ in range(100):
        QTest.qWait(100)
        if swaps and not bridge.hdr.busy:
            break
    assert swaps, "the graphics were not recreated"
    QTest.qWait(400)
    assert int(view.winId()) == handle and view.isVisible(), "the window handle changed"
    assert view.isPersistentGraphics()
    if REFUSED:
        assert bridge.hdr.refused and not bridge.hdr.states, bridge.hdr.states
        shot, got = bars(bridge)
        for nits, value in zip(NITS, got):
            near(value, srgb(tone_mapped(nits)), f"{nits} nits tone mapped", 3)
        count = len(swaps)
        QTest.qWait(2500)
        assert len(swaps) == count, "a refused window must not be recreated again and again"
        return
    assert OUTPUT == [True], OUTPUT
    # The swap chain is really 8-bit here, so it shows min(1, scRGB) * 255 with SDR white at 80 nits.
    shot, got = bars(bridge)
    near(got[0], 255 * 50 / 80, "50 nits")
    for i in (1, 2, 3):
        near(got[i], 255, f"{NITS[i]} nits, clipped by the 8-bit test target")
    near(web_grey(bridge), 255 * linear(128), "web page after the graphics were recreated")
    # Dialogs live outside the workspace item and need the same conversion.
    dialog = find(workspace, lambda o: o.objectName() == "managementHelp")
    dialog.setProperty("visible", True)
    QTest.qWait(500)
    panel, shot = dialog.property("background"), view.grabWindow()
    p = panel.mapToScene(QPointF(panel.width() / 2, 6)) * (shot.width() / view.width())
    near(shot.pixelColor(int(p.x()), int(p.y())).green(), 255 * linear(panel.property("color").green()), "dialog")
    dialog.setProperty("visible", False)
    QTest.qWait(300)
    DISPLAY.update(white=400.0)
    QTest.qWait(1500)
    assert bars(bridge)[1][0] == got[0], "the PC picture must not follow the SDR brightness of this monitor"
    workspace.setProperty("page", 4)
    QTest.qWait(500)
    bright = view.grabWindow()
    DISPLAY.update(white=80.0)
    QTest.qWait(1500)
    dim = view.grabWindow()
    spots = [(x, y) for x in range(20, dim.width(), 97) for y in range(20, dim.height(), 61)]
    pairs = [(dim.pixelColor(*p).green(), bright.pixelColor(*p).green()) for p in spots]
    pairs = [(a, b) for a, b in pairs if 2 <= a and b < 250]
    assert pairs and all(abs(b - a * 5) <= 4 for a, b in pairs), pairs[:10]
    print("controls follow the SDR brightness", len(pairs), "spots", flush=True)
    # HDR switched off, or the window moved to an SDR monitor: tone mapping is back, the controls look as before.
    workspace.setProperty("page", 1)
    DISPLAY.update(hdr=False)
    QTest.qWait(1500)
    state = bridge.hdr.state(view)
    assert OUTPUT == [True] and state["linear"] and not state["on"] and len(swaps) == 1, (OUTPUT, state)
    near(bars(bridge)[1][0], 255 * tone_mapped(50), "50 nits on an SDR monitor")
    # And on again, without another flash.
    DISPLAY.update(hdr=True)
    QTest.qWait(1500)
    assert bridge.hdr.state(view)["on"] and len(swaps) == 1
    # A pane in its own window gets its own swap chain.
    workspace.metaObject().invokeMethod(workspace, "detachPane", Q_ARG("QVariant", "A"))
    for _ in range(60):
        QTest.qWait(100)
        if len(bridge.hdr.states) == 2:
            break
    assert len(bridge.hdr.states) == 2, bridge.hdr.states
    QTest.qWait(500)
    own = next(w for w in bridge.hdr.windows if w != view)
    assert own.isVisible()
    shot = own.grabWindow()
    near(shot.pixelColor(shot.width() // 8, shot.height() // 2).green(), 255 * 50 / 80, "50 nits in a detached window")
    STATE["sessions"][0]["hdr"] = False
    QTest.qWait(1500)
    assert OUTPUT == [True, False], OUTPUT


M.Bridge.call = fake_call
M.Bridge.start = fake_start
M.Bridge.frames = lambda self: None
M.root = UI
if __name__ == "__main__":
    os.chdir(TMP)
    sys.argv = ["main.py", "--profile", str(TMP / "work.json"), "--identity-dir", str(TMP / "id"), "--offline-start"]
    rc = M.run()
    sys.stdout.flush()
    os.chdir(UI)
    TMP_DIR.cleanup()
    os._exit(1 if errors or rc else 0)
