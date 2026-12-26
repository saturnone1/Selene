# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Run discovery against a local isolated host. C++ host runs require its fixture port."""
import argparse
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile

def rust_host_port():
    for _ in range(64):
        with socket.socket() as first, socket.socket() as second, socket.socket() as third:
            first.bind(("127.0.0.1", 0))
            port = first.getsockname()[1]
            if not 1029 < port < 65514:
                continue
            try:
                second.bind(("127.0.0.1", port + 21))
                third.bind(("127.0.0.1", port - 5))
            except OSError:
                continue
            return port
    raise RuntimeError("no fixture port group")

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("case", choices=["rust-rust","cpp-rust","rust-cpp","cpp-cpp"])
    parser.add_argument("--rust-client", type=Path, default=Path("target/release/moonlight-workspace.exe"))
    parser.add_argument("--cpp-client", type=Path)
    parser.add_argument("--rust-host-dir", type=Path)
    parser.add_argument("--isolated-cpp-port", type=int)
    parser.add_argument("--paired-fixture-dir", type=Path, help="disposable portable test identity for cpp-cpp")
    args=parser.parse_args()
    if args.case=="cpp-cpp" and not args.paired_fixture_dir:
        parser.error("cpp-cpp list requires --paired-fixture-dir")
    client, host=args.case.split("-")
    if client=="cpp" and not args.cpp_client:
        parser.error("provide --cpp-client")
    if host=="cpp" and not args.isolated_cpp_port:
        parser.error("provide a separately isolated C++ host via --isolated-cpp-port")
    if host=="rust" and not args.rust_host_dir:
        parser.error("provide --rust-host-dir")
    if host=="rust":
        hostdir=args.rust_host_dir.resolve()
        exe=hostdir/"cmake-build-rust/release/sunshine-host.exe"
    if args.case=="cpp-rust":
        import sys
        subprocess.run([sys.executable,hostdir/"tests/loopback.py","--host",exe,"--moonlight",args.cpp_client.resolve()],check=True,timeout=100)
        return
    with tempfile.TemporaryDirectory() as workspace:
        root=Path(workspace)
        if args.case=="cpp-cpp":
            shutil.copytree(args.paired_fixture_dir, root, dirs_exist_ok=True)
        (root/"portable.dat").touch()
        process=None
        try:
            if host=="rust":
                port=rust_host_port()
                process=subprocess.Popen([exe,root/"host",str(port)],cwd=root,stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
                if not process.stdout.readline().startswith("ready "):
                    raise RuntimeError("isolated Rust host did not start")
            else:
                port=args.isolated_cpp_port
            if client=="rust":
                subprocess.run([args.rust_client.resolve(),"--probe-local",str(port)],cwd=root,check=True,timeout=10)
            else:
                # Uses the disposable portable identity. This requires a paired fixture for success.
                subprocess.run([args.cpp_client.resolve(),"list",f"127.0.0.1:{port}"],cwd=root,env=dict(os.environ,QT_QUICK_BACKEND="software"),check=True,timeout=20)
            print(f"PASS {args.case}: {'serverinfo' if client=='rust' else 'list'}")
        finally:
            if process:
                process.stdin.close()
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
if __name__=="__main__":
    main()
