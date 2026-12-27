# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Build and package Selene as a Linux AppImage (x86_64 or aarch64)."""
import argparse
import hashlib
import os
from pathlib import Path
import platform
import shutil
import stat
import subprocess
import sys
import urllib.request

REPO = Path(__file__).resolve().parents[1]
ARCH_MAP = {"x86_64": "x86_64", "aarch64": "aarch64", "arm64": "aarch64"}
APPIMAGETOOL = {
    "x86_64": (
        "https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage",
        "ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0",
    ),
    "aarch64": (
        "https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-aarch64.AppImage",
        "f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158",
    ),
}
# Host graphics, audio and display-server libraries must come from the target system
# so Mesa/EGL/Wayland/VA-API/PipeWire/ALSA drivers match the running desktop.
HOST_LIB_PREFIXES = (
    "libasound.so",
    "libdrm.so",
    "libEGL",
    "libGL",
    "libGLX",
    "libGLdispatch",
    "libva",
    "libvulkan.so",
    "libwayland-client.so",
    "libwayland-cursor.so",
    "libwayland-egl.so",
    "libwayland-server.so",
    "libX11.so",
    "libxcb.so",
)

APPRUN = """#!/bin/sh
set -eu
HERE="$(dirname "$(readlink -f "$0")")"
export SELENE_APPDIR="$HERE"
exec "$HERE/usr/lib/selene/Selene" "$@"
"""

DESKTOP = """[Desktop Entry]
Type=Application
Name=Selene
Comment=Multi-session GameStream client
Exec=Selene
Icon=selene
Categories=Game;Network;
Terminal=false
"""


def run(*cmd, **kwargs):
    print("+", *cmd, flush=True)
    subprocess.run([str(part) for part in cmd], check=True, **kwargs)


def fetch_verified(dest, url, digest):
    if not dest.is_file() or hashlib.sha256(dest.read_bytes()).hexdigest() != digest:
        with urllib.request.urlopen(url) as reply, dest.open("wb") as out:
            shutil.copyfileobj(reply, out)
        if hashlib.sha256(dest.read_bytes()).hexdigest() != digest:
            dest.unlink(missing_ok=True)
            raise RuntimeError(f"Hash mismatch for {url}")
    dest.chmod(dest.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


def ensure_qt_plugins(venv_python, bundle_internal):
    """Ensure both Wayland and X11 Qt platform plugins are present in the frozen bundle."""
    qt_root = Path(
        subprocess.check_output(
            [str(venv_python), "-c", "import PySide6, pathlib; print(pathlib.Path(PySide6.__file__).parent / 'Qt')"],
            text=True,
        ).strip()
    )
    src_plugins = qt_root / "plugins"
    dst_plugins = bundle_internal / "PySide6/Qt/plugins"
    for group in ("platforms", "wayland-decoration-client", "wayland-graphics-integration-client", "wayland-shell-integration"):
        src = src_plugins / group
        if not src.is_dir():
            continue
        dst = dst_plugins / group
        dst.mkdir(parents=True, exist_ok=True)
        for item in src.iterdir():
            target = dst / item.name
            if item.is_file() and not target.exists():
                shutil.copy2(item, target)
    platforms = dst_plugins / "platforms"
    xcb = list(platforms.glob("libqxcb*.so*"))
    wayland = list(platforms.glob("libqwayland*.so*"))
    if not xcb or not wayland:
        raise RuntimeError(f"Missing Qt platform plugins in bundle (xcb={xcb}, wayland={wayland})")


def strip_host_libs(internal):
    """Remove host graphics/audio/Wayland shared libraries from top-level PyInstaller _internal."""
    for item in internal.iterdir():
        if item.is_file() and item.name.startswith(HOST_LIB_PREFIXES):
            item.unlink()


def bundle_webengine_libs(internal):
    """Bundle non-core QtWebEngine shared dependencies (e.g. libminizip, libsnappy) into the AppImage."""
    qt_lib = internal / "PySide6/Qt/lib"
    cores = list(qt_lib.glob("libQt6WebEngineCore.so*"))
    if not cores:
        return
    # Core glibc/system/graphics/audio libraries that must always come from the host OS.
    keep_host = HOST_LIB_PREFIXES + (
        "libc.so", "libm.so", "libdl.so", "librt.so", "libpthread.so", "libresolv.so",
        "libgcc_s.so", "libstdc++.so", "ld-linux", "linux-vdso", "libz.so",
        "libexpat.so", "libdbus-1.so", "libfontconfig.so", "libfreetype.so",
        "libglib-2.0.so", "libgobject-2.0.so", "libgio-2.0.so", "libgmodule-2.0.so",
        "libnss3.so", "libnssutil3.so", "libsmime3.so", "libnspr4.so", "libplc4.so", "libplds4.so",
        "libX", "libxcb", "libxkb", "libxshmfence.so", "libudev.so", "libsystemd.so",
        "libQt6", "libpyside6", "libshiboken6", "libicu", "libopus.so",
    )
    env = dict(os.environ, LD_LIBRARY_PATH=f"{qt_lib}:{internal}")
    out = subprocess.check_output(["ldd", str(cores[0])], text=True, env=env)
    missing = []
    for line in out.splitlines():
        parts = line.strip().split()
        if "=>" not in parts:
            continue
        name = parts[0]
        idx = parts.index("=>")
        resolved = parts[idx + 1] if idx + 1 < len(parts) else ""
        if resolved == "not":
            missing.append(name)
            continue
        src = Path(resolved)
        if not src.is_file() or name.startswith(keep_host):
            continue
        for dst_dir in (qt_lib, internal):
            dst = dst_dir / name
            if not dst.exists():
                shutil.copy2(src, dst)
    if missing:
        raise RuntimeError(f"Unresolved QtWebEngine shared libraries: {', '.join(missing)}")


def bundle_libopus(engine_out, internal):
    """Build libopus.so.0 from the pinned PIC static opus archive so QtWebEngine works on minimal Linux hosts."""
    archives = list((engine_out / "work/opus").glob("*/.libs/libopus.a"))
    if not archives:
        raise RuntimeError("Missing built static libopus.a for AppImage QtWebEngine runtime")
    target = internal / "libopus.so.0"
    run(
        "cc",
        "-shared",
        "-Wl,-soname,libopus.so.0",
        "-Wl,--whole-archive",
        archives[0],
        "-Wl,--no-whole-archive",
        "-lm",
        "-o",
        target,
    )
    qt_lib = internal / "PySide6/Qt/lib"
    if qt_lib.is_dir():
        shutil.copy2(target, qt_lib / "libopus.so.0")


def collect_licenses(venv_site, app_dir):
    legal = app_dir / "licenses"
    legal.mkdir(parents=True, exist_ok=True)
    for name in ("LICENSE", "THIRD_PARTY_NOTICES.md", "engine/THIRD_PARTY_LICENSES.md"):
        src = REPO / name
        if src.is_file():
            shutil.copy2(src, legal / src.name)
    third_party = REPO / "licenses/third-party"
    if third_party.is_dir():
        shutil.copytree(third_party, legal / "third-party", dirs_exist_ok=True)
    for info in venv_site.glob("*.dist-info"):
        if info.name.lower().startswith(("pyside6", "shiboken6", "pyinstaller")):
            lic = info / "licenses"
            if lic.is_dir():
                shutil.copytree(lic, legal / info.name, dirs_exist_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", default=(REPO / "app/version.txt").read_text(encoding="utf-8").strip())
    parser.add_argument("--out", type=Path, default=REPO / "build/linux")
    parser.add_argument("--test", action="store_true", help="run engine tests while building")
    args = parser.parse_args()

    arch = ARCH_MAP[platform.machine()]
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)

    engine_out = out / "engine"
    cmd = [sys.executable, REPO / "scripts/build_platform.py", engine_out]
    if args.test:
        cmd.append("--test")
    run(*cmd)

    venv = out / "venv"
    venv_python = venv / "bin/python"
    if not venv_python.is_file():
        run(sys.executable, "-m", "venv", venv)
    run(venv_python, "-m", "pip", "install", "--index-url", "https://pypi.org/simple", "-r", REPO / "ui/requirements.txt")

    stage = out / "stage"
    shutil.rmtree(stage, ignore_errors=True)
    env = dict(os.environ, PYTHONHASHSEED="0", SOURCE_DATE_EPOCH="1735689600")
    run(
        venv_python,
        "-m",
        "PyInstaller",
        "--onedir",
        "--name",
        "Selene",
        "--distpath",
        stage,
        "--workpath",
        out / "pyinstaller-work",
        "--specpath",
        out / "pyinstaller-spec",
        REPO / "ui/main.py",
        env=env,
    )

    frozen = stage / "Selene"
    ensure_qt_plugins(venv_python, frozen / "_internal")
    strip_host_libs(frozen / "_internal")
    bundle_libopus(engine_out, frozen / "_internal")
    bundle_webengine_libs(frozen / "_internal")

    for qml in (REPO / "ui").glob("*.qml"):
        shutil.copy2(qml, frozen / qml.name)
    shutil.copytree(REPO / "ui/assets", frozen / "assets", dirs_exist_ok=True)
    shutil.copytree(engine_out / "runtime", frozen, dirs_exist_ok=True)
    (frozen / "build-id.txt").write_text(f"{args.version}-linux-{arch}\n", encoding="ascii")

    site_dir = Path(
        subprocess.check_output([str(venv_python), "-c", "import site; print(site.getsitepackages()[0])"], text=True).strip()
    )
    collect_licenses(site_dir, frozen)

    appdir = out / "Selene.AppDir"
    shutil.rmtree(appdir, ignore_errors=True)
    (appdir / "usr/lib").mkdir(parents=True)
    shutil.copytree(frozen, appdir / "usr/lib/selene", symlinks=True)
    (appdir / "usr/bin").mkdir(parents=True)
    (appdir / "usr/bin/Selene").symlink_to("../lib/selene/Selene")

    apprun = appdir / "AppRun"
    apprun.write_text(APPRUN, encoding="utf-8")
    apprun.chmod(0o755)
    (appdir / "Selene.desktop").write_text(DESKTOP, encoding="utf-8")
    icon = REPO / "ui/assets/icon/moonlight-256.png"
    shutil.copy2(icon, appdir / "selene.png")
    shutil.copy2(icon, appdir / ".DirIcon")

    tool_url, tool_hash = APPIMAGETOOL[arch]
    tool = out / f"appimagetool-{arch}.AppImage"
    fetch_verified(tool, tool_url, tool_hash)

    dist = REPO / "dist/linux" / args.version
    dist.mkdir(parents=True, exist_ok=True)
    image = dist / f"Selene-{args.version}-{arch}.AppImage"
    image.unlink(missing_ok=True)
    run(
        tool,
        "--appimage-extract-and-run",
        appdir,
        image,
        env=dict(os.environ, ARCH=arch),
    )
    print(f"Built AppImage: {image}", flush=True)


if __name__ == "__main__":
    main()
