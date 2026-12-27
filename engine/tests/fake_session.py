# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Drive the real moon151.dll against fake hosts on 127.0.0.1.

    python engine/tests/fake_session.py RUNTIME_DIR FAKE_HOST_EXE [TEST ...]

The process first moves to its own invisible window station, so neither the clipboard, the keyboard
nor the screen of the person at this PC is involved.
"""
import ctypes as c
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


def private_station():
    u = c.WinDLL("user32", use_last_error=True)
    for name in ("CreateWindowStationW", "CreateDesktopW", "GetProcessWindowStation"):
        getattr(u, name).restype = c.c_void_p
    u.CreateWindowStationW.argtypes = [c.c_wchar_p, c.c_uint, c.c_uint, c.c_void_p]
    u.SetProcessWindowStation.argtypes = [c.c_void_p]
    u.GetUserObjectInformationW.argtypes = [c.c_void_p, c.c_int, c.c_void_p, c.c_uint, c.c_void_p]
    u.CreateDesktopW.argtypes = [c.c_wchar_p, c.c_void_p, c.c_void_p, c.c_uint, c.c_uint, c.c_void_p]
    u.SetThreadDesktop.argtypes = [c.c_void_p]
    station = u.CreateWindowStationW(None, 0, 0x37F, None)
    assert station and u.SetProcessWindowStation(station), c.get_last_error()
    name = c.create_unicode_buffer(64)
    assert u.GetUserObjectInformationW(station, 2, name, 128, None) and name.value != "WinSta0"
    desktop = u.CreateDesktopW(f"Selene{os.getpid()}", None, None, 0, 0x1FF, None)
    assert desktop and u.SetThreadDesktop(desktop), c.get_last_error()


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class FakeHost:
    def __init__(self, exe, name, *flags):
        self.address = f"127.0.0.1:{free_port()}"
        self.events, self.lines = [], queue.Queue()
        self.proc = subprocess.Popen([exe, self.address.rsplit(":")[-1], name, *flags], stdin=subprocess.PIPE,
                                     stdout=subprocess.PIPE, text=True, encoding="utf8", creationflags=0x08000000)
        threading.Thread(target=lambda: [self.events.append(json.loads(x)) for x in self.proc.stdout], daemon=True).start()
        self.wait("ready")

    def tell(self, **command):
        self.proc.stdin.write(json.dumps(command) + "\n")
        self.proc.stdin.flush()

    def of(self, kind):
        return [e for e in self.events if e["event"] == kind]

    def wait(self, kind, count=1, seconds=10):
        until(lambda: len(self.of(kind)) >= count, seconds, lambda: self.events[-5:])
        return self.of(kind)

    def inputs(self):
        """Input packets as (magic, body), without the length prefix."""
        rows = [bytes.fromhex(e["hex"]) for e in self.of("control") if e["type"] == 0x0206]
        return [(int.from_bytes(r[4:8], "little"), r[8:]) for r in rows]

    def close(self):
        self.proc.kill()
        self.proc.wait()


PUMP = [lambda: None]


def until(done, seconds=10, what=lambda: ""):
    end = time.monotonic() + seconds
    while not done():
        assert time.monotonic() < end, f"timed out {what()}"
        PUMP[0]()
        time.sleep(0.02)


class Engine:
    def __init__(self, runtime, folder):
        self.folder = Path(folder)
        os.environ["MOONLIGHT_FFMPEG"] = str(Path(runtime) / "ffmpeg.exe")
        os.add_dll_directory(str(runtime))
        self.keep = [c.WinDLL(str(Path(runtime) / n)) for n in ("libcrypto-3-x64.dll", "libssl-3-x64.dll")]
        self.dll = c.CDLL(str(Path(runtime) / "moon151.dll"))
        self.dll.ml_call.argtypes, self.dll.ml_call.restype = [c.c_char_p], c.c_char_p

    def raw(self, op, **args):
        return json.loads(self.dll.ml_call(json.dumps(dict(op=op, **args)).encode()))

    def call(self, op, **args):
        r = self.raw(op, **args)
        assert r["ok"], (op, r)
        return r

    def state(self):
        return self.call("state")

    def begin(self, hosts, **options):
        """Pair with every host, open one pane per host and wait for pictures."""
        base = self.folder / str(time.monotonic_ns())
        base.mkdir()
        doc = self.call("init", profile=str(base / "work.json"), identity=str(self.folder / "identity"), mode="direct")["doc"]
        for h in hosts:
            if not self.call("paired", address=h.address)["paired"]:
                h.tell(pin=self.call("pair", address=h.address)["pin"])
                until(lambda: self.state()["pair"]["status"] != "pending")
                assert self.state()["pair"]["status"] == "paired", self.state()["pair"]
        ids = [chr(65 + i) for i in range(len(hosts))]
        doc.update(options, panes=[dict(id=i, host=h.address, app="Desktop") for i, h in zip(ids, hosts)],
                   layout=dict(pane="A") if len(ids) == 1 else dict(direction="horizontal", children=[dict(pane=i) for i in ids]))
        doc["defaults"] = {"video-decoder": "software", **options.get("defaults", {})}
        doc.setdefault("configurationWarnings", False)
        self.doc = self.call("apply", doc=doc)["doc"]
        for i in ids:
            self.call("connect", id=i)
        live = lambda: [s for s in self.state()["sessions"] if s["ready"] and s["frames"] > 0]
        until(lambda: len(live()) == len(ids), 20, lambda: self.state()["sessions"])
        self.generations = {s["id"]: s["generation"] for s in live()}

    def activate(self, pane):
        self.call("release")
        until(lambda: not self.state()["releasing"])
        self.call("select", id=pane)
        self.call("activate", id=pane, generation=self.generations[pane])

    def input(self, pane, **args):
        return self.call("input", id=pane, generation=self.generations[pane], **args)

    def chord(self, pane, *codes):
        for down in (True, False):
            for code in codes if down else codes[::-1]:
                self.input(pane, kind="key", code=code, down=down)


def clipboard_test(engine, make):
    sys.path.insert(0, str(Path(__file__).parents[2] / "ui"))
    from PySide6.QtGui import QGuiApplication
    os.environ["QT_QPA_PLATFORM"] = "windows"
    app = QGuiApplication([])
    board = app.clipboard()
    PUMP[0] = app.processEvents

    def settle(seconds=0.8):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            app.processEvents()
            time.sleep(0.02)

    def shows(text):
        until(lambda: board.text() == text, 5, board.text)

    a, b, old = make("A"), make("B"), make("Old", "no-clipboard")
    board.setText("before")
    engine.begin([a, b, old])
    settle()
    assert not a.of("clipboard"), "nothing is sent without input"
    engine.activate("A")
    settle()
    assert not a.of("clipboard"), "entering a session sends nothing"
    engine.chord("A", 0x11, 0x56)
    assert a.wait("clipboard")[-1]["text"] == "before"
    until(lambda: len([k for k in a.inputs() if k[0] == 3]) == 2)
    board.setText("둘째 줄\nsecond")
    a.wait("clipboard", 2)
    a.tell(copy="from A 🙂")
    shows("from A 🙂")
    engine.activate("B")
    settle()
    engine.chord("B", 0x11, 0x56)
    until(lambda: len([k for k in b.inputs() if k[0] == 3]) == 2)
    settle()
    assert not b.of("clipboard"), "text of A must not reach B"
    board.setText("own text")
    assert b.wait("clipboard")[-1]["text"] == "own text"
    engine.activate("C")
    until(lambda: next(s for s in engine.state()["sessions"] if s["id"] == "C")["clipboardUnsupported"])
    # Off means off, also in the middle of a session.
    engine.activate("A")
    settle()
    engine.call("apply", doc=dict(engine.doc, clipboardSync=False))
    count = len(a.of("clipboard"))
    board.setText("private")
    a.tell(copy="unwanted")
    settle()
    assert len(a.of("clipboard")) == count and board.text() == "private"
    engine.call("apply", doc=engine.doc)
    settle()
    engine.call("disconnect", id="A")
    a.tell(copy="after the end")
    settle()
    assert board.text() == "private"
    assert engine.state()["clipboardFailures"] == 0


TESTS = {"clipboard": clipboard_test}


def main():
    runtime, exe, *names = sys.argv[1:]
    exe = str(Path(exe).resolve())
    private_station()
    for name in names or TESTS:
        hosts = []
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
            engine = Engine(Path(runtime).resolve(), folder)
            try:
                TESTS[name](engine, lambda *a: hosts.append(FakeHost(exe, *a)) or hosts[-1])
                print(name, "ok", flush=True)
            finally:
                engine.raw("shutdown")
                for h in hosts:
                    h.close()


if __name__ == "__main__":
    main()
