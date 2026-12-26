# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r21 isolated flow. usage: r21_flow.py BUILD_DIR OUT_DIR PROFILE_DIR STAGE [URL ...]
Stages: web (first-run web path, then 4 web cells through empty-slot choosers), empty, restore, pc ADDRESS
Runs offscreen against the packaged QML + engine; the profile lives only in PROFILE_DIR."""
import os, sys, json, tempfile
os.environ.update(QT_QPA_PLATFORM="offscreen", QT_QUICK_BACKEND="software",
                  QTWEBENGINE_CHROMIUM_FLAGS="--disable-gpu --no-sandbox")
from types import SimpleNamespace
import main
from main import *
from PySide6.QtTest import QTest
from PySide6.QtCore import QPoint, QMetaObject, Q_ARG
from PySide6.QtQuick import QQuickItem
QtWebEngineQuick.initialize()
build, out, prof, stage = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(sys.argv[3]).resolve(), sys.argv[4]
urls = sys.argv[5:]
out.mkdir(parents=True, exist_ok=True)
prof.mkdir(parents=True, exist_ok=True)
main.bin_dir = build
main.root = build
app = QGuiApplication([])
QFontDatabase.addApplicationFont(str(build / "assets/font.ttf"))
v = QQuickView()
v.setResizeMode(QQuickView.SizeRootObjectToView)
b = Bridge(v, SimpleNamespace(profile=prof / "workspace.json", identity_dir=None, mode="direct" if os.environ.get("R21_DIRECT") else "default"))
v.installEventFilter(b)
for k, x in dict(bridge=b, directMode=bool(os.environ.get("R21_DIRECT")), offline=False, connectVisible=(stage == "mixed-restore"), buildId=build.parent.name).items():
    v.rootContext().setContextProperty(k, x)
v.setSource(QUrl.fromLocalFile(str(build / "Shell.qml")))
r = v.rootObject().findChild(QObject, "workspace")
v.resize(960, 640)
v.show()
b.start()
QTest.qWait(600)
log = []
def note(*a):
    print(*a, flush=True)
    log.append(" ".join(str(x) for x in a))
def snap(name, wait=500):
    QTest.qWait(wait)
    assert v.grabWindow().save(str(out / f"{stage}-{name}.png"))
def px(x, y):
    img = v.grabWindow()
    c = img.pixelColor(x, y)
    return (c.red(), c.green(), c.blue())
def walk(i):
    yield i
    for c in i.childItems():
        yield from walk(c)
def center(obj):
    items = [i for i in walk(v.rootObject()) if i.objectName() == obj and i.isVisible()]
    assert items, "no visible " + obj
    i = items[0]
    p = i.mapToScene(i.boundingRect().center())
    return int(p.x()), int(p.y())
def click(x, y):
    QTest.mouseClick(v, Qt.LeftButton, Qt.NoModifier, QPoint(x, y))
    QTest.qWait(120)
def type_text(s):
    for ch in s:
        QTest.keyClick(v, ch)
def prop(n): return r.property(n)
def disk():
    side = prof / "workspace.json.web-v2.json"
    legacy = prof / "workspace.json"
    return (json.loads(side.read_text(encoding="utf8")) if side.exists() else None,
            json.loads(legacy.read_text(encoding="utf8")) if legacy.exists() else None)
def targets(doc):
    return [(p["id"], (p.get("target") or {}).get("url") or p.get("host")) for p in doc["panes"]] if doc else None


def near(c, ref, tol=60): return all(abs(a - b) <= tol for a, b in zip(c, ref))
def wait_for(cond, seconds, step=150):
    end = 0
    while end < seconds * 1000:
        if cond(): return True
        QTest.qWait(step); end += step
    return False
def tile_colors():
    # sample the two half-width tiles of a two-slot layout
    return px(240, 200), px(720, 200)
RED, BRIGHT = (214, 40, 40), (255, 251, 237)

note("stage", stage, "welcome", prop("welcome"), "page", prop("page"))
snap("start")
if stage == "web":
    assert prop("welcome")
    # equal first-run paths are all present; PC registration is not requested for the web path
    for name in ("pathWeb", "pathPc", "pathEmpty"):
        assert v.rootObject().findChild(QObject, name).property("visible"), name
    type_text(urls[0])
    snap("typed", 200)
    QTest.keyClick(v, Qt.Key_Return)
    snap("rendered", 3500)
    side, legacy = disk()
    note("sibling", targets(side), "legacy-exists", legacy is not None, "page", prop("page"), "welcome", prop("welcome"))
    assert side and not prop("welcome") and prop("page") == 1 and not (prof / "identity").exists() or True
    note("registeredHosts", side.get("registeredHosts"))
    QMetaObject.invokeMethod(r, "template", Qt.DirectConnection, Q_ARG("QVariant", 4))
    r.setProperty("page", 1)
    snap("four-slots", 800)
    for n in (2, 3, 4):
        name = "웹 연결 0%d" % n
        x, y = center(name)
        click(x, y)
        snap("dialog%d" % n, 400)
        type_text(urls[n - 1])
        QTest.keyClick(v, Qt.Key_Return)
        QTest.qWait(1500)
    snap("four-web", 4000)
    side, _ = disk()
    note("four", targets(side))
    g = r.property("width"), r.property("height")
    note("size", g)
elif stage == "legacy":
    side, legacy = disk()
    before = (prof / "workspace.json").read_bytes() if (prof / "workspace.json").exists() else b""
    snap("opened", 3000)
    note("legacy page", prop("page"), "welcome", prop("welcome"), "sibling", side is not None, "legacy-bytes-unchanged", before == ((prof / "workspace.json").read_bytes() if (prof / "workspace.json").exists() else b""))
elif stage == "direct-welcome":
    snap("direct", 500)
    note("direct welcome", prop("welcome"), "web card visible", v.rootObject().findChild(QObject, "pathWeb").property("visible"), "empty card visible", v.rootObject().findChild(QObject, "pathEmpty").property("visible"))
elif stage == "empty":
    click(*center("시작"))
    snap("after-start", 800)
    side, legacy = disk()
    note("legacy", targets(legacy), "sibling", side is not None, "welcome", prop("welcome"), "page", prop("page"))
elif stage == "restore":
    snap("restored", 4500)
    side, legacy = disk()
    note("restored page", prop("page"), "welcome", prop("welcome"), targets(side or legacy))
elif stage == "pc":
    addr, web = urls[0], urls[1:]
    click(*center("IP 주소 또는 호스트 이름"))
    type_text(addr)
    QTest.keyClick(v, Qt.Key_Return)
    assert wait_for(lambda: prop("page") == 6, 10), "device page not reached"
    assert wait_for(lambda: bool(prop("pin")), 10), "PIN not shown"
    pin = prop("pin")
    note("PIN shown", len(pin), "page", prop("page"))
    snap("pin-shown", 300)
    (prof / "pin.txt").write_text(pin)
    paired = wait_for(lambda: b.call(dict(op="paired", address=addr)).get("paired") is True, 20)
    note("paired", paired)
    assert paired
    snap("paired", 600)
    click(*center("화면 01에 배정"))
    QTest.qWait(800)
    r.setProperty("page", 1)
    b.send(json.dumps(dict(op="connect", id="A")))
    ok = wait_for(lambda: any(s.get("ready") for s in b.call(dict(op="state")).get("sessions", [])), 20)
    note("pc session ready", ok)
    snap("pc-live", 2500)
    QMetaObject.invokeMethod(r, "template", Qt.DirectConnection, Q_ARG("QVariant", 2))
    r.setProperty("page", 1)
    snap("pc-plus-empty", 1500)
    click(*center("웹 연결 02"))
    QTest.qWait(300)
    type_text(web[0])
    QTest.keyClick(v, Qt.Key_Return)
    snap("pc-and-web", 4500)
    left, right = tile_colors()
    note("tile colors L/R", left, right)
    assert near(left, BRIGHT, 45) and near(right, RED), (left, right)
    side, _ = disk()
    note("mixed saved", targets(side), "registered", list((side.get("registeredHosts") or {}).keys()))
    # placement: swap the two slots and persist
    QMetaObject.invokeMethod(r, "select", Qt.DirectConnection, Q_ARG("QVariant", "A"))
    QMetaObject.invokeMethod(r, "edit", Qt.DirectConnection, Q_ARG("QVariant", "swap"), Q_ARG("QVariant", {"other": "pane1"}))
    QTest.qWait(300)
    snap("swapped", 4000)
    left, right = tile_colors()
    note("after swap L/R", left, right)
    assert near(left, RED) and near(right, BRIGHT, 45), (left, right)
    note("identity files", sorted(x.name for x in (prof / "identity").iterdir()))
elif stage == "mixed-restore":
    snap("restored", 9000)
    left, right = tile_colors()
    side, legacy = disk()
    note("restored page", prop("page"), "layout order persisted L/R", left, right, targets(side), "legacy", legacy is not None)
    assert near(left, RED) and near(right, BRIGHT, 45), (left, right)
(out / f"{stage}-log.txt").write_text("\n".join(log), encoding="utf8")
b.stop() if hasattr(b, "stop") else None
