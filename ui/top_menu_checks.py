# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Top-edge menu button checks on the real QML: a long hover never opens the menu, a click on the button does.

The "free" part runs without input capture; the "input" part runs while the PC has the input and records what it receives.

Runs off-screen with a temporary profile, a stand-in engine (one ready PC pane) and a local test page (one web pane).
No window appears, and no engine library or remote PC is needed.
Usage: python ui/top_menu_checks.py [--mode window|fullscreen] [--part free|input] [--scale 1.5] [--shots DIR] [--ui DIR]
"""
import argparse
import copy
import ctypes
import http.server
import json
import os
import sys
import tempfile
import threading
import traceback
from pathlib import Path

args = argparse.ArgumentParser()
args.add_argument("--shots", type=Path, help="save captures here")
args.add_argument("--ui", type=Path, default=Path(__file__).resolve().parent, help="folder with the QML to check")
args.add_argument("--mode", choices=("window", "fullscreen"), help="check one window mode only (default: both)")
args.add_argument("--part", choices=("free", "input"), help="check one part only (default: both)")
args.add_argument("--scale", default="1", help="display scale, e.g. 1.5")
args = args.parse_args()
args.ui = args.ui.resolve()
args.shots = args.shots and args.shots.resolve()
temporary = tempfile.TemporaryDirectory(prefix="selene-menu-", ignore_cleanup_errors=True)
tmp = Path(temporary.name)
# The default off-screen display is 800 px wide, narrower than the smallest window. Use a normal size. The path
# must be relative because Qt splits the platform string at colons.
(tmp / "screen.json").write_text(json.dumps(dict(screens=[dict(name="check", x=0, y=0, width=2400, height=1350,
                                                             logicalDpi=96, logicalBaseDpi=96, dpr=1)])))
os.chdir(tmp)
os.environ.update(LOCALAPPDATA=str(tmp), APPDATA=str(tmp), QT_QPA_PLATFORM="offscreen:configfile=screen.json", QT_QUICK_BACKEND="software",
                  QTWEBENGINE_CHROMIUM_FLAGS="--headless --disable-gpu", QML_DISABLE_DISK_CACHE="1",
                  QT_FORCE_STDERR_LOGGING="1", QT_SCALE_FACTOR=args.scale)
sys.path.insert(0, str(Path(__file__).resolve().parent))

import PySide6
import PySide6.QtQuick
# Some Python builds (Microsoft Store) cannot resolve the Qt DLLs that QML plugins need, so load those first.
if sys.platform == "win32":
    for dll in Path(PySide6.__file__).parent.glob("Qt6Q*.dll"):
        try:
            ctypes.WinDLL(str(dll))
        except OSError:
            pass
from PySide6.QtCore import QEvent, QMimeData, QObject, QPoint, QPointF, Qt, QTimer, QUrl
from PySide6.QtGui import QDragEnterEvent, QDragLeaveEvent, QDragMoveEvent, QDropEvent, QGuiApplication, QImage, QKeyEvent
from PySide6.QtTest import QTest
import main as M

PAGE = b"""<!doctype html><title>0</title><body style="margin:0;height:100vh;background:#dfe8f5;font:28px sans-serif">
<p style="margin:0;padding:12px">Web pane test page</p>
<script>let n=0;addEventListener("pointerdown",()=>document.title=String(++n))</script>"""


class Page(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.end_headers()
        self.wfile.write(PAGE)

    def log_message(self, *_):
        pass


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Page)
threading.Thread(target=server.serve_forever, daemon=True).start()
HOST = "192.0.2.10:47989"
DOC = dict(version=1, started=True, language="ko", activePane="A",
           panes=[dict(id="A", host=HOST, app="Desktop", name="PC"),
                  dict(id="B", name="Web", target=dict(kind="web", url=f"http://127.0.0.1:{server.server_port}/"))],
           layout=dict(direction="horizontal", sizes=[1, 1], children=[dict(pane="A"), dict(pane="B")]),
           defaults={}, presets=[], appearance=dict(fontSize=18, theme="dark"), registeredHosts={HOST: dict(name="PC")})
state = dict(ok=True, selected="A", active="", sessions=[dict(id="A", generation=1, slot=0, ready=True, finished=False,
             address=HOST, app="Desktop", appId=1, frames=1)])
calls = []
received = []
shared = []


def call(self, obj):
    op = obj["op"]
    if op == "init":
        return dict(ok=True, doc=copy.deepcopy(DOC))
    if op == "state":
        return copy.deepcopy(state)
    if op in ("activate", "release", "select", "input"):
        calls.append(op)
        if op == "input":
            received.append(obj)
        state["active"] = obj["id"] if op == "activate" else state["active"] if op != "release" else ""
        if op == "select":
            state["selected"] = obj["id"]
    if op == "apply":
        return dict(ok=True, doc=obj["doc"])
    return dict(ok=True)


def start(self):
    self.timer.start(100)
    self.poll()
    self.completed.emit("init", json.dumps(self.call(dict(op="init"))))
    image = QImage(1280, 720, QImage.Format_RGB32)
    image.fill(0x31506b)
    self.provider.data["0/1"] = image
    QTimer.singleShot(300, lambda: self.frame.emit("A", "image://stream/0/1/1", 1280, 720))
    QTimer.singleShot(3000, lambda: finish(self))


M.Bridge.call = call
M.Bridge.start = start
M.Bridge.frames = lambda self: None
M.root = args.ui
failures = []


def check(name, ok, detail=""):
    print("ok  " if ok else "FAIL", name, "" if ok else detail, flush=True)
    if not ok:
        failures.append(name)


def finish(bridge):
    try:
        scenario(bridge)
    except Exception:
        traceback.print_exc()
        failures.append("exception")
    QGuiApplication.exit(0)


def scenario(bridge):
    win = bridge.view
    root = win.rootObject()
    find = lambda name: root.findChild(QObject, name)
    ws, grab = find("workspace"), find("topGrab")
    bridge.sharing.command = lambda obj, sessions: shared.append(obj) or dict(ok=True)
    menu = lambda: ws.property("menuKind")
    shown = lambda: grab.property("hot")
    touch = QTest.createTouchDevice()

    def move(x, y, wait=0):
        QTest.mouseMove(win, QPoint(int(x), int(y)))
        QTest.qWait(wait)

    def click(x, y, wait=300):
        move(x, y, 30)
        QTest.mouseClick(win, Qt.LeftButton, Qt.NoModifier, QPoint(int(x), int(y)))
        QTest.qWait(wait)

    def tap(x, y, wait=300):
        p = QPoint(int(x), int(y))
        QTest.touchEvent(win, touch).press(0, p, win).commit()
        QTest.qWait(40)
        QTest.touchEvent(win, touch).release(0, p, win).commit()
        QTest.qWait(wait)

    def shot(name):
        if args.shots:
            args.shots.mkdir(parents=True, exist_ok=True)
            win.grabWindow().save(str(args.shots / f"{name}.png"))

    def web_clicks():
        # The page counts the presses it receives in its title.
        stack = [root]
        while stack:
            item = stack.pop()
            stack.extend(item.childItems())
            if item.objectName() == "webPane:B":
                views = [i for i in item.childItems()[0].childItems() if i.metaObject().indexOfProperty("loadState") >= 0]
                return int(views[0].property("title") or 0)
        raise AssertionError("web pane missing")

    def run(mode):
        full = mode == "fullscreen"
        w = win.width()
        middle = w / 2
        pc, web = w * .2, w * .8
        away = win.height() / 2
        check(f"{mode}: split page is shown", ws.property("stage") is True)
        move(pc, away, 700)
        check(f"{mode}: button hidden at first", not shown())
        shot(f"{mode}-1-hidden")
        for pane, x in (("PC pane", pc), ("web pane", web), ("button", middle)):
            move(pc, away, 700)
            move(x, 3)
            seen, opened = [], False
            for i in range(25):
                move(x + i % 2, 3 + i % 3, 100)
                seen.append(shown())
                opened = opened or menu() != ""
            check(f"{mode}: 2.5 s at the top of the {pane} shows the button", all(seen[2:]), seen)
            check(f"{mode}: 2.5 s at the top of the {pane} does not open the menu", not opened)
            if opened:
                ws.closeMenu(True)
            if pane == "button":
                shot(f"{mode}-2-revealed")
        move(middle, 25, 600)
        check(f"{mode}: button stays while the pointer is on its lower edge", shown())
        move(pc, away, 700)
        check(f"{mode}: button hides after the pointer leaves", not shown())
        shot(f"{mode}-3-hidden-again")

        # Gamepad-only capture leaves the local pointer free, so the button must still come.
        state["backgroundController"] = "A"
        move(pc, away, 500)
        for pane, x in (("PC pane", pc), ("web pane", web)):
            move(x, 3, 100)
            seen = []
            for i in range(15):
                move(x + i % 2, 3 + i % 3, 100)
                seen.append(shown())
            check(f"{mode}: gamepad-only, 1.5 s at the top of the {pane} shows the button", all(seen[8:]), seen)
            if pane == "web pane":
                click(middle, 12, 500)
                check(f"{mode}: gamepad-only, click on the button opens the menu", menu() == "layout", menu())
                ws.closeMenu(True)
            move(pc, away, 700)
        # The release banner sits below the button's hot zone, so hovering the top centre still reveals it,
        # and it stays under an open menu.
        banner = find("releaseBanner")
        move(middle, 15, 700)
        check(f"{mode}: gamepad-only, top centre at y=15 shows the button", shown() and banner.property("y") >= 36,
              (shown(), banner.property("y")))
        ws.openMenu("layout")
        QTest.qWait(300)
        check(f"{mode}: gamepad-only, the release banner stays below an open menu",
              banner.property("z") < find("menuLayer").property("z"), (banner.property("z"), find("menuLayer").property("z")))
        ws.closeMenu(True)
        move(pc, away, 700)
        state["backgroundController"] = ""
        move(pc, away, 500)

        before = web_clicks()
        click(web, 5)
        check(f"{mode}: click at the top edge reaches the web page", web_clicks() == before + 1 and menu() == "",
              (before, web_clicks(), menu()))
        calls.clear()
        click(pc, 5, 700)
        check(f"{mode}: click at the top edge starts input on the PC", "activate" in calls and menu() == "", (calls, menu()))
        move(middle, 3, 1000)
        QTest.keyClick(win, Qt.Key_Escape)
        move(pc, away, 700)

        move(middle, 3, 400)
        click(middle, 12, 500)
        check(f"{mode}: click on the button opens the menu", menu() == "layout", menu())
        shot(f"{mode}-4-menu")
        move(pc, away, 1200)
        check(f"{mode}: menu stays open until it is dismissed", menu() == "layout")
        QTest.keyClick(win, Qt.Key_Escape)
        QTest.qWait(500)
        check(f"{mode}: Esc closes the menu", menu() == "")
        QTest.keyClick(win, Qt.Key_Space, Qt.ControlModifier | Qt.AltModifier)
        QTest.qWait(300)
        check(f"{mode}: Ctrl+Alt+Space opens the menu", menu() == "layout")
        move(middle, 3, 100)
        click(20, win.height() - 20, 100)
        move(middle, 3, 1500)
        check(f"{mode}: closing the menu and resting at the top does not reopen it", menu() == "" and shown())
        move(pc, away, 700)

        tap(pc, 5)
        check(f"{mode}: touch at the top edge shows the button only", shown() and menu() == "", (shown(), menu()))
        tap(middle, 12, 500)
        check(f"{mode}: touch on the button opens the menu", menu() == "layout", menu())
        ws.closeMenu(True)
        QTest.qWait(700)
        tap(pc, 5, 3600)
        check(f"{mode}: button leaves by itself after touch", not shown() and menu() == "")

        mime = QMimeData()
        mime.setUrls([QUrl.fromLocalFile(str(tmp / "sample.txt"))])
        shared.clear()
        send = QGuiApplication.sendEvent
        none = (Qt.CopyAction, mime, Qt.LeftButton, Qt.NoModifier)
        send(win, QDragEnterEvent(QPoint(int(middle), 300), *none))
        send(win, QDragMoveEvent(QPoint(int(middle), 12), *none))
        QTest.qWait(1200)
        check(f"{mode}: file drag at the top edge offers all connected panes",
              ws.property("dropCell") == "*" and menu() == "", (ws.property("dropCell"), menu()))
        shot(f"{mode}-5-file-drag")
        send(win, QDropEvent(QPointF(middle, 12), *none))
        QTest.qWait(200)
        check(f"{mode}: file drop at the top edge sends to the connected PC",
              [[t["id"] for t in s["targets"]] for s in shared] == [["A"]] and menu() == "", shared)
        check(f"{mode}: window is {'full screen' if full else 'not full screen'}",
              (win.visibility() == M.QQuickView.FullScreen) == full)

    def key(qt_key, native, hold=0):
        """A key with its Windows code. The PC only receives keys that carry one."""
        for kind in (QEvent.KeyPress, QEvent.KeyRelease):
            QGuiApplication.sendEvent(win, QKeyEvent(kind, qt_key, Qt.NoModifier, 0, native, 0))
            QTest.qWait(hold if kind == QEvent.KeyPress else 0)

    def pump(x, y, seconds):
        """Rest at a point with tiny movements, as a hand does. Returns whether the menu opened."""
        opened = False
        for i in range(int(seconds * 10)):
            move(x + i % 2, y, 100)
            opened = opened or menu() != ""
        return opened

    def pressed():
        """Buttons and keys the PC still holds."""
        held = set()
        for e in received:
            if e["kind"] in ("button", "key"):
                (held.add if e["down"] else held.discard)((e["kind"], e["code"]))
        return held

    def buttons():
        return [(e["code"], e["down"]) for e in received if e["kind"] == "button"]

    def video(width, height):
        image = QImage(width, height, QImage.Format_RGB32)
        image.fill(0x31506b)
        bridge.provider.data["0/1"] = image
        bridge.frame.emit("A", f"image://stream/0/1/{width}", width, height)
        QTest.qWait(150)

    def capture():
        click(pc_x(), win.height() / 2, 500)
        assert state["active"] == "A", "input did not start"
        received.clear()
        calls.clear()

    def zoom():
        return root.property("zoom")

    def pc_x():
        return win.width() * .2

    def captured(mode, layout):
        name = f"{mode}, {layout}, input active"
        w, away = win.width(), win.height() / 2
        middle, pc = w / 2, pc_x()
        move(pc, away, 700)
        capture()
        check(f"{name}: button hidden at first", not shown())
        move(pc, 2, 150)
        move(pc, away, 500)
        check(f"{name}: passing the edge does not show the button", not shown())
        move(pc, 12 * zoom(), 900)
        check(f"{name}: resting on a remote title bar does not show the button", not shown())
        opened = pump(pc, 2, 1.2)
        check(f"{name}: a short rest at the edge shows the button", shown())
        opened = pump(middle, 2, 2) or opened
        check(f"{name}: hovering never opens the menu", shown() and not opened and state["active"] == "A")
        shot(f"{mode}-{layout}-6-input-revealed")
        received.clear()
        key(Qt.Key_A, 65)
        check(f"{name}: keys reach the PC", [(e["code"], e["down"]) for e in received] == [(65, True), (65, False)], received)
        received.clear()
        QGuiApplication.sendEvent(win, QKeyEvent(QEvent.KeyPress, Qt.Key_W, Qt.NoModifier, 0, 87, 0))
        click(middle, 12 * zoom(), 500)
        held = [e for e in received if e["kind"] == "key"]
        check(f"{name}: click on the button opens the menu and releases the input",
              menu() == "layout" and state["active"] == "" and "release" in calls, (menu(), state["active"], calls))
        check(f"{name}: that click does not reach the PC", not buttons() and len(held) == 1, received)
        QGuiApplication.sendEvent(win, QKeyEvent(QEvent.KeyRelease, Qt.Key_W, Qt.NoModifier, 0, 87, 0))
        received.clear()  # the engine lets go of W itself when the input is released
        key(Qt.Key_Escape, 27, 400)
        QTest.qWait(200)
        check(f"{name}: Esc closes the menu and the PC has the input again", menu() == "" and state["active"] == "A",
              (menu(), state["active"]))
        check(f"{name}: no key or button is left on the PC", not pressed() and not buttons()
              and not [e for e in received if e["kind"] == "key"], received)
        move(pc, away, 700)
        check(f"{name}: button hides again", not shown())
        pump(pc, 2, 1)
        click(middle, 12 * zoom(), 400)
        received.clear()
        key(Qt.Key_Return, 13, 400)
        QTest.qWait(200)
        check(f"{name}: a slow Enter on the close button resumes the input and is not forwarded",
              menu() == "" and state["active"] == "A" and not [e for e in received if e["kind"] == "key"],
              (menu(), state["active"], received))
        move(pc, away, 700)

        pump(pc, 2, 1)
        click(middle, 12 * zoom(), 400)
        received.clear()
        QTest.mousePress(win, Qt.LeftButton, Qt.NoModifier, QPoint(20, win.height() - 20))
        QTest.qWait(400)
        QTest.mouseRelease(win, Qt.LeftButton, Qt.NoModifier, QPoint(20, win.height() - 20))
        QTest.qWait(200)
        check(f"{name}: a slow click outside closes the menu, resumes the input and is not forwarded",
              menu() == "" and state["active"] == "A" and not buttons(), (menu(), state["active"], buttons()))
        QTest.keyClick(win, Qt.Key_Space, Qt.ControlModifier | Qt.AltModifier)
        QTest.qWait(300)
        opened = menu()
        QTest.keyClick(win, Qt.Key_Space, Qt.ControlModifier | Qt.AltModifier)
        QTest.qWait(400)
        check(f"{name}: Ctrl+Alt+Space opens the menu and a second press resumes the input",
              opened == "layout" and menu() == "" and state["active"] == "A" and not pressed(), (opened, state["active"]))

    def edge_clicks(mode):
        """Needs video that reaches the top edge."""
        name = f"{mode}, input active"
        away, pc, z = win.height() / 2, pc_x(), zoom()
        beside = grab.mapToScene(QPointF(0, 0)).x() - 6
        move(pc, away, 700)
        received.clear()
        click(pc, 1, 100)
        check(f"{name}: a click at the very top reaches the PC", buttons() == [(1, True), (1, False)], received)
        check(f"{name}: the button stays away after a click there", not pump(pc, 1, 1.2) and not shown())
        move(pc, away, 700)
        pump(pc, 2, 1)
        received.clear()
        up = shown()
        click(beside, 12 * z, 100)
        check(f"{name}: a click just beside the button reaches the PC",
              up and buttons() == [(1, True), (1, False)] and menu() == "", (up, received))
        QTest.qWait(500)
        check(f"{name}: and the button gives way", not shown())
        move(pc, away, 700)
        received.clear()
        QTest.mousePress(win, Qt.LeftButton, Qt.NoModifier, QPoint(int(pc), int(away)))
        for i in range(10):
            QTest.mouseMove(win, QPoint(int(pc) + i % 2, 2))
            QTest.qWait(100)
        up = shown()
        QTest.mouseRelease(win, Qt.LeftButton, Qt.NoModifier, QPoint(int(pc), 2))
        check(f"{name}: dragging a remote window to the top does not show the button",
              not up and not shown() and buttons() == [(1, True), (1, False)], (up, received))
        move(pc, away, 700)

    def relative(mode):
        name = f"{mode}, relative mouse"
        state["rawMouse"] = True
        QTest.qWait(300)
        opened = pump(win.width() / 2, 2, 1.2)
        check(f"{name}: the edge does nothing", not opened and not shown() and not grab.isVisible())
        QTest.keyClick(win, Qt.Key_Space, Qt.ControlModifier | Qt.AltModifier)
        QTest.qWait(300)
        check(f"{name}: Ctrl+Alt+Space opens the menu", menu() == "layout" and state["active"] == "")
        QTest.keyClick(win, Qt.Key_Escape)
        QTest.qWait(400)
        check(f"{name}: Esc resumes the input", menu() == "" and state["active"] == "A")
        state["rawMouse"] = False
        QTest.qWait(300)

    def with_input(mode):
        video(1280, 720)
        captured(mode, "letterboxed")
        video(int(win.width() / 2), win.height())
        edge_clicks(mode)
        relative(mode)
        QTest.keyClick(win, Qt.Key_Escape)
        if mode == "fullscreen":
            bridge.textScaleChanged.emit(1.25)
            QTest.qWait(300)
            captured(mode, "large text")
            QTest.keyClick(win, Qt.Key_Escape)
            bridge.textScaleChanged.emit(1.0)

    def parts(mode):
        if args.part != "input":
            run(mode)
        if args.part != "free":
            with_input(mode)

    (tmp / "sample.txt").write_text("sample")
    tables = json.loads((args.ui / "assets/en.json").read_text(encoding="utf8"))
    hint = find("controlsHint")
    check("start screen hint names the button and has an English text",
          "메뉴 열기" in hint.property("text") and "Menu button" in tables.get(hint.property("text"), ""))
    if args.mode != "fullscreen":
        parts("window")
    if args.mode != "window":
        QTest.keyClick(win, Qt.Key_F11)
        QTest.qWait(800)
        parts("fullscreen")


sys.argv = ["main.py", "--profile", str(tmp / "work.json"), "--identity-dir", str(tmp / "id"), "--offline-start"]
rc = M.run()
print("FAILED: " + ", ".join(failures) if failures or rc else "all passed", flush=True)
# Skip interpreter teardown: Qt WebEngine may complain about the order in which its profile is destroyed.
sys.stdout.flush()
os.chdir(Path(M.__file__).parent)
temporary.cleanup()
os._exit(1 if failures or rc else 0)
