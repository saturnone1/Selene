# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Run four real loopback hosts with owned windows, then replace and restore one peer."""
from contextlib import ExitStack
import ctypes
import json
import os
from pathlib import Path
import queue
import re
import socket
import subprocess
import sys
import tempfile
import threading
import time

from live_workspace import window
from pair_peer import run as pair


class Host:
    def __init__(self, exe, port, profile, evidence, target):
        self.process = subprocess.Popen([exe,str(profile),str(port),*target,"--target",str(evidence)],
                                       stdin=subprocess.PIPE,stdout=subprocess.PIPE)
        self.pending=queue.Queue()
        def read():
            for line in self.process.stdout:
                if match:=re.fullmatch(rb"pending (\d+)\s*",line):
                    self.pending.put(match[1])
        threading.Thread(target=read,daemon=True).start()
        self.address=f"127.0.0.1:{port}"
        end=time.monotonic()+5
        while True:
            try:
                with socket.create_connection(("127.0.0.1",port),timeout=.2):
                    break
            except OSError:
                if time.monotonic()>end or self.process.poll() is not None:
                    self.close()
                    raise
                time.sleep(.05)

    def approve(self,pin):
        token=self.pending.get(timeout=6)
        self.process.stdin.write(b"pin "+token+b" "+pin)
        self.process.stdin.flush()

    def close(self):
        if self.process.poll() is None:
            self.process.stdin.write(b"quit\n")
            self.process.stdin.flush()
            self.process.wait(timeout=12)


def main(client,host_exe,*target):
    with tempfile.TemporaryDirectory() as tmp, ExitStack() as close:
        root=Path(tmp)
        peers={}
        ports={}
        for index,pane in enumerate("ABCD"):
            ports[pane]=52003+index*47
            (root/pane).mkdir()
            (root/pane/"measure-events").touch()
            (root/(pane+"-host")).mkdir()
        def start(pane,suffix="-host"):
            peer=Host(host_exe,ports[pane],root/(pane+suffix),root/pane,target)
            close.callback(peer.close)
            return peer
        cancel_host=start("A")
        cancel_layout=root/"pairing.json"
        cancel_layout.write_text(json.dumps({"version":1,"defaults":{},"layout":{"pane":"A"},"panes":[{"id":"A","host":cancel_host.address}],"presets":[]}))
        waiting=subprocess.Popen([client,"--profile",str(cancel_layout),"--identity-dir",str(root/"cancel-identity")])
        try:
            owner=window(waiting.pid)
            ctypes.windll.user32.PostMessageW(owner,0x100,0x74,0)
            cancel_host.pending.get(timeout=8)
            ctypes.windll.user32.PostMessageW(owner,16,0,0)
            assert waiting.wait(timeout=8)==0
            assert not list((root/"cancel-identity").glob("*.cert"))
        finally:
            if waiting.poll() is None: waiting.kill();waiting.wait()
            cancel_host.close()
        for pane in "ABCD":
            peers[pane]=start(pane)
            pair(client,peers[pane].address,root,peers[pane].approve)
        split=lambda direction,sizes,*children:{"direction":direction,"sizes":sizes,"children":children}
        leaf=lambda p:{"pane":p}
        layout=split("horizontal",[3,2],split("vertical",[1,2],leaf("A"),leaf("B")),split("vertical",[3,2],leaf("C"),leaf("D")))
        profile=root/"workspace.json"
        profile.write_text(json.dumps({"version":1,"defaults":{},"presets":[],"layout":layout,
                                      "panes":[{"id":p,"host":peers[p].address,"app":"Desktop"} for p in "ABCD"]}))
        counters=root/"counts.jsonl"
        proc=subprocess.Popen([client,"--profile",str(profile),"--identity-dir",str(root/"identity"),"--connect-visible"],
                              env=dict(os.environ,MOONLIGHT_TEST_COUNTERS=str(counters)))
        hwnd=window(proc.pid)
        def key(v):ctypes.windll.user32.PostMessageW(hwnd,0x100,v,0)
        def events():
            out={}
            for pane in "ABCD":
                path=root/pane/"target-events.txt"
                text=path.read_text() if path.exists() else ""
                out[pane]=[int(v) for v in re.findall(r"\d+",text) if int(v) in (256,257,513,514)]
            return out
        try:
            time.sleep(8)
            before=events()
            key(0x78)
            key(0x44)
            ctypes.windll.user32.PostMessageW(hwnd,0x201,1,(110<<16)|20)
            time.sleep(.3)
            # Selecting B outside A releases both held inputs. Neither is forwarded to B.
            from ctypes import wintypes as w
            rect=w.RECT()
            ctypes.windll.user32.GetClientRect(hwnd,ctypes.byref(rect))
            mouse=lambda msg,x,y,flags=0:ctypes.windll.user32.PostMessageW(hwnd,msg,flags,(y<<16)|x)
            mouse(0x201,30,rect.bottom-40,1)
            mouse(0x202,30,rect.bottom-40)
            time.sleep(.4)
            after=events()
            selected={p:after[p][len(before[p]):] for p in "ABCD"}
            print("Host-observed input by pane",selected,flush=True)
            assert selected=={"A":[256,513,257,514],"B":[],"C":[],"D":[]}, selected
            mouse(0x201,20,110,1)
            mouse(0x202,20,110)
            # Suspend only this harness's owned D peer while A is dropped and restored.
            d_handle=ctypes.c_void_p(int(peers["D"].process._handle))
            assert ctypes.windll.ntdll.NtSuspendProcess(d_handle)==0
            resume=ExitStack()
            resume.callback(lambda:ctypes.windll.ntdll.NtResumeProcess(d_handle))
            close.callback(resume.close)
            stall_start=time.monotonic()
            peers["A"].close()
            time.sleep(1)
            key(0x76)
            time.sleep(1)
            (root/"A-other").mkdir()
            replacement=start("A","-other")
            args=[client,"--applist",peers["A"].address,str(root/"identity")]
            assert subprocess.run(args,capture_output=True,timeout=10).returncode!=0
            replacement.close()
            peers["A"]=start("A")
            assert subprocess.run(args,capture_output=True,timeout=10).returncode==0
            key(0x77)
            time.sleep(6)
            time.sleep(max(0,9.5-(time.monotonic()-stall_start)))
            resume.close()
            boundary=(rect.right*3+2)//5
            mouse(0x201,boundary,120,1); mouse(0x200,boundary+54,120,1); mouse(0x202,boundary+54,120)
            key(ord("X")); key(ord("P")); key(ord("S"))
            time.sleep(.5)
            saved=json.loads(profile.read_text())
            assert saved["layout"]["sizes"]!=[3,2] and saved["presets"]
            ctypes.windll.user32.PostMessageW(hwnd,16,0,0)
            assert proc.wait(timeout=15)==0
        finally:
            if proc.poll() is None:
                ctypes.windll.user32.PostMessageW(hwnd,16,0,0)
                try:proc.wait(timeout=15)
                except subprocess.TimeoutExpired:proc.kill();proc.wait()
        rows=[json.loads(l) for l in counters.read_text(encoding="utf-8").splitlines()]
        print(json.dumps(rows),flush=True)
        # Suspending the whole host stops media and ENet keepalives together.
        assert any(r["pane"]=="D" and r["status"] in ("Stream: media stalled", "Stream: control disconnected") for r in rows),rows
        for pane,expected in zip("ABCD",[2,1,1,1]):
            sessions=[r for r in rows if r["pane"]==pane]
            assert len(sessions)==expected and all(r["paints"]>0 and r["decoded"]>0 and r["pcm_rendered"]>0 for r in sessions),rows


if __name__=="__main__":
    main(*sys.argv[1:])
