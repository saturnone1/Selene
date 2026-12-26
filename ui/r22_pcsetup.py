# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""PC + web verification. Re-launches itself on a private, non-interactive Windows desktop so the
fixture window never appears on the user's desktop. The Qt client itself runs offscreen.
usage: r22_pcsetup.py BUILD_DIR OUT_DIR"""
import os, sys, time, json, subprocess, threading, shutil
from pathlib import Path
base = Path(__file__).resolve().parents[1]
build = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
if "--inner" not in sys.argv:
    sys.path.insert(0, "E:/Moonlight-142-QA-b81f")
    import motion_test as m
    from motion_test import api, k, D, H, I
    import ctypes as c
    h = m.launch([sys.executable, __file__, str(build), str(out), "--inner"], base / "ui")
    api(k, "WaitForSingleObject", D, H, D)(h, 900000)
    code = D(); api(k, "GetExitCodeProcess", I, H, c.POINTER(D))(h, c.byref(code))
    print("inner exit", code.value)
    sys.exit(code.value)

import queue, re, socket
class Host:
    """sunshine-host fixture; its `pending N device=...` lines carry extra fields, so match the prefix."""
    def __init__(self, exe, port, profile, evidence, target):
        self.process = subprocess.Popen([exe, str(profile), str(port), *target, "--target", str(evidence)],
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.pending = queue.Queue()
        def read():
            for line in self.process.stdout:
                m = re.match(rb"pending (\d+)", line)
                if m: self.pending.put(m[1])
        threading.Thread(target=read, daemon=True).start()
        self.address = f"127.0.0.1:{port}"
        end = time.monotonic() + 8
        while True:
            try:
                socket.create_connection(("127.0.0.1", port), timeout=.2).close(); break
            except OSError:
                if time.monotonic() > end or self.process.poll() is not None: raise
                time.sleep(.05)
    def approve(self, pin):
        token = self.pending.get(timeout=10)
        self.process.stdin.write(b"pin " + token + b" " + pin); self.process.stdin.flush()
    def close(self):
        if self.process.poll() is None:
            self.process.stdin.write(b"quit\n"); self.process.stdin.flush()
            try: self.process.wait(timeout=12)
            except subprocess.TimeoutExpired: self.process.kill()
qa = Path("E:/Moonlight-142-QA-b81f")
work = Path(os.environ.get("R21_WORK", str(base / ".cache/r22/pcseed")))
shutil.rmtree(work, ignore_errors=True)
work.mkdir(parents=True)
os.environ["SUNSHINE_FFMPEG"] = str(base / "engine/target/capture.exe")
os.environ["ML_CAPTURE_OUTPUT"] = str(work / "sender.log")
os.environ["PYTHONPATH"] = str(qa)
os.environ["PATH"] = str(build) + os.pathsep + os.environ["PATH"]
script = (qa / "observe.py").read_text(encoding="utf8")
script = script.replace("bg='#112639'", "bg='#fffbed'").replace("fill='#29445b'", "fill='#bfbfbf'").replace("fill='white'", "fill='#192746'").replace("#79dfdb", "#007577")
(work / "bright.py").write_text(script, encoding="utf8")
os.environ["ML_FIXTURE_TITLE"] = "title=FixtureA"
fixture = work / "A"; fixture.mkdir()
host = Host("E:/MoonParity1e36/sunshine-host.exe", 42401, fixture, fixture, [sys._base_executable, str(work / "bright.py")])
prof = work / "profile"
prof.mkdir()
stop = threading.Event()
def approve():
    pin = prof / "pin.txt"
    while not stop.is_set():
        if pin.exists() and pin.read_text().strip():
            host.approve((pin.read_text().strip() + "\n").encode())
            pin.unlink()
        time.sleep(.2)
threading.Thread(target=approve, daemon=True).start()
urls = ["http://127.0.0.1:18081/", "http://127.0.0.1:18082/"]
flow = str(base / "ui/r21_flow.py")
rc = 0
try:
    for stage in ("pc",):
        r = subprocess.run([str(base / ".venv/Scripts/python.exe"), flow, str(build), str(out), str(prof), stage, host.address, *urls],
                           cwd=str(base / "ui"), timeout=240)
        print(stage, "rc", r.returncode, flush=True)
        rc = rc or r.returncode
finally:
    stop.set()
    host.close()
print("seed profile", prof)
sys.exit(rc)
