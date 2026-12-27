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


def touch_test(engine, make):
    import struct
    native = make("Native")
    fallback = make("Fallback", "no-touch")
    engine.begin([native, fallback], touchTrackpad=False)
    sessions = {s["id"]: s for s in engine.state()["sessions"]}
    assert sessions["A"]["touchSupported"] is True
    assert sessions["B"]["touchSupported"] is False

    # 1) Native multi-touch on Host A: 2 simultaneous fingers with pressure + contact size
    engine.activate("A")
    engine.input("A", kind="touch", finger=1, phase="begin", x=100, y=50, width=400, height=200,
                 nx=0.25, ny=0.25, pressure=0.75, major=0.04, minor=0.02, rotation=30)
    engine.input("A", kind="touch", finger=2, phase="begin", x=300, y=150, width=400, height=200,
                 nx=0.75, ny=0.75, pressure=0.5, major=0.05, minor=0.03)
    engine.input("A", kind="touch", finger=1, phase="move", x=120, y=60, width=400, height=200,
                 nx=0.30, ny=0.30, pressure=0.8, major=0.04, minor=0.02)
    touch_pkts = lambda h: [body for magic, body in h.inputs() if magic == 0x55000002]
    until(lambda: len(touch_pkts(native)) >= 3, 5, lambda: native.inputs())
    ev0, _, rot0, pid0, x0, y0, p0, maj0, min0 = struct.unpack("<BBHIfffff", touch_pkts(native)[0])
    assert (ev0, rot0, pid0) == (1, 30, 1)
    assert abs(x0 - 0.25) < 1e-4 and abs(y0 - 0.25) < 1e-4 and abs(p0 - 0.75) < 1e-4
    assert abs(maj0 - 0.04) < 1e-4 and abs(min0 - 0.02) < 1e-4

    # 2) Focus loss / pane switch while both fingers are still down -> CANCEL_ALL (0x07) sent to A
    engine.activate("B")
    until(lambda: any(b[0] == 7 for b in touch_pkts(native)), 5, lambda: touch_pkts(native))

    # 3) Host B has no native touch -> automatic fallback to trackpad mode (mouse position + tap click)
    engine.input("B", kind="touch", finger=1, phase="begin", x=100, y=100, width=400, height=200, nx=0.25, ny=0.5)
    engine.input("B", kind="touch", finger=1, phase="move", x=140, y=100, width=400, height=200, nx=0.35, ny=0.5)
    engine.input("B", kind="touch", finger=1, phase="end", x=140, y=100, width=400, height=200, nx=0.35, ny=0.5)
    until(lambda: any(m == 5 for m, _ in fallback.inputs()), 5, lambda: fallback.inputs())
    assert not touch_pkts(fallback), "no-touch host must fall back to trackpad mouse events"

    # 4) Switching setting to trackpad mode forces trackpad even on native-capable Host A
    engine.call("apply", doc=dict(engine.doc, touchTrackpad=True))
    engine.activate("A")
    before_touch = len(touch_pkts(native))
    engine.input("A", kind="touch", finger=3, phase="begin", x=100, y=100, width=400, height=200, nx=0.25, ny=0.5)
    engine.input("A", kind="touch", finger=3, phase="move", x=150, y=100, width=400, height=200, nx=0.375, ny=0.5)
    engine.input("A", kind="touch", finger=3, phase="end", x=150, y=100, width=400, height=200, nx=0.375, ny=0.5)
    until(lambda: any(m == 5 for m, _ in native.inputs()), 5, lambda: native.inputs())
    assert len(touch_pkts(native)) == before_touch, "trackpad mode must not send native touch packets"


def hdr_test(engine, make):
    host = make("Hdr", "hdr")
    plain = make("Plain")
    frame = engine.dll.ml_frame
    frame.argtypes = [c.c_uint32, c.POINTER(c.c_uint64), c.POINTER(c.c_uint32), c.POINTER(c.c_uint32), c.c_void_p, c.c_size_t]

    def latest(session):
        """(kind, pixel words) of a picture newer than the call."""
        seq, w, h = c.c_uint64(session()["frames"]), c.c_uint32(), c.c_uint32()
        data = (c.c_uint32 * (1280 * 720))()
        end = time.monotonic() + 5
        while (kind := frame(session()["slot"], c.byref(seq), c.byref(w), c.byref(h), data, c.sizeof(data))) == 0:
            assert time.monotonic() < end, "no new picture"
            time.sleep(0.01)
        return kind, data[::997]

    engine.begin([host, plain], defaults={"hdr": "true"})
    a, b = (lambda i=i: next(s for s in engine.state()["sessions"] if s["id"] == i) for i in "AB")
    assert a()["hdr"] and not a()["hdrUnsupported"], a()
    # The other host has no 10-bit profile: it streams in SDR instead of failing.
    assert b()["hdrUnsupported"] and not b()["hdr"], b()
    asked = [h.of("launch")[0]["query"] for h in (host, plain)]
    assert asked[0].get("hdrMode") == "1" and "hdrMode" not in asked[1], asked
    # Mastering metadata: enable byte, primaries, white point, 4000 nit display, 0.005, 1200 nit content.
    words = [35400, 14600, 8500, 39850, 6550, 2300, 15635, 16450, 4000, 50, 1200, 300, 0]
    host.tell(control=0x010E, hex="01" + b"".join(w.to_bytes(2, "little") for w in words).hex())
    until(lambda: a()["hdrPeak"] == 1200, 5, a)
    kind, tone = latest(a)
    assert kind == 1 and all(p >> 24 == 255 for p in tone)
    engine.call("hdrOutput", on=True)
    until(lambda: latest(a)[0] == 2, 5)
    _, words = latest(a)
    luma = {p & 1023 for p in words}
    assert all(p >> 30 == 3 for p in words) and max(luma) <= 960 and any(v % 4 for v in luma), "10-bit codes are lost"
    assert latest(b)[0] == 1, "an SDR session must stay BGRA"
    # The host leaves HDR, comes back, and then the window leaves the HDR monitor.
    host.tell(control=0x010E, hex="00")
    until(lambda: not a()["hdr"] and latest(a)[0] == 1, 5, a)
    host.tell(control=0x010E, hex="01")
    until(lambda: a()["hdr"] and latest(a)[0] == 2, 5, a)
    engine.call("hdrOutput", on=False)
    until(lambda: latest(a)[0] == 1, 5)


TESTS = {"clipboard": clipboard_test, "touch": touch_test, "hdr": hdr_test}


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
