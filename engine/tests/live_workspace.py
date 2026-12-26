# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Exercise the Win32 workspace against one approved host and two private failed peers."""
import ctypes
from ctypes import wintypes as w
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import threading
import time

user = ctypes.windll.user32

def window(pid):
    result = []
    @ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def visit(hwnd, _):
        owner = w.DWORD()
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid and user.IsWindowVisible(hwnd):
            result.append(hwnd)
        return True
    for _ in range(100):
        user.EnumWindows(visit, 0)
        if result:
            return result[0]
        time.sleep(.05)
    raise RuntimeError("workspace window did not open")


def bounds(h):
    rect = w.RECT()
    assert user.GetWindowRect(h, ctypes.byref(rect))
    return (rect.left, rect.top, rect.right, rect.bottom)


def run(client, address, identity):
    with tempfile.TemporaryDirectory() as tmp, socket.socket() as stall, socket.socket() as refused:
        stall.bind(("127.0.0.1", 0))
        stall.listen(2)
        refused.bind(("127.0.0.1", 0))
        root=Path(tmp)
        profile=root/"layout.json"
        layout={"direction":"horizontal","sizes":[3,2],"children":[{"pane":"A"},{"direction":"vertical","sizes":[1,3],"children":[{"pane":"B"},{"pane":"C"}]}]}
        doc={"version":1,"defaults":{},"layout":layout,"presets":[],"panes":[{"id":p,"host":host,"app":"Desktop"} for p,host in [("A",address),("B",f"127.0.0.1:{stall.getsockname()[1]}"),("C",f"127.0.0.1:{refused.getsockname()[1]}")]]}
        profile.write_text(json.dumps(doc))
        counters=root/"counters.jsonl"
        env=dict(os.environ,MOONLIGHT_TEST_COUNTERS=str(counters))
        args=[client,"--profile",str(profile),"--identity-dir",identity]
        proc=subprocess.Popen(args+["--connect-visible"],env=env)
        try:
            h=window(proc.pid)
            key=lambda vk:user.PostMessageW(h,0x100,vk,0)
            time.sleep(6)
            original=bounds(h)
            key(0x7a)
            time.sleep(.5)
            assert bounds(h)!=original, "fullscreen did not resize"
            key(0x7a)
            time.sleep(.5)
            assert bounds(h)==original, "window bounds did not restore"
            key(0x78)  # capture selected A, release a held synthetic key on Escape
            key(0x44)
            key(0x1b)
            key(0x76)  # disconnect A
            time.sleep(1)
            key(0x77)  # reconnect using the persisted identity
            time.sleep(6)
            key(ord("X"))
            key(ord("P"))
            key(ord("S"))
            time.sleep(.4)
            user.PostMessageW(h,16,0,0)
            assert proc.wait(timeout=20)==0
        finally:
            if proc.poll() is None:
                proc.kill();proc.wait()
        rows=[json.loads(line) for line in counters.read_text(encoding="utf-8").splitlines()]
        passed=[r for r in rows if r["decoded"] and r["pcm_rendered"]]
        assert len(passed)==2 and len(rows)==4, rows
        assert json.loads(profile.read_text())["presets"]
        other=subprocess.Popen(args,env=env)
        try:
            h=window(other.pid)
            user.PostMessageW(h,16,0,0)
            assert other.wait(timeout=6)==0
        finally:
            if other.poll() is None: other.kill();other.wait()
        print(json.dumps({"successful_sessions":passed,"failed_panes":2,"saved_and_reopened":True,"fullscreen_restored":True}))

if __name__=="__main__":
    run(*sys.argv[1:])
