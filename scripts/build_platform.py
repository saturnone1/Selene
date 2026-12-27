# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Build the engine runtime for Linux and macOS from pinned inputs.

Writes OUT/runtime (engine library, command line tool, FFmpeg, SDL3, licences) and
OUT/tests/test_host. Windows x64 keeps scripts/build-selene.ps1.
"""
import argparse
import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tarfile
import urllib.request

REPO = Path(__file__).resolve().parents[1]
MACHINE = {"x86_64": "x64", "AMD64": "x64", "aarch64": "arm64", "arm64": "arm64"}[platform.machine()]
OPUS = ("https://downloads.xiph.org/releases/opus/opus-1.5.2.tar.gz",
        "65c1d2f78b9f2fb20082c38cbe47c951ad5839345876e46941612ee87f9a7ce1")
SDL = ("https://github.com/libsdl-org/SDL/releases/download/release-3.4.22/SDL3-3.4.22.tar.gz",
       "60311d7eb782ba4db8dcf29c01c25e04071973a464a31dd96016dcdbe3ec9427")
# Month-end BtbN builds stay published; daily builds are removed after about two weeks.
BTBN = "https://github.com/BtbN/FFmpeg-Builds/releases/download/autobuild-2026-11-30-12-45/ffmpeg-n9.1-7-gb19b76de55-"
FFMPEG = {
    ("linux", "x64"): (BTBN + "linux64-lgpl-9.1.tar.xz",
                       "bf268ec74d429d326b1aabcce78012d463f383ada0a2d1c438f9343a753cb1d6"),
    ("linux", "arm64"): (BTBN + "linuxarm64-lgpl-9.1.tar.xz",
                         "73e935cda863b75a3b6d7ff9e4ce69c6a07620de345f6bca4d4a1052ae011f34"),
}


def run(*command, **options):
    print("+", *command, flush=True)
    subprocess.run([str(part) for part in command], check=True, **options)


def fetch(work, name, source):
    """Download, verify and unpack one archive. Return its single top directory."""
    url, digest = source
    archive = work / url.rsplit("/", 1)[-1]
    if not archive.exists():
        with urllib.request.urlopen(url) as reply, archive.open("wb") as file:
            shutil.copyfileobj(reply, file)
    if hashlib.sha256(archive.read_bytes()).hexdigest() != digest:
        archive.unlink()
        raise RuntimeError(f"Hash mismatch: {url}")
    folder = work / name
    shutil.rmtree(folder, ignore_errors=True)
    with tarfile.open(archive) as tar:
        tar.extractall(folder, filter="data")
    top, = folder.iterdir()
    return top


def opus(work):
    source = fetch(work, "opus", OPUS)
    run("./configure", "--disable-shared", "--enable-static", "--with-pic", "--disable-doc",
        "--disable-extra-programs", cwd=source)
    run("make", f"-j{os.cpu_count()}", cwd=source)
    return source


def sdl(work, runtime):
    """Build SDL3 with its controller parts only and put the library beside the engine."""
    source, build = fetch(work, "sdl", SDL), work / "sdl-build"
    shutil.rmtree(build, ignore_errors=True)
    off = ("STATIC", "TEST_LIBRARY", "TESTS", "EXAMPLES", "INSTALL", "AUDIO", "VIDEO", "GPU", "RENDER", "CAMERA",
           "DIALOG", "TRAY", "DBUS", "IBUS", "LIBURING", "HIDAPI_LIBUSB")
    run("cmake", "-S", source, "-B", build, "-DCMAKE_BUILD_TYPE=Release", "-DSDL_SHARED=ON",
        "-DSDL_UNIX_CONSOLE_BUILD=ON", "-DCMAKE_OSX_DEPLOYMENT_TARGET=14.0", *(f"-DSDL_{name}=OFF" for name in off))
    if sys.platform == "linux":
        config = next(build.glob("**/SDL_build_config.h")).read_text()
        for name in ("HAVE_LIBUDEV_H 1", "SDL_JOYSTICK_LINUX 1", "SDL_JOYSTICK_HIDAPI 1"):
            if f"#define {name}" not in config:
                raise RuntimeError(f"SDL3 was configured without {name}. Is libudev-dev installed?")
    run("cmake", "--build", build, "--config", "Release", "--parallel", str(os.cpu_count()))
    built, name = ("libSDL3.0.dylib", "libSDL3.dylib") if sys.platform == "darwin" else ("libSDL3.so.0", "libSDL3.so.0")
    shutil.copy2((build / built).resolve(), runtime / name)
    return runtime / name


def engine_environment(work):
    source = opus(work)
    flags = f"-L native={source / '.libs'} {os.environ.get('RUSTFLAGS', '')}".strip()
    return dict(os.environ, RUSTFLAGS=flags, CARGO_TARGET_DIR=str(work / "target")), source


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    parser.add_argument("--test", action="store_true", help="run the engine tests as well")
    args = parser.parse_args()
    out = args.out.resolve()
    work = out / "work"
    work.mkdir(parents=True, exist_ok=True)
    runtime = out / "runtime"
    shutil.rmtree(runtime, ignore_errors=True)
    runtime.mkdir()
    (out / "tests").mkdir(exist_ok=True)
    env, opus_source = engine_environment(work)
    env["MOONLIGHT_SDL"] = str(sdl(work, runtime))
    cargo = ["cargo"]
    engine = ["--manifest-path", REPO / "engine/Cargo.toml", "--release", "--locked"]
    source = FFMPEG.get((sys.platform, MACHINE))
    if source:
        ffmpeg = fetch(work, "ffmpeg", source)
        shutil.copy2(ffmpeg / "bin/ffmpeg", runtime)
        shutil.copy2(ffmpeg / "LICENSE.txt", runtime / "LICENSE-FFmpeg.txt")
        env["MOONLIGHT_FFMPEG"] = str(runtime / "ffmpeg")
    if args.test:
        run(*cargo, "test", *engine, "--lib", "--tests", "--example", "moon151", env=env)
        if source:  # The pinned FFmpeg must decode HEVC, AV1, 4:4:4 and HDR10.
            run(*cargo, "test", *engine, "--lib", "--", "--ignored", env=env)
    run(*cargo, "build", *engine, "--example", "moon151", "--example", "test_host",
        "--bin", "moonlight-workspace", env=env)
    built = work / "target/release"
    library = "libmoon151.dylib" if sys.platform == "darwin" else "libmoon151.so"
    shutil.copy2(built / "examples" / library, runtime)
    shutil.copy2(built / "moonlight-workspace", runtime / "moon151-cli")
    shutil.copy2(built / "examples/test_host", out / "tests")
    for path in (REPO / "engine/bin").glob("LICENSE-*.txt"):
        if path.name != "LICENSE-FFmpeg.txt":
            shutil.copy2(path, runtime)
    shutil.copy2(opus_source / "COPYING", runtime / "LICENSE-Opus.txt")


if __name__ == "__main__":
    main()
