# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r22 offscreen harness: packaged QML + engine against an isolated profile. Never touches the user desktop or clipboard.
Import from ui/ (needs main.py beside it). boot(build, profile_dir, size=(960,640), mode='default') -> Ctx"""
import os, sys, json, time
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
os.environ.setdefault("QT_QUICK_BACKEND", "software")
os.environ.setdefault("QTWEBENGINE_CHROMIUM_FLAGS", "--disable-gpu --no-sandbox")
from types import SimpleNamespace
from pathlib import Path
import main
from main import *
from PySide6.QtTest import QTest
from PySide6.QtCore import QPoint, QPointF, QMetaObject, Q_ARG, QObject
QtWebEngineQuick.initialize()
_app = QGuiApplication([])


def walk(i):
    yield i
    for c in i.childItems():
        yield from walk(c)


class Ctx:
    def __init__(self, build, prof, size=(960, 640), mode="default", connect=False):
        self.build, self.prof = Path(build).resolve(), Path(prof).resolve()
        self.prof.mkdir(parents=True, exist_ok=True)
        main.bin_dir = self.build
        main.root = self.build
        QFontDatabase.addApplicationFont(str(self.build / "assets/font.ttf"))
        self.v = QQuickView()
        self.v.setResizeMode(QQuickView.SizeRootObjectToView)
        self.b = Bridge(self.v, SimpleNamespace(profile=self.prof / "workspace.json", identity_dir=None, mode=mode))
        self.v.installEventFilter(self.b)
        if not self.b.icon.isNull():
            self.v.setIcon(self.b.icon)
        for k, x in dict(bridge=self.b, directMode=mode == "direct", offline=False, connectVisible=connect, buildId=self.build.parent.name).items():
            self.v.rootContext().setContextProperty(k, x)
        self.v.setSource(QUrl.fromLocalFile(str(self.build / "Shell.qml")))
        errs = [e.toString() for e in self.v.errors()]
        assert self.v.rootObject() and not errs, errs
        self.r = self.v.rootObject().findChild(QObject, "workspace")
        self.v.resize(*size)
        self.v.show()
        self.b.start()
        self.wait(700)

    def wait(self, ms):
        QTest.qWait(ms)

    def wait_for(self, cond, seconds, step=100):
        t = 0
        while t < seconds * 1000:
            if cond():
                return True
            QTest.qWait(step)
            t += step
        return False

    def prop(self, n):
        v = self.r.property(n)
        return v.toVariant() if hasattr(v, 'toVariant') else v

    def call(self, fn, *args):
        qargs = [Q_ARG("QVariant", a) for a in args]
        return QMetaObject.invokeMethod(self.r, fn, Qt.DirectConnection, *qargs)

    def items(self, name=None, visible=True):
        out = [i for i in walk(self.v.rootObject()) if (name is None or i.objectName() == name) and (not visible or i.isVisible())]
        return out

    def snap(self, path, wait=300):
        self.wait(wait)
        img = self.v.grabWindow()
        assert img.save(str(path)), path
        return img

    def img(self):
        return self.v.grabWindow()

    def center(self, name):
        its = self.items(name)
        assert its, "no visible " + name
        p = its[0].mapToScene(its[0].boundingRect().center())
        return int(p.x()), int(p.y())

    def click(self, x, y, button=Qt.LeftButton, wait=150):
        QTest.mouseClick(self.v, button, Qt.NoModifier, QPoint(int(x), int(y)))
        self.wait(wait)

    def move(self, x, y, wait=30):
        QTest.mouseMove(self.v, QPoint(int(x), int(y)))
        self.wait(wait)

    def key(self, k, mods=Qt.NoModifier, wait=150):
        QTest.keyClick(self.v, k, mods)
        self.wait(wait)

    def doc(self):
        return self.prop("doc")

    def paneinfo(self):
        d = self.doc()
        return d

    def cursor(self):
        return self.v.cursor().shape()

    def close(self):
        try:
            self.b.stop()
        except Exception:
            pass


def disk(prof):
    side = Path(prof) / "workspace.json.web-v2.json"
    legacy = Path(prof) / "workspace.json"
    return (json.loads(side.read_text(encoding="utf8")) if side.exists() else None,
            json.loads(legacy.read_text(encoding="utf8")) if legacy.exists() else None)


def px(img, x, y):
    c = img.pixelColor(x, y)
    return (c.red(), c.green(), c.blue())


def near(c, ref, tol=40):
    return all(abs(a - b) <= tol for a, b in zip(c[:3], ref))


COLORS = {1: (214, 40, 40), 2: (42, 157, 58), 3: (29, 78, 216), 4: (242, 194, 0)}
URLS = [f"http://127.0.0.1:{18080 + n}/" for n in range(1, 5)]
