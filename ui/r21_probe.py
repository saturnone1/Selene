# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r21 first-run probe: offscreen Qt, packaged QML+engine from argv[1] build (or dev tree), isolated temp profile."""
import os, sys, tempfile, json
os.environ.update(QT_QPA_PLATFORM="offscreen", QT_QUICK_BACKEND="software")
os.environ.setdefault("QTWEBENGINE_CHROMIUM_FLAGS", "--disable-gpu --no-sandbox")
from types import SimpleNamespace
import main
from main import *
from PySide6.QtTest import QTest
from PySide6.QtCore import QPoint
QtWebEngineQuick.initialize()
build = sys.argv[1] if len(sys.argv) > 1 else ""
out = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(tempfile.mkdtemp(prefix="r21probe-"))
out.mkdir(parents=True, exist_ok=True)
if build:
    main.bin_dir = Path(build)
    main.root = Path(build)
qroot = main.root if build else main.root
app = QGuiApplication([])
QFontDatabase.addApplicationFont(str(qroot / "assets/font.ttf"))
v = QQuickView()
v.setResizeMode(QQuickView.SizeRootObjectToView)
tmp = Path(tempfile.mkdtemp(prefix="r21profile-"))
b = Bridge(v, SimpleNamespace(profile=tmp / "workspace.json", identity_dir=None, mode="default"))
v.installEventFilter(b)
for k, x in dict(bridge=b, directMode=False, offline=False, connectVisible=False, buildId="probe").items():
    v.rootContext().setContextProperty(k, x)
v.setSource(QUrl.fromLocalFile(str(qroot / "Shell.qml")))
r = v.rootObject().findChild(QObject, "workspace")
v.resize(960, 640)
v.show()
b.start()
def snap(name, wait=400):
    QTest.qWait(wait)
    assert v.grabWindow().save(str(out / (name + ".png")))
snap("welcome")
print("welcome", r.property("welcome"), "page", r.property("page"))
print(tmp)
