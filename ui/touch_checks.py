# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Off-screen Qt Quick multi-touch check: coordinates under scaling/letterbox/split panes,
and touch usability of Selene's top-edge menu button while streaming.
"""
import copy
import ctypes
import json
import os
from pathlib import Path
import sys
import tempfile

UI = Path(__file__).resolve().parent
TMP_DIR = tempfile.TemporaryDirectory(prefix="selene-touch-", ignore_cleanup_errors=True)
TMP = Path(TMP_DIR.name)
(TMP / "screen.json").write_text(json.dumps(dict(screens=[dict(name="check", x=0, y=0, width=1800, height=1200,
                                                              logicalDpi=144, logicalBaseDpi=96, dpr=1.5)])))
os.chdir(TMP)
os.environ.update(
    LOCALAPPDATA=str(TMP),
    APPDATA=str(TMP),
    QT_QPA_PLATFORM="offscreen:configfile=screen.json",
    QT_QUICK_BACKEND="software",
    QTWEBENGINE_CHROMIUM_FLAGS="--headless --disable-gpu",
    QML_DISABLE_DISK_CACHE="1",
    QT_SCALE_FACTOR="1.5",
)
sys.path.insert(0, str(UI))

import PySide6
import PySide6.QtQuick
if sys.platform == "win32":
    for dll in Path(PySide6.__file__).parent.glob("Qt6Q*.dll"):
        try:
            ctypes.WinDLL(str(dll))
        except OSError:
            pass
from PySide6.QtCore import QPoint, QTimer
from PySide6.QtGui import QGuiApplication, QImage
from PySide6.QtTest import QTest
import main as M

HOST_A = "192.0.2.10:47989"
HOST_B = "192.0.2.11:47989"
DOC = dict(
    version=1,
    started=True,
    language="ko",
    activePane="A",
    touchTrackpad=False,
    panes=[
        dict(id="A", host=HOST_A, app="Desktop", name="PC A"),
        dict(id="B", host=HOST_B, app="Desktop", name="PC B"),
    ],
    layout=dict(direction="horizontal", sizes=[1, 1], children=[dict(pane="A"), dict(pane="B")]),
    defaults={"video-fit": "contain"},
    presets=[],
    appearance=dict(fontSize=18, theme="dark"),
)
STATE = dict(
    ok=True,
    selected="A",
    active="A",
    releasing="",
    sessions=[
        dict(id="A", generation=1, slot=0, ready=True, finished=False, address=HOST_A, app="Desktop", appId=1, frames=1, touchSupported=True),
        dict(id="B", generation=1, slot=1, ready=True, finished=False, address=HOST_B, app="Desktop", appId=1, frames=1, touchSupported=False),
    ],
)
RECEIVED = []
RELEASED = []


def fake_call(self, obj):
    op = obj["op"]
    if op == "init":
        return dict(ok=True, doc=copy.deepcopy(DOC))
    if op == "state":
        return copy.deepcopy(STATE)
    if op == "input":
        RECEIVED.append(obj)
        return dict(ok=True)
    if op == "release":
        RELEASED.append(STATE["active"])
        STATE["active"] = ""
        return dict(ok=True)
    if op == "activate":
        STATE["active"] = obj["id"]
        return dict(ok=True)
    if op == "select":
        STATE["selected"] = obj["id"]
        return dict(ok=True)
    if op in ("apply", "save"):
        DOC.clear()
        DOC.update(copy.deepcopy(obj["doc"]))
        return dict(ok=True, doc=copy.deepcopy(DOC))
    return dict(ok=True)


def fake_start(self):
    self.timer.start(50)
    self.poll()
    self.completed.emit("init", json.dumps(self.call(dict(op="init"))))
    # 21:9 picture inside a half-width split pane guarantees clear vertical letterboxing.
    image = QImage(1920, 800, QImage.Format_RGB32)
    image.fill(0x223344)
    self.provider.data["0/1"] = image
    self.provider.data["1/1"] = image
    QTimer.singleShot(150, lambda: (
        self.frame.emit("A", "image://stream/0/1/1", 1920, 800),
        self.frame.emit("B", "image://stream/1/1/1", 1920, 800),
    ))
    QTimer.singleShot(500, lambda: run_checks(self))


def find_all(obj, name, out, seen=None):
    if seen is None:
        seen = []
    if obj in seen:
        return
    seen.append(obj)
    if obj.objectName() == name:
        out.append(obj)
    kids = list(obj.children())
    if hasattr(obj, "childItems"):
        kids.extend(obj.childItems())
    for child in kids:
        find_all(child, name, out, seen)


errors = []


def run_checks(bridge):
    try:
        win = QGuiApplication.topLevelWindows()[0]
        root = win.rootObject()
        ws = []
        find_all(root, "workspace", ws)
        ws = ws[0]
        ws.setProperty("page", 1)  # Split view
        STATE["active"] = "A"
        bridge.poll()
        QTest.qWait(200)

        areas = []
        find_all(ws, "videoTouchArea", areas)
        active_area = next((a for a in areas if a.isVisible() and a.property("enabled") and a.property("width") > 0 and a.property("height") > 0), None)
        assert active_area is not None, "Active split-pane videoTouchArea not found"

        # Verify letterboxing: 16:9 image inside a tall split pane has y > 0
        assert active_area.property("y") > 10, f"Expected letterboxed video area, got y={active_area.property('y')}"

        # Map the center (0.5, 0.5) and quarter (0.25, 0.75) of the letterboxed video into window coords
        w = active_area.property("width")
        h = active_area.property("height")
        origin = active_area.mapToScene(PySide6.QtCore.QPointF(0, 0))
        p1 = QPoint(round(origin.x() + w * 0.25), round(origin.y() + h * 0.75))
        p2 = QPoint(round(origin.x() + w * 0.75), round(origin.y() + h * 0.25))

        touch = QTest.createTouchDevice()
        RECEIVED.clear()
        QTest.touchEvent(win, touch).press(0, p1, win).press(1, p2, win).commit()
        QTest.qWait(50)
        QTest.touchEvent(win, touch).release(0, p1, win).release(1, p2, win).commit()
        QTest.qWait(50)

        begins = [e for e in RECEIVED if e.get("kind") == "touch" and e.get("phase") == "begin"]
        ends = [e for e in RECEIVED if e.get("kind") == "touch" and e.get("phase") == "end"]
        assert len(begins) == 2 and len(ends) == 2, f"Expected 2 multi-touch points, got {RECEIVED}"
        xs = sorted(round(e["nx"], 2) for e in begins)
        ys = sorted(round(e["ny"], 2) for e in begins)
        assert abs(xs[0] - 0.25) < 0.04 and abs(xs[1] - 0.75) < 0.04, f"Bad scaled/letterboxed nx: {xs}"
        assert abs(ys[0] - 0.25) < 0.04 and abs(ys[1] - 0.75) < 0.04, f"Bad scaled/letterboxed ny: {ys}"

        # Tap Selene's top edge while remote PC is active -> reveals top-edge menu button, does not touch PC
        RECEIVED.clear()
        top_edge = []
        find_all(ws, "topEdge", top_edge)
        top_edge = top_edge[0]
        # The off-screen platform leaves its synthetic pointer at (0, 0), which can
        # pre-show the hover affordance.  Start this check from the state a user sees
        # after the pointer has left the edge.
        top_edge.setProperty("shown", False)
        QTest.qWait(30)
        top_grab = []
        find_all(ws, "topGrab", top_grab)
        top_grab = top_grab[0]
        edge_pt = QPoint(120, 6)
        QTest.touchEvent(win, touch).press(0, edge_pt, win).commit()
        QTest.qWait(30)
        QTest.touchEvent(win, touch).release(0, edge_pt, win).commit()
        QTest.qWait(250)
        assert top_edge.property("shown") is True, "Top edge menu button did not appear on touch during active input"
        assert not [e for e in RECEIVED if e.get("kind") == "touch"], "Top edge tap leaked to remote PC"

        # Tap the revealed menu button by touch -> opens Selene's layout menu and releases PC input
        btn_pt = QPoint(win.width() // 2, 12)
        QTest.touchEvent(win, touch).press(0, btn_pt, win).commit()
        QTest.qWait(30)
        QTest.touchEvent(win, touch).release(0, btn_pt, win).commit()
        QTest.qWait(300)
        assert ws.property("menuKind") == "layout", f"Expected menuKind='layout', got {ws.property('menuKind')}"
        assert "A" in RELEASED, "Opening menu by touch must release active remote input"

        print("touch_checks ok", flush=True)
    except Exception as exc:
        errors.append(exc)
        import traceback
        traceback.print_exc()
    finally:
        QGuiApplication.quit()


M.Bridge.call = fake_call
M.Bridge.start = fake_start
M.Bridge.frames = lambda self: None
M.root = UI

if __name__ == "__main__":
    sys.argv = ["main.py", "--profile", str(TMP / "work.json"), "--identity-dir", str(TMP / "id"), "--offline-start"]
    rc = M.run()
    sys.stdout.flush()
    os.chdir(UI)
    TMP_DIR.cleanup()
    os._exit(1 if errors or rc else 0)
