# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Run the Selene commands against a fake host on 127.0.0.1, with a temporary profile and no window.

    python ui/cli_checks.py RUNTIME_DIR FAKE_HOST_EXE [PROGRAM]

RUNTIME_DIR holds the engine library. PROGRAM checks a packaged Selene.exe instead of ui/main.py.
"""
import csv
import json
import os
from pathlib import Path
import queue
import socket
import subprocess
import sys
import tempfile
import threading
import time

UI = Path(__file__).resolve().parent
runtime, fake, *program = (str(Path(a).resolve()) for a in sys.argv[1:])
SOURCE = """import sys
from pathlib import Path
ui, runtime = sys.argv[1:3]
del sys.argv[1:3]
sys.path.insert(0, ui)
if sys.platform == "win32":  # The Store build of Python does not look for these next to the plugins.
    import ctypes, PySide6, PySide6.QtQuick
    for dll in Path(PySide6.__file__).parent.glob("Qt6Q*.dll"):
        try:
            ctypes.WinDLL(str(dll))
        except OSError:
            pass
import main
main.bin_dir = Path(runtime)
if sys.argv[-1] == "FROM-SHORTCUT":  # Nobody can read the output. Report what the window is told to show.
    sys.argv.pop()
    main.hostos.console = lambda: False
    start = main.Bridge.start
    def begin(bridge):
        bridge.failed.connect(lambda text: Path(sys.argv[2] + ".shown").write_text(text, "utf8"))
        start(bridge)
    main.Bridge.start = begin
sys.exit(main.run())"""
START = program or [sys.executable, "-B", "-c", SOURCE, str(UI), runtime]
HIDDEN = dict(creationflags=0x08000000) if sys.platform == "win32" else {}


def until(done, what, seconds=20):
    end = time.monotonic() + seconds
    while not (value := done()):
        assert time.monotonic() < end, f"timed out: {what() if callable(what) else what}"
        time.sleep(.05)
    return value


class Host:
    def __init__(self, name):
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            port = s.getsockname()[1]
        self.address, self.events = f"127.0.0.1:{port}", []
        self.process = subprocess.Popen([fake, str(port), name], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                        text=True, encoding="utf8", **HIDDEN)
        threading.Thread(target=lambda: [self.events.append(json.loads(x)) for x in self.process.stdout], daemon=True).start()
        until(lambda: self.of("ready"), "fake host")

    def of(self, kind):
        return [e for e in list(self.events) if e["event"] == kind]

    def tell(self, **command):
        self.process.stdin.write(json.dumps(command) + "\n")
        self.process.stdin.flush()


def main():
    folder = tempfile.TemporaryDirectory(prefix="selene-cli-", ignore_cleanup_errors=True)
    tmp = Path(folder.name)
    env = dict(os.environ, TEMP=str(tmp), TMP=str(tmp), TMPDIR=str(tmp), LOCALAPPDATA=str(tmp), APPDATA=str(tmp), XDG_DATA_HOME=str(tmp), HOME=str(tmp),
               QT_QPA_PLATFORM="offscreen", QT_QUICK_BACKEND="software", QTWEBENGINE_CHROMIUM_FLAGS="--headless --disable-gpu",
               PYTHONUTF8="1", QT_FORCE_STDERR_LOGGING="1", QML_DISABLE_DISK_CACHE="1")
    profile = tmp / "Moonlight151/workspace.json"
    options = ["--profile", str(profile)]

    def start(*words):
        return subprocess.Popen([*START, *options, *words], env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                stderr=subprocess.PIPE, text=True, encoding="utf8", errors="replace", **HIDDEN)

    def run(*words, code=0):
        process = start(*words)
        out, err = process.communicate(timeout=40)
        assert process.returncode == code, (words, process.returncode, out, err)
        return out, err

    def windowed(done, what, *words):
        process = start(*words)
        try:
            def ready():
                assert process.poll() is None, (words, process.returncode, process.communicate())
                return done()
            return until(ready, what)
        finally:
            process.kill()
            process.communicate()

    host = Host("Fake")
    try:
        # Usage errors never open a window.
        assert "stream" in run("--help")[0]
        assert "invalid choice" in run("nonsense", code=2)[1]
        assert "four digits" in run("pair", host.address, "--pin", "12x4", code=2)[1]
        assert "WIDTHxHEIGHT" in run("stream", host.address, "Desktop", "--resolution", "big", code=2)[1]
        error = run("list", host.address, code=1)[1]
        assert "not paired" in error, error
        print("usage ok", flush=True)

        host.tell(pin="1111")
        assert "Pairing failed" in run("pair", host.address, "--pin", "2222", code=1)[1]
        assert "not paired" in run("list", host.address, code=1)[1]
        host.tell(pin="4821")
        out, _ = run("pair", host.address, "--pin", "4821")
        assert "4821" in out and "Paired with" in out, out
        assert host.address in json.loads(profile.read_text("utf8"))["registeredHosts"]
        assert "Already paired" in run("pair", host.address)[0]
        assert run("list", host.address)[0].splitlines() == ["Desktop", "Test & Game"]
        rows = list(csv.DictReader(run("list", host.address, "--csv")[0].splitlines()))
        assert rows == [dict(Name="Desktop", ID="1", Running="false"), dict(Name="Test & Game", ID="2", Running="false")], rows
        assert "No app is running" in run("quit", host.address)[0]
        print("pair, list ok", flush=True)

        # The user's settings are the base, options win, and the profile itself stays as it was.
        doc = json.loads(profile.read_text("utf8"))
        doc["registeredHosts"][host.address]["name"] = "Studio PC"
        doc["defaults"] = {"bitrate": "9000", "fps": "30", "video-decoder": "software"}
        doc["configurationWarnings"] = False
        pane = dict(host=host.address, app="Test & Game")
        doc["panes"] = [dict(pane, id="A"), dict(id="B")]
        doc["layout"] = dict(pane="A")
        two = dict(direction="horizontal", sizes=[1, 1], children=[dict(pane="A"), dict(pane="B")])
        doc["presets"] = [dict(id="p1", name="Side by side", panes=doc["panes"], layout=two, activePane="A", defaults=doc["defaults"])]
        profile.write_text(json.dumps(doc), "utf8")
        before = profile.read_bytes()
        assert "no app named Missing" in run("stream", "studio pc", "Missing", code=1)[1]
        launch = windowed(lambda: host.of("launch"), "stream launch", "stream", "studio pc", "test & game", "--1080", "--fps", "60", "--audio-on-host")[0]
        assert launch["query"]["mode"] == "1920x1080x60" and launch["query"]["appid"] == "2", launch
        assert launch["query"]["localAudioPlayMode"] == "1", launch
        assert profile.read_bytes() == before
        out = run("quit", "Studio PC")[0]
        assert "Test & Game was quit" in out and host.of("cancel"), out
        print("stream, quit ok", flush=True)

        if not program:
            shown = Path(f"{profile}.shown")
            windowed(shown.is_file, "message in the window", "stream", "studio pc", "Missing", "FROM-SHORTCUT")
            assert "no app named Missing" in shown.read_text("utf8")
            print("shortcut failure ok", flush=True)

        assert "Side by side" in run("open", "other", code=1)[1]
        shown = lambda: json.loads(profile.read_text("utf8"))["layout"].get("children")
        assert not shown()
        count = len(host.of("launch"))
        windowed(lambda: shown() and len(host.of("launch")) > count, "layout", "open", "side by side", "--connect")
        assert shown(), "the saved layout was not opened"
        print("open ok", flush=True)
    finally:
        host.process.kill()
        folder.cleanup()
    print("cli_checks ok", flush=True)


main()
