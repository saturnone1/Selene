# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Check that a portable copy keeps everything in its folder. Off-screen, no network.

    python ui/portable_checks.py RUNTIME_DIR    from source, with the engine library in RUNTIME_DIR
    python ui/portable_checks.py --zip FILE     the packaged Windows archive
"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
import zipfile

UI = Path(__file__).resolve().parent
HIDDEN = dict(creationflags=0x08000000) if sys.platform == "win32" else {}
# Runs main.py as if it were the program in FOLDER. TOUR also opens and closes the notice.
SOURCE = r"""
import json, os, sys
from pathlib import Path
ui, runtime, folder, mode = sys.argv[1:5]
del sys.argv[1:5]
sys.path.insert(0, ui)
if sys.platform == "win32":
    import ctypes, PySide6, PySide6.QtQuick
    for dll in Path(PySide6.__file__).parent.glob("Qt6Q*.dll"):
        try:
            ctypes.WinDLL(str(dll))
        except OSError:
            pass
import main
from PySide6.QtCore import QObject, QTimer
main.bin_dir = Path(runtime)
main.portable.program_folder = lambda: Path(folder)
start = main.Bridge.start
def failed(*error):
    sys.__excepthook__(*error)
    os._exit(3)
sys.excepthook = failed
def begin(bridge):
    docs = []
    bridge.completed.connect(lambda op, raw: op == "init" and docs.append(json.loads(raw)["doc"]))
    start(bridge)
    window = bridge.view.rootObject()
    dialog = window.findChild(QObject, "portableDialog")
    texts = lambda: [t for i in dialog.property("contentItem").childItems() if (t := i.property("text"))]
    def look():
        size = (dialog.property("height"), dialog.property("contentItem").property("implicitHeight"))
        print(json.dumps(dict(open=dialog.property("opened"), portable=bridge.portable, texts=texts(), size=size)), flush=True)
        if mode == "close":
            dialog.metaObject().invokeMethod(dialog, "close")
        # Nobody listens there, but the attempt needs the client key. Saving writes the workspace.
        for request in (dict(op="save", doc=docs[0]), dict(op="pair", address="127.0.0.1:9")):
            reply = bridge.call(request)
            assert reply["ok"], reply
        wait()
    def wait():
        if bridge.call(dict(op="state"))["pair"]["status"] == "pending":
            QTimer.singleShot(50, wait)
        else:
            main.QGuiApplication.exit(0)
    QTimer.singleShot(1200, look)
main.Bridge.start = begin
sys.exit(main.run())
"""


def environment(home):
    home.mkdir(exist_ok=True)
    return dict(os.environ, LOCALAPPDATA=str(home), APPDATA=str(home), XDG_DATA_HOME=str(home), HOME=str(home),
                QT_QPA_PLATFORM="offscreen", QT_QUICK_BACKEND="software", QT_FORCE_STDERR_LOGGING="1",
                QTWEBENGINE_CHROMIUM_FLAGS="--headless --disable-gpu", PYTHONUTF8="1", PYTHONDONTWRITEBYTECODE="1")


def files(folder):
    return sorted(p.relative_to(folder).as_posix() for p in folder.rglob("*") if p.is_file())


def key(data):
    return (data / "identity/identity.pem").read_bytes()


def source(runtime, tmp):
    folder, home = tmp / "Stick", tmp / "home"
    folder.mkdir()

    def run(folder, mode):
        done = subprocess.run([sys.executable, "-B", "-c", SOURCE, str(UI), runtime, str(folder), mode],
                              env=environment(home), capture_output=True, text=True, encoding="utf8", timeout=25, **HIDDEN)
        lines = [x for x in done.stdout.splitlines() if x.startswith("{")]
        assert done.returncode == 0 and lines, (done.returncode, done.stdout, done.stderr)
        return json.loads(lines[0])

    # Without the marker nothing changes: the user's own data folder is used and no notice appears.
    seen = run(folder, "leave")
    assert not seen["open"] and seen["portable"] == "" and files(folder) == [], (seen, files(folder))
    usual = files(home)
    assert any(f.startswith("Moonlight151/identity/") for f in usual), usual
    if sys.platform == "win32":
        assert "Moonlight151/identity/identity.dpapi" in usual and not any(f.endswith(".pem") for f in usual), usual
    print("normal copy ok", flush=True)

    shutil.rmtree(home)
    (folder / "portable.dat").touch()
    seen = run(folder, "close")
    data = folder / "data"
    assert seen["open"] and seen["portable"] == str(data) and len(seen["texts"]) == 5, seen
    assert seen["size"][0] >= seen["size"][1], ("the text does not fit", seen["size"])
    assert b"PRIVATE KEY" in key(data) and (data / "notice-shown").is_file(), files(folder)
    assert not [f for f in files(home) if "Moonlight151" in f], files(home)
    print("portable copy ok", flush=True)

    # Moved to another place, it is the same client, and the notice does not come back.
    first = key(data)
    moved = tmp / "Other place"
    folder.rename(moved)
    seen = run(moved, "leave")
    assert not seen["open"] and key(moved / "data") == first, seen
    print("moved copy ok", flush=True)


def package(archive, tmp):
    with zipfile.ZipFile(archive) as z:
        z.extractall(tmp)
    app, home = tmp / "Selene", tmp / "home"
    assert (app / "portable.dat").is_file() and (app / "PORTABLE.txt").is_file() and not (app / "data").exists()
    process = subprocess.Popen([str(app / "Selene.exe")], env=environment(home), cwd=tmp)
    try:
        end = time.monotonic() + 60
        while not (app / "data").is_dir():
            assert process.poll() is None, f"Selene ended with {process.returncode}"
            assert time.monotonic() < end, "no data folder"
            time.sleep(.2)
        time.sleep(3)
        assert process.poll() is None, f"Selene ended with {process.returncode}"
    finally:
        process.kill()
        process.wait()

    def command(*words):
        done = subprocess.run(["cmd", "/c", str(app / "Selene-cli.cmd"), *words], env=environment(home), cwd=tmp,
                              capture_output=True, text=True, encoding="utf8", errors="replace", timeout=60)
        return done.returncode, done.stdout + done.stderr

    # Nobody listens there. The exit code and the text must come back through Selene-cli.cmd.
    code, text = command("list", "127.0.0.1:9")
    assert code == 1 and "not paired" in text, (code, text)
    code, text = command("pair", "127.0.0.1:9", "--pin", "1234")
    assert code == 1 and "1234" in text and "Pairing failed" in text, (code, text)
    code, text = command("nonsense")
    assert code == 2 and "invalid choice" in text, (code, text)
    assert b"PRIVATE KEY" in key(app / "data")
    assert not [f for f in files(home) if "Moonlight151" in f], files(home)
    print("data:", files(app / "data"))
    print("outside the folder:", files(home))


with tempfile.TemporaryDirectory(prefix="selene-portable-", ignore_cleanup_errors=True) as name:
    if sys.argv[1] == "--zip":
        package(Path(sys.argv[2]).resolve(), Path(name))
    else:
        source(str(Path(sys.argv[1]).resolve()), Path(name))
print("portable_checks ok")
