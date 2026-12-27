# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Build and package Selene as an unsigned macOS .app bundle (Apple Silicon or Intel).

Produces dist/macos/<version>/Selene-<version>-macos-<arch>.zip containing Selene.app
with a self-contained LGPL FFmpeg (VideoToolbox + static libdav1d), Rust engine,
and frozen PySide6 UI. Signing and notarisation are intentionally omitted.
"""
import argparse
import importlib.util
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

REPO = Path(__file__).resolve().parents[1]
DAV1D = (
    "https://downloads.videolan.org/pub/videolan/dav1d/1.5.1/dav1d-1.5.1.tar.xz",
    "401813f1f89fa8fd4295805aa5284d9aed9bc7fc1fdbe554af4292f64cbabe21",
)
FFMPEG_SRC = (
    "https://ffmpeg.org/releases/ffmpeg-9.1.tar.xz",
    "1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433",
)


def load_build_platform():
    spec = importlib.util.spec_from_file_location("build_platform", REPO / "scripts/build_platform.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def build_ffmpeg(bp, work, runtime):
    """Build a minimal self-contained LGPL FFmpeg with VideoToolbox and static dav1d."""
    prefix = work / "deps"
    prefix.mkdir(parents=True, exist_ok=True)
    jobs = str(os.cpu_count() or 4)
    min_os = "-mmacosx-version-min=14.0"

    dav1d_src = bp.fetch(work, "dav1d", DAV1D)
    dav1d_build = work / "dav1d-build"
    shutil.rmtree(dav1d_build, ignore_errors=True)
    env = dict(os.environ, MACOSX_DEPLOYMENT_TARGET="14.0")
    bp.run(
        "meson",
        "setup",
        dav1d_build,
        dav1d_src,
        f"--prefix={prefix}",
        "--default-library=static",
        "--buildtype=release",
        "-Denable_tools=false",
        "-Denable_tests=false",
        "-Denable_examples=false",
        env=env,
    )
    bp.run("ninja", "-C", dav1d_build, "-j", jobs, "install", env=env)

    ff_src = bp.fetch(work, "ffmpeg-src", FFMPEG_SRC)
    ff_build = work / "ffmpeg-build"
    shutil.rmtree(ff_build, ignore_errors=True)
    ff_build.mkdir(parents=True)
    pkg_config = f"{prefix}/lib/pkgconfig:{os.environ.get('PKG_CONFIG_PATH', '')}".strip(":")
    ff_env = dict(env, PKG_CONFIG_PATH=pkg_config)
    bp.run(
        ff_src / "configure",
        f"--prefix={prefix}",
        "--disable-everything",
        "--disable-doc",
        "--disable-network",
        "--disable-avdevice",
        "--disable-programs",
        "--enable-ffmpeg",
        "--enable-protocol=pipe,file",
        "--enable-demuxer=h264,hevc,obu,rawvideo",
        "--enable-parser=h264,hevc,av1",
        "--enable-decoder=h264,hevc,av1,libdav1d,rawvideo",
        "--enable-hwaccel=h264_videotoolbox,hevc_videotoolbox,av1_videotoolbox",
        "--enable-videotoolbox",
        "--enable-libdav1d",
        "--enable-filter=scale,format,hwdownload",
        "--enable-encoder=rawvideo,wrapped_avframe",
        "--enable-muxer=rawvideo,null",
        "--enable-swscale",
        "--enable-avfilter",
        "--disable-autodetect",
        "--enable-zlib",
        "--pkg-config-flags=--static",
        f"--extra-cflags={min_os} -I{prefix}/include",
        f"--extra-ldflags={min_os} -L{prefix}/lib",
        cwd=ff_build,
        env=ff_env,
    )
    bp.run("make", f"-j{jobs}", "ffmpeg", cwd=ff_build, env=ff_env)
    shutil.copy2(ff_build / "ffmpeg", runtime / "ffmpeg")
    shutil.copy2(ff_src / "COPYING.LGPLv2.1", runtime / "LICENSE-FFmpeg.txt")
    shutil.copy2(dav1d_src / "COPYING", runtime / "LICENSE-dav1d.txt")


def verify_self_contained(binary):
    """Ensure built native binaries do not depend on Homebrew or /usr/local dylibs."""
    out = subprocess.check_output(["otool", "-L", str(binary)], text=True)
    bad = [
        line.strip()
        for line in out.splitlines()[1:]
        if "/opt/homebrew/" in line or "/usr/local/" in line
    ]
    if bad:
        raise RuntimeError(f"{binary.name} links non-system libraries:\n" + "\n".join(bad))


def make_icns(work):
    iconset = work / "Selene.iconset"
    shutil.rmtree(iconset, ignore_errors=True)
    iconset.mkdir(parents=True)
    icons = REPO / "ui/assets/icon"
    mapping = {
        "icon_16x16.png": "moonlight-16.png",
        "icon_16x16@2x.png": "moonlight-32.png",
        "icon_32x32.png": "moonlight-32.png",
        "icon_32x32@2x.png": "moonlight-64.png",
        "icon_128x128.png": "moonlight-128.png",
        "icon_128x128@2x.png": "moonlight-256.png",
        "icon_256x256.png": "moonlight-256.png",
    }
    for dst, src in mapping.items():
        shutil.copy2(icons / src, iconset / dst)
    icns = work / "Selene.icns"
    subprocess.run(["iconutil", "-c", "icns", str(iconset), "-o", str(icns)], check=True)
    return icns


def collect_licenses(venv_site, dest):
    legal = dest / "licenses"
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
    parser.add_argument("--out", type=Path, default=REPO / "build/macos")
    parser.add_argument("--test", action="store_true", help="run engine and FFmpeg decoder tests")
    args = parser.parse_args()

    bp = load_build_platform()
    arch = platform.machine()
    out = args.out.resolve()
    work = out / "work"
    work.mkdir(parents=True, exist_ok=True)
    runtime = out / "runtime"
    shutil.rmtree(runtime, ignore_errors=True)
    runtime.mkdir()
    (out / "tests").mkdir(exist_ok=True)

    build_ffmpeg(bp, work, runtime)
    verify_self_contained(runtime / "ffmpeg")

    env, opus_source = bp.engine_environment(work)
    env["MACOSX_DEPLOYMENT_TARGET"] = "14.0"
    env["MOONLIGHT_FFMPEG"] = str(runtime / "ffmpeg")
    sdl = bp.sdl(work, runtime)
    verify_self_contained(sdl)
    env["MOONLIGHT_SDL"] = str(sdl)
    engine = ["--manifest-path", REPO / "engine/Cargo.toml", "--release", "--locked"]
    if args.test:
        bp.run("cargo", "test", *engine, "--lib", "--tests", "--example", "moon151", env=env)
        bp.run("cargo", "test", *engine, "--lib", "--", "--ignored", env=env)
    bp.run(
        "cargo",
        "build",
        *engine,
        "--example",
        "moon151",
        "--example",
        "test_host",
        "--bin",
        "moonlight-workspace",
        env=env,
    )
    built = work / "target/release"
    shutil.copy2(built / "examples/libmoon151.dylib", runtime / "libmoon151.dylib")
    shutil.copy2(built / "moonlight-workspace", runtime / "moon151-cli")
    shutil.copy2(built / "examples/test_host", out / "tests/test_host")
    verify_self_contained(runtime / "libmoon151.dylib")
    for path in (REPO / "engine/bin").glob("LICENSE-*.txt"):
        if path.name != "LICENSE-FFmpeg.txt":
            shutil.copy2(path, runtime)
    shutil.copy2(opus_source / "COPYING", runtime / "LICENSE-Opus.txt")

    venv = out / "venv"
    venv_python = venv / "bin/python"
    if not venv_python.is_file():
        bp.run(sys.executable, "-m", "venv", venv)
    bp.run(
        venv_python,
        "-m",
        "pip",
        "install",
        "--index-url",
        "https://pypi.org/simple",
        "-r",
        REPO / "ui/requirements.txt",
    )

    icns = make_icns(work)
    stage = out / "stage"
    shutil.rmtree(stage, ignore_errors=True)
    py_env = dict(os.environ, PYTHONHASHSEED="0", SOURCE_DATE_EPOCH="1735689600")
    bp.run(
        venv_python,
        "-m",
        "PyInstaller",
        "--windowed",
        "--onedir",
        "--name",
        "Selene",
        "--osx-bundle-identifier",
        "com.selene.workspace",
        "--icon",
        icns,
        "--distpath",
        stage,
        "--workpath",
        out / "pyinstaller-work",
        "--specpath",
        out / "pyinstaller-spec",
        REPO / "ui/main.py",
        env=py_env,
    )

    app_bundle = stage / "Selene.app"
    macos_dir = app_bundle / "Contents/MacOS"
    if not (macos_dir / "Selene").is_file():
        raise RuntimeError(f"Expected macOS bundle executable under {macos_dir}")
    for qml in (REPO / "ui").glob("*.qml"):
        shutil.copy2(qml, macos_dir / qml.name)
    shutil.copytree(REPO / "ui/assets", macos_dir / "assets", dirs_exist_ok=True)
    shutil.copytree(runtime, macos_dir, dirs_exist_ok=True)
    (macos_dir / "build-id.txt").write_text(f"{args.version}-macos-{arch}\n", encoding="ascii")

    site_dir = Path(
        subprocess.check_output([str(venv_python), "-c", "import site; print(site.getsitepackages()[0])"], text=True).strip()
    )
    collect_licenses(site_dir, macos_dir)

    dist = REPO / "dist/macos" / args.version
    dist.mkdir(parents=True, exist_ok=True)
    archive = dist / f"Selene-{args.version}-macos-{arch}.zip"
    archive.unlink(missing_ok=True)
    bp.run("ditto", "-c", "-k", "--keepParent", app_bundle, archive)
    print(f"Built unsigned macOS app bundle: {archive}", flush=True)


if __name__ == "__main__":
    main()
