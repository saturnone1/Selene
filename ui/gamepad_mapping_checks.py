# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Off-screen QML check for the gamepad button mapping editor in Settings > Input."""
import copy
import ctypes
import json
import os
from pathlib import Path
import sys
import tempfile

UI = Path(__file__).resolve().parent
TMP_DIR = tempfile.TemporaryDirectory(prefix="selene-padmap-", ignore_cleanup_errors=True)
TMP = Path(TMP_DIR.name)
(TMP / "screen.json").write_text(json.dumps(dict(screens=[dict(name="check", x=0, y=0, width=1600, height=1000,
                                                              logicalDpi=96, logicalBaseDpi=96, dpr=1)])))
os.chdir(TMP)
os.environ.update(
    LOCALAPPDATA=str(TMP),
    APPDATA=str(TMP),
    QT_QPA_PLATFORM="offscreen:configfile=screen.json",
    QT_QUICK_BACKEND="software",
    QTWEBENGINE_CHROMIUM_FLAGS="--headless --disable-gpu",
    QML_DISABLE_DISK_CACHE="1",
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
from PySide6.QtCore import QObject, QTimer
from PySide6.QtGui import QGuiApplication
import main as M

SAMPLE_GUID = "030000004c050000e60c000000006800"
SAMPLE_LINE = (
    f"{SAMPLE_GUID},Virtual DualSense,"
    "a:b1,b:b2,x:b0,y:b3,leftx:a0,lefty:a1,dpup:h0.1,platform:Windows,"
)

DOC = dict(
    version=1,
    started=True,
    language="ko",
    activePane="A",
    panes=[dict(id="A", host="", app="", name="PC")],
    layout=dict(pane="A"),
    defaults={},
    presets=[],
    controllerInput=True,
    appearance=dict(fontSize=18, theme="dark"),
)
STATE = dict(
    ok=True,
    selected="A",
    active="",
    releasing="",
    sessions=[],
    pair=dict(status="idle", address="", error=""),
    hardwareProbe=dict(status="disabled", error=""),
    gamepads=[dict(
        id=42,
        guid=SAMPLE_GUID,
        name="Virtual DualSense",
        kind=2,
        mapped=True,
        mapping=SAMPLE_LINE,
        bindings=dict(a="b1", b="b2", x="b0", y="b3", leftx="a0", lefty="a1", dpup="h0.1"),
        custom=False,
        battery=85,
        slot=None,
    )],
    mappingCapture=dict(status="idle", id=0, control="", token="", error=""),
)


def fake_call(self, obj):
    op = obj["op"]
    if op == "init":
        return dict(ok=True, doc=copy.deepcopy(DOC))
    if op == "state":
        return copy.deepcopy(STATE)
    if op in ("apply", "save"):
        DOC.clear()
        DOC.update(copy.deepcopy(obj["doc"]))
        STATE["gamepads"][0]["custom"] = SAMPLE_GUID in (DOC.get("gamepadMappings") or {})
        return dict(ok=True, doc=copy.deepcopy(DOC))
    if op == "gamepadCaptureStart":
        STATE["mappingCapture"] = dict(status="captured", id=obj["id"], control=obj["control"], token="b9", error="")
        return dict(ok=True, started=True)
    if op == "gamepadCaptureCancel":
        STATE["mappingCapture"] = dict(status="idle", id=0, control="", token="", error="")
        return dict(ok=True, cancelled=True)
    if op == "gamepadMappingFormat":
        guid = obj["guid"].lower()
        name = obj.get("name", "Gamepad")
        pairs = ",".join(f"{k}:{v}" for k, v in sorted(obj["bindings"].items()) if v)
        return dict(ok=True, guid=guid, mapping=f"{guid},{name},{pairs},platform:Windows,")
    if op == "gamepadMappingParse":
        out = {}
        for line in obj["text"].splitlines():
            line = line.strip()
            if line and not line.startswith("#"):
                out[line.split(",")[0].strip().lower()] = line
        return dict(ok=True, mappings=out, count=len(out))
    if op == "gamepadMappingImportFile":
        text = Path(obj["path"]).read_text(encoding="utf8")
        out = {}
        for line in text.splitlines():
            line = line.strip()
            if line and not line.startswith("#"):
                out[line.split(",")[0].strip().lower()] = line
        return dict(ok=True, mappings=out, count=len(out))
    if op == "gamepadMappingExportFile":
        lines = ["# Selene gamepad mappings (SDL format)", *obj["mappings"].values()]
        Path(obj["path"]).write_text("\n".join(lines) + "\n", encoding="utf8")
        return dict(ok=True, count=len(obj["mappings"]))
    return dict(ok=True)


def fake_start(self):
    self.timer.start(50)
    self.poll()
    self.completed.emit("init", json.dumps(self.call(dict(op="init"))))
    QTimer.singleShot(300, lambda: run_checks(self))


def find_by_name(obj, name):
    if obj.objectName() == name:
        return obj
    for child in obj.children():
        hit = find_by_name(child, name)
        if hit is not None:
            return hit
    return None


errors = []


def run_checks(bridge):
    try:
        win = QGuiApplication.topLevelWindows()[0]
        app_root = find_by_name(win.rootObject(), "workspace")
        assert app_root is not None, "workspace not found"
        app_root.setProperty("page", 4)
        QGuiApplication.processEvents()
        dialog = find_by_name(app_root, "gamepadMappingDialog")
        assert dialog is not None, "gamepadMappingDialog not found"

        # 1) Open editor -> selects Virtual DualSense
        dialog.openEditor()
        QGuiApplication.processEvents()
        assert dialog.property("selectedGuid") == SAMPLE_GUID

        # 2) Live capture remaps 'a' -> 'b9'
        dialog.startCapture("a")
        bridge.poll()
        QGuiApplication.processEvents()
        draft = dialog.property("draftBindings").toVariant()
        assert draft["a"] == "b9", f"expected b9, got {draft}"

        # 3) Save per-GUID into doc.gamepadMappings
        dialog.saveMapping()
        QGuiApplication.processEvents()
        saved = DOC.get("gamepadMappings", {})
        assert SAMPLE_GUID in saved and "a:b9" in saved[SAMPLE_GUID], saved

        # 4) Export to .txt file, reset to default, import back from file
        export_path = str(TMP / "pads.txt")
        file_input = find_by_name(dialog.property("contentItem"), "mappingFilePath")
        assert file_input is not None, "file input not found"
        file_input.setProperty("query", export_path)
        dialog.exportToFile()
        QGuiApplication.processEvents()
        assert "a:b9" in Path(export_path).read_text(encoding="utf8")

        dialog.resetMapping()
        QGuiApplication.processEvents()
        assert SAMPLE_GUID not in (DOC.get("gamepadMappings") or {})

        dialog.importFromFile()
        QGuiApplication.processEvents()
        assert SAMPLE_GUID in (DOC.get("gamepadMappings") or {})
        assert "a:b9" in DOC["gamepadMappings"][SAMPLE_GUID]

        dialog.close()
        QGuiApplication.processEvents()
        print("gamepad_mapping_checks ok", flush=True)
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
