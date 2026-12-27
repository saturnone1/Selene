# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Stream from the local test host through a built engine or a packaged app.

engine: stream_check.py --engine DIR --host TEST_HOST [--gamepad]
app:    stream_check.py --app EXECUTABLE --cli MOON151_CLI --host TEST_HOST [--shot PNG]

DIR holds the engine library and its runtime files. --gamepad also plays through a
virtual controller and needs Linux uinput. Everything stays on 127.0.0.1
and in a temporary profile.
"""
import argparse
import ctypes as c
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time

CLIP = Path(__file__).resolve().parents[2] / "engine/tests/media/quadrants.h264"
WINDOWS = sys.platform == "win32"
HIDDEN = dict(creationflags=subprocess.CREATE_NO_WINDOW) if WINDOWS else {}


def wait(what, test, seconds=20):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        value = test()
        if value:
            return value
        time.sleep(.05)
    raise AssertionError(f"timed out: {what}")


class Host:
    def __init__(self, program, port=47800):
        self.address = f"127.0.0.1:{port}"
        self.events = []
        self.process = subprocess.Popen([str(program), "127.0.0.1", str(port), str(CLIP)],
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, **HIDDEN)
        threading.Thread(target=self.read, daemon=True).start()
        wait("test host", lambda: self.seen("ready"))

    def read(self):
        for line in self.process.stdout:
            self.events.append(json.loads(line))

    def seen(self, name):
        return [e for e in list(self.events) if e["event"] == name]

    def tell(self, value):
        self.process.stdin.write(value + "\n")
        self.process.stdin.flush()

    pin = tell

    def inputs(self):
        return [(e["magic"], e["body"]) for e in self.seen("input")]

    def close(self):
        self.process.stdin.close()
        self.process.wait(10)


def colours(data, w, h, order="bgr"):
    """Name the four quadrants of a 32-bit picture."""
    def name(x, y):
        at = (y * w + x) * 4
        pixel = dict(zip(order, data[at:at + 3]))
        return "".join(k for k in "rgb" if pixel[k] > 128)
    return [name(x, y) for x, y in ((w//4, h//4), (3*w//4, h//4), (w//4, 3*h//4), (3*w//4, 3*h//4))]


def load(folder):
    if WINDOWS:
        os.add_dll_directory(str(folder))
        arch = "arm64" if (folder / "libcrypto-3-arm64.dll").exists() else "x64"
        load.keep = [c.WinDLL(str(folder / f"lib{n}-3-{arch}.dll")) for n in ("crypto", "ssl")]
        library, ffmpeg = "moon151.dll", "ffmpeg.exe"
    else:
        library, ffmpeg = "libmoon151." + ("dylib" if sys.platform == "darwin" else "so"), "ffmpeg"
    os.environ["MOONLIGHT_FFMPEG"] = str(folder / ffmpeg)
    dll = c.CDLL(str(folder / library))
    dll.ml_call.argtypes, dll.ml_call.restype = [c.c_char_p], c.c_char_p
    dll.ml_frame.argtypes = [c.c_uint32, c.POINTER(c.c_uint64), c.POINTER(c.c_uint32),
                             c.POINTER(c.c_uint32), c.c_void_p, c.c_size_t]
    return dll


def gamepad(call, host, doc, pad):
    """Buttons, a changed mapping and rumble through SDL3 and the kernel."""
    from virtual_pad import EAST, SOUTH

    def listed():
        call("gamepad")
        return next((g for g in call("state")["gamepads"] if g["slot"] is not None), None)

    def pressed(key, bit):
        """Whether the host sees exactly this button after a press."""
        before = len(host.inputs())
        pad.key(key, True)
        held = lambda: [b for m, b in host.inputs()[before:] if m == 12 and int(b[18:20] + b[16:18], 16) == bit]
        wait(f"button {bit:#x} at the host", held, 5)
        pad.key(key, False)

    found = wait("controller in use", listed)
    assert found["guid"] != "xinput" and found["mapped"], ("SDL3 is not in use", found)
    pressed(SOUTH, 0x1000)
    swapped = dict(found["bindings"], a=found["bindings"]["b"], b=found["bindings"]["a"])
    mapping = call("gamepadMappingFormat", guid=found["guid"], name=found["name"], bindings=swapped)["mapping"]
    call("apply", doc=dict(doc, gamepadMappings={found["guid"]: mapping}))
    wait("changed mapping", lambda: (g := listed()) and g["custom"])
    pressed(SOUTH, 0x2000)
    pressed(EAST, 0x1000)
    host.tell("rumble 16384 32768")
    wait("rumble at the controller", lambda: (16384, 32768) in pad.rumbles, 5)
    return found["name"]


def loaded(pid, name):
    """Whether a running process has mapped a library."""
    if sys.platform == "linux":
        return name in Path(f"/proc/{pid}/maps").read_text()
    return name in subprocess.run(["lsof", "-p", str(pid)], capture_output=True, text=True).stdout


def engine(folder, host, decoder, pad):
    dll = load(folder)

    def call(op, **fields):
        reply = json.loads(dll.ml_call(json.dumps(dict(fields, op=op)).encode()))
        assert reply.pop("ok"), (op, reply)
        return reply

    with tempfile.TemporaryDirectory() as tmp:
        doc = call("init", profile=str(Path(tmp) / "work.json"), identity=str(Path(tmp) / "id"),
                   mode="default")["doc"]
        host.pin(call("pair", address=host.address)["pin"])
        pair = wait("pairing", lambda: (s := call("state")["pair"])["status"] != "pending" and s)
        assert pair["status"] == "paired", pair
        doc["panes"][0].update(host=host.address, app="Desktop")
        doc["defaults"] = {"video-decoder": decoder, "resolution": "1280x720", "fps": "30"}
        call("apply", doc=doc)
        probe = wait("decoder check", lambda: (p := call("state")["hardwareProbe"])["status"] != "checking" and p)
        call("connect", id="A")
        session = lambda: call("state")["sessions"][0]
        state = wait("picture", lambda: (s := session())["frames"] > 30 and s or s["finished"] and s)
        assert state["frames"] > 30, state
        w, h, seq = c.c_uint32(), c.c_uint32(), c.c_uint64()
        data = (c.c_ubyte * (1280 * 720 * 4))()
        assert dll.ml_frame(state["slot"], c.byref(seq), c.byref(w), c.byref(h), data, len(data)) == 1
        assert colours(data, w.value, h.value) == ["r", "g", "b", "rgb"]
        call("activate", id="A", generation=state["generation"])
        send = lambda **e: call("input", id="A", generation=state["generation"], **e)
        send(kind="position", x=16384, y=16384)
        for down in (True, False):
            send(kind="button", code=1, down=down)
        send(kind="key", code=65, down=True)
        wait("input", lambda: len(host.inputs()) >= 4, 5)
        # The release must lift the key that is still held.
        call("release")
        wait("release", lambda: len(host.inputs()) >= 5, 5)
        assert host.inputs() == [(5, "02800168000004ff02cf"), (8, "01"), (9, "01"),
                                 (3, "004100000000"), (4, "004100000000")], host.inputs()
        controller = None
        if pad:
            call("activate", id="A", generation=state["generation"])
            controller = gamepad(call, host, doc, pad)
            call("release")
        state = session()
        call("disconnect", id="A")
        wait("disconnect", lambda: host.seen("disconnect"))
        call("shutdown")
    print(json.dumps(dict(result="ok", decoder=state["decoder"], probe=probe["status"],
                          frames=state["frames"], audio=state["audio"], controller=controller)))


def app(program, cli, host, shot):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        tmp = Path(tmp)
        # Pair with the shipped command line tool, then open the stream in the shipped app.
        (tmp / "id").mkdir()
        host.pin("1234")
        subprocess.run([str(cli), "--pair", host.address, str(tmp / "id")], input="1234\n", text=True,
                       check=True, timeout=60, **HIDDEN)
        trace = tmp / "trace"
        env = dict(os.environ, MOON151_TRACE=str(trace), QT_FORCE_STDERR_LOGGING="1")
        process = subprocess.Popen([str(program), "--profile", str(tmp / "work.json"), "--identity-dir",
                                    str(tmp / "id"), "stream", host.address, "Desktop"], env=env, **HIDDEN)
        try:
            def drawn():
                assert process.poll() is None, f"app exited with {process.returncode}"
                try:
                    lines = Path(str(trace) + ".render").read_text().splitlines()
                    return sum(1 for line in lines if int(line.rsplit("/", 1)[-1] or 0) > 30) > 20
                except (OSError, ValueError):
                    return False
            wait("frames drawn by the app", drawn, 60)
            if shot:
                shot(host, tmp)
            if not WINDOWS:
                wait("SDL3 in the app", lambda: loaded(process.pid, "libSDL3"))
            last = json.loads(trace.read_text(encoding="utf8").splitlines()[-1])
            assert last["sessions"][0][2] and not last["sessions"][0][3], last
            print(json.dumps(dict(result="ok", decoder=last.get("decoders"), probe=last["probeStatus"])))
        finally:
            process.kill()
            process.wait(10)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", type=Path, required=True)
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--app", type=Path)
    parser.add_argument("--cli", type=Path)
    parser.add_argument("--decoder", default="auto")
    parser.add_argument("--gamepad", action="store_true")
    args = parser.parse_args()
    pad = None
    if args.gamepad:
        from virtual_pad import VirtualPad
        pad = VirtualPad()
    server = Host(args.host.resolve())
    try:
        if args.engine:
            engine(args.engine.resolve(), server, args.decoder, pad)
        else:
            app(args.app.resolve(), args.cli.resolve(), server, None)
    finally:
        server.close()
        if pad:
            pad.close()
