# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Exercise a disposable client against an operator-approved real Sunshine process."""
import os
import secrets
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path


def run(client, address, root, approve):
    pin = f"{secrets.randbelow(10000):04}".encode() + b"\n"
    args = [address, str(root / "identity")]
    with subprocess.Popen([client, "--pair", *args], stdin=subprocess.PIPE, stderr=subprocess.PIPE) as proc:
        proc.stdin.write(pin)
        proc.stdin.close()
        try:
            stage = proc.stderr.readline().strip()
            if stage != b"Waiting for PIN approval":
                raise RuntimeError("client failed before requesting operator approval")
            approve(pin)
            if proc.wait(timeout=125):
                raise RuntimeError("pair failed")
        finally:
            if proc.poll() is None:
                proc.kill()
    listing = subprocess.check_output([client, "--applist", *args], timeout=20)
    if not listing.strip():
        raise RuntimeError("peer returned no applications")
    sys.stdout.buffer.write(listing)
    if os.environ.get("MOONLIGHT_TEST_DISPLAY") == "1":
        import ctypes
        import json
        profile=root/"workspace.json"
        profile.write_text(json.dumps({"version":1,"defaults":{},"panes":[{"id":"A","host":address,"app":"Desktop"}],"layout":{"pane":"A"},"presets":[]}))
        ui=subprocess.Popen([client,"--profile",str(profile),"--identity-dir",args[1],"--connect-visible"],stderr=subprocess.PIPE)
        try:
            if evidence := os.environ.get("MOONLIGHT_TEST_TARGET_EVENTS"):
                from live_workspace import window
                import re
                log_path = Path(evidence) / "target-events.txt"
                def counts():
                    text = log_path.read_text() if log_path.exists() else ""
                    return [int(v) for v in re.findall(r"\d+", text)]
                hwnd = window(ui.pid)
                time.sleep(6)
                baseline = counts()
                post = lambda msg, wp, lp: ctypes.windll.user32.PostMessageW(hwnd,msg,wp,lp)
                post(0x100,0x78,0)
                post(0x100,0x44,0)
                post(0x200,0,(120 << 16) | 90)
                post(0x201,1,(120 << 16) | 90)
                time.sleep(.25)
                post(0x100,0x1b,0)
                time.sleep(.5)
                received = counts()[len(baseline):]
                print("Owned target message IDs", received)
                assert all(v in received for v in (256,257,513,514)), received
                before = counts()
                post(0x100,0x44,0)
                post(0x101,0x44,0)
                time.sleep(.4)
                assert counts().count(256)==before.count(256)
            else:
                time.sleep(12)
            from ctypes import wintypes as w
            @ctypes.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
            def close(hwnd,_):
                pid=w.DWORD()
                ctypes.windll.user32.GetWindowThreadProcessId(hwnd,ctypes.byref(pid))
                if pid.value==ui.pid and ctypes.windll.user32.IsWindowVisible(hwnd):
                    ctypes.windll.user32.PostMessageW(hwnd,16,0,0)
                return True
            ctypes.windll.user32.EnumWindows(close,0)
            _,log=ui.communicate(timeout=18)
            sys.stderr.buffer.write(log)
            import re
            match=re.search(rb"Session decoded (\d+) frames and rendered (\d+) stereo PCM frames",log)
            if not match or min(map(int,match.groups()))<1: raise RuntimeError("playback counters missing")
        finally:
            if ui.poll() is None: ui.kill(); ui.wait()
    if os.environ.get("MOONLIGHT_TEST_LAUNCH") == "1":
        import json
        app_id = next(json.loads(line)["id"] for line in listing.splitlines()
                      if json.loads(line)["title"] == "Desktop")
        capture = os.environ.get("MOONLIGHT_TEST_CAPTURE")
        request = [client, "--capture-app", *args, app_id, capture] if capture else [client, "--describe-app", *args, app_id]
        result = subprocess.run(request, capture_output=True, timeout=30)
        sys.stdout.buffer.write(result.stdout)
        sys.stderr.buffer.write(result.stderr)
        result.check_returncode()


def main():
    client, address, mode, *command = sys.argv[1:]
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        if mode == "operator":
            def approve(pin):
                time.sleep(2)
                subprocess.run(command, input=pin, check=True, timeout=30,
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            run(client, address, root, approve)
        elif mode == "host":
            profile = root / "host"
            profile.mkdir()
            host = subprocess.Popen([command[0], str(profile), address.rsplit(":", 1)[1], *command[1:]],
                                    stdin=subprocess.PIPE, stdout=subprocess.PIPE)
            try:
                import queue
                lines = queue.Queue()
                def drain():
                    for line in host.stdout:
                        lines.put(line.strip())
                threading.Thread(target=drain, daemon=True).start()
                time.sleep(1)
                def approve(pin):
                    deadline = time.monotonic() + 20
                    while time.monotonic() < deadline:
                        line = lines.get(timeout=max(.01, deadline - time.monotonic()))
                        if line.startswith(b"pending ") and line[8:].isdigit():
                            host.stdin.write(b"pin " + line[8:] + b" " + pin)
                            host.stdin.flush()
                            return
                    raise RuntimeError("pending approval not observed")
                run(client, address, root, approve)
            finally:
                if host.poll() is None:
                    host.stdin.write(b"quit\n")
                    host.stdin.flush()
                host.stdin.close()
                host.wait(timeout=12)
        else:
            raise ValueError("expected host or operator")


if __name__ == "__main__":
    main()
