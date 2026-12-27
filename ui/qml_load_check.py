# SPDX-License-Identifier: GPL-3.0-only
"""Load Shell.qml/Main.qml for real with an isolated temp profile. Usage: python qml_load_check.py UI_DIR SHOT_DIR 2>warnings.txt (warnings = stderr)."""
import os, sys, tempfile, json
from pathlib import Path
tmp = tempfile.mkdtemp(prefix="qmlcheck-")
os.environ.update(LOCALAPPDATA=tmp, APPDATA=tmp, QT_QUICK_BACKEND="software",
                  QML_DISABLE_DISK_CACHE="1", QT_FORCE_STDERR_LOGGING="1")
ui = Path(sys.argv[1]).resolve()
shots = Path(sys.argv[2]); shots.mkdir(exist_ok=True, parents=True)
sys.path.insert(0, str(ui))
addr = "127.0.0.1:42401"
doc = dict(version=1, started=True, language="en", activePane="A",
           panes=[dict(id="A", host=addr, app="Desktop"), dict(id="B", host=addr, app="Desktop")],
           layout={"direction": "horizontal", "sizes": [1, 1], "children": [{"pane": "A"}, {"pane": "B"}]},
           defaults={}, presets=[], appearance={"fontSize": 18, "theme": "dark"},
           registeredHosts={addr: {"name": "Studio"}})
(Path(tmp) / "work.json").write_text(json.dumps(doc))
sys.argv = [str(ui / "main.py"), "--profile", str(Path(tmp) / "work.json"), "--identity-dir", str(Path(tmp) / "id"),
            "--mode", "default", "--offline-start"]
from PySide6.QtCore import qInstallMessageHandler, QTimer, QObject, QCoreApplication, Qt
from PySide6.QtGui import QGuiApplication
msgs = []
def handler(kind, ctx, msg):
    msgs.append((str(kind), msg, f"{ctx.file}:{ctx.line}"))
#qInstallMessageHandler(handler)
import main as M
report = {}
def ws0():
    return QGuiApplication.instance().topLevelWindows()[0].rootObject().findChild(QObject, "workspace")
def probe():
    app = QGuiApplication.instance()
    win = app.topLevelWindows()[0]
    report["title"] = win.title()
    root = win.rootObject() if hasattr(win, "rootObject") else None
    report["root"] = root.objectName() if root else None
    def names():
        return sorted({o.objectName() for o in root.findChildren(QObject) if o.objectName()})
    report["has"] = {n: bool(root.findChild(QObject, n)) for n in ("workspace", "topGrab", "edgeZones", "fileDrop", "menuLayer", "sharePanel")}
    win.grabWindow().save(str(shots / "initial.png"))
    report["stageCellsPre"] = len(ws0().property("stageCells").toVariant() or [])
    ws = root.findChild(QObject, "workspace")
    report["stage"] = ws.property("stage")
    report["cells"] = len(ws.property("cells").toVariant() or [])
    from PySide6.QtCore import QMetaObject, Q_ARG
    ws.setProperty("page", 1)
    def second():
        report["menuKind"] = ws.property("menuKind")
        report["has2"] = {n: bool(root.findChild(QObject, n)) for n in ("sharePanel", "shareStatus")}
        sp = root.findChild(QObject, "sharePanel")
        report["sharePanelVisible"] = sp.property("visible") if sp else None
        report["shareStatus"] = (root.findChild(QObject, "shareStatus").property("text") if root.findChild(QObject, "shareStatus") else None)
        report["grips"] = [n for n in names() if n.startswith("move-")]
        win.grabWindow().save(str(shots / "menu.png"))
        QMetaObject.invokeMethod(ws, "shareDropped", Qt.DirectConnection, Q_ARG("QVariant", []), Q_ARG("QVariant", []))
        report["shareDroppedEmpty"] = "ok"
        report["fileDropEnabled"] = root.findChild(QObject, "fileDrop").property("enabled")
        report["fileDropKeys"] = list(root.findChild(QObject, "fileDrop").property("keys") or [])
        done()
    QTimer.singleShot(1500, lambda: (report.__setitem__("gripsBeforeMenu", [n for n in names() if n.startswith("move-")]), win.grabWindow().save(str(shots / "stage.png")), QMetaObject.invokeMethod(ws, "openMenu", Qt.DirectConnection, Q_ARG("QVariant", "layout")), QTimer.singleShot(1200, second)))
def done():
    report["messages"] = msgs
    (shots / "report.json").write_text(json.dumps(report, ensure_ascii=False, indent=1), encoding="utf8")
    QCoreApplication.quit()
orig = M.Bridge.start
def start(self):
    QTimer.singleShot(4000, probe)
    QTimer.singleShot(30000, done)
    return orig(self)
M.Bridge.start = start
rc = M.run()
print("rc", rc)
print(json.dumps({k: v for k, v in report.items() if k != "messages"}, ensure_ascii=False, indent=1))
print("MESSAGES", len(msgs))
for m in msgs:
    print(m)
