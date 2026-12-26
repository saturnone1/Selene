# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Runs a test script with a PC fixture host on a private, non-interactive Windows desktop.
usage: r22_priv.py SCRIPT BUILD OUT [extra args]   The script gets: BUILD OUT PROFILE HOST_ADDR EVENTS_LOG [extra...]
The paired seed profile and host fixture are copied from .cache/r22/pcseed so every run starts from the same state."""
import os, sys, time, subprocess, threading, shutil, queue, re, socket
from pathlib import Path
base = Path(__file__).resolve().parents[1]
script, build, out = sys.argv[1], Path(sys.argv[2]).resolve(), Path(sys.argv[3]).resolve()
extra = [a for a in sys.argv[4:] if a != "--inner"]
out.mkdir(parents=True, exist_ok=True)
if "--inner" not in sys.argv:
    sys.path.insert(0, "E:/Moonlight-142-QA-b81f")
    import motion_test as m
    from motion_test import api, k, D, H, I
    import ctypes as c
    h = m.launch([sys.executable, __file__, script, str(build), str(out), *extra, "--inner"], base / "ui")
    api(k, "WaitForSingleObject", D, H, D)(h, 1700000)
    code = D(); api(k, "GetExitCodeProcess", I, H, c.POINTER(D))(h, c.byref(code))
    print("inner exit", code.value)
    sys.exit(code.value)
class Host:
    def __init__(self, exe, port, profile, evidence, target):
        self.process = subprocess.Popen([exe, str(profile), str(port), *target, "--target", str(evidence)], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.address = f"127.0.0.1:{port}"
        end = time.monotonic() + 8
        while True:
            try:
                socket.create_connection(("127.0.0.1", port), timeout=.2).close(); break
            except OSError:
                if time.monotonic() > end or self.process.poll() is not None: raise
                time.sleep(.05)
    def close(self):
        if self.process.poll() is None:
            try:
                self.process.stdin.write(b"quit\n"); self.process.stdin.flush()
                self.process.wait(timeout=12)
            except Exception:
                self.process.kill()
qa = Path("E:/Moonlight-142-QA-b81f")
seed = base / ".cache/r22/pcseed"
work = Path(os.environ.get("R22_WORK", str(base / ".cache/r22/work"))) / out.name
shutil.rmtree(work, ignore_errors=True); work.mkdir(parents=True)
shutil.copytree(seed / "A", work / "A"); shutil.copytree(seed / "profile", work / "profile")
for f in ("events.log", "pointer.jsonl"): (work / "A" / f).write_text("")
os.environ["SUNSHINE_FFMPEG"] = str(base / "engine/target/capture.exe")
os.environ["ML_CAPTURE_OUTPUT"] = str(work / "sender.log")
os.environ["PYTHONPATH"] = str(qa)
os.environ["PATH"] = str(build) + os.pathsep + os.environ["PATH"]
os.environ["ML_FIXTURE_TITLE"] = "title=FixtureA"
host = Host("E:/MoonParity1e36/sunshine-host.exe", 42401, work / "A", work / "A", [sys._base_executable, str(seed / "bright.py")])
rc = 1
try:
    r = subprocess.run([str(base / ".venv/Scripts/python.exe"), script, str(build), str(out), str(work / "profile"), host.address, str(work / "A/events.log"), *extra], cwd=str(base / "ui"), timeout=1500)
    rc = r.returncode
finally:
    host.close()
print("script rc", rc)
sys.exit(rc)
