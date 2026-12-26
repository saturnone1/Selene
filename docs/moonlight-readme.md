> **Archived text.** This is the previous top-level README of this repository, moved here without other changes so that its
> build, packaging and feature notes are kept. Links to "Downloads" and "Special Thanks" refer to the upstream Moonlight project, not to
> Selene. The sentence below about modified source being included in a Windows release bundle was not verified for any
> bundle (this repository has no releases); see [NOTICE](../NOTICE) and the [README](../README.md) for the current source-offer terms.

# Moonlight PC

This repository is a modified fork of
[moonlight-stream/moonlight-qt](https://github.com/moonlight-stream/moonlight-qt).
Changes maintained here include the multi-host workspace, offline desktop UI,
clipboard handoff, and Windows packaging fixes (updated 2026-11-27).
The existing GNU GPL version 3 [LICENSE](LICENSE), upstream copyright notices,
and dependency licenses are retained. These modifications do not replace those
licenses or imply endorsement by the upstream project. Git history records the
individual changes; modified source is included with the Windows release bundle.

[Moonlight PC](https://moonlight-stream.org) is an open source PC client for NVIDIA GameStream and [Sunshine](https://github.com/LizardByte/Sunshine).

Moonlight also has mobile versions for [Android](https://github.com/moonlight-stream/moonlight-android) and [iOS](https://github.com/moonlight-stream/moonlight-ios).

You can follow development on our [Discord server](https://moonlight-stream.org/discord) and help translate Moonlight into your language on [Weblate](https://hosted.weblate.org/projects/moonlight/moonlight-qt/).

 [![Build](https://img.shields.io/github/actions/workflow/status/moonlight-stream/moonlight-qt/build.yml?branch=master)](https://github.com/moonlight-stream/moonlight-qt/actions/workflows/build.yml?query=branch%3Amaster)
 [![Downloads](https://img.shields.io/github/downloads/moonlight-stream/moonlight-qt/total)](https://github.com/moonlight-stream/moonlight-qt/releases)
 [![Translation Status](https://hosted.weblate.org/widgets/moonlight/-/moonlight-qt/svg-badge.svg)](https://hosted.weblate.org/projects/moonlight/moonlight-qt/)

## Features
 - Hardware accelerated video decoding on Windows, Mac, and Linux
 - H.264, HEVC, and AV1 codec support (AV1 requires Sunshine and a supported host GPU)
 - YUV 4:4:4 support (Sunshine only)
 - HDR streaming support
 - 7.1 surround sound audio support
 - 10-point multitouch support (Sunshine only)
 - Gamepad support with force feedback and motion controls for up to 16 players
 - Support for both pointer capture (for games) and direct mouse control (for remote desktop)
 - Support for passing system-wide keyboard shortcuts like Alt+Tab to the host
 
## Downloads
- [Windows, macOS, and Steam Link](https://github.com/moonlight-stream/moonlight-qt/releases)
- [Snap (for Ubuntu-based Linux distros)](https://snapcraft.io/moonlight)
- [Flatpak (for other Linux distros)](https://flathub.org/apps/details/com.moonlight_stream.Moonlight)
- [AppImage](https://github.com/moonlight-stream/moonlight-qt/releases)
- [Raspberry Pi 4 and 5](https://github.com/moonlight-stream/moonlight-docs/wiki/Installing-Moonlight-Qt-on-Raspberry-Pi-4)
- [Generic ARM 32-bit and 64-bit Debian packages](https://github.com/moonlight-stream/moonlight-docs/wiki/Installing-Moonlight-Qt-on-ARM%E2%80%90based-Single-Board-Computers) (not for Raspberry Pi)
- [Experimental RISC-V Debian packages](https://github.com/moonlight-stream/moonlight-docs/wiki/Installing-Moonlight-Qt-on-RISC%E2%80%90V-Single-Board-Computers)
- [NVIDIA Jetson and Nintendo Switch (Ubuntu L4T)](https://github.com/moonlight-stream/moonlight-docs/wiki/Installing-Moonlight-Qt-on-Linux4Tegra-(L4T)-Ubuntu)

### Nightly Builds
- [Downloads](https://nightly.link/moonlight-stream/moonlight-qt/workflows/build/master)

#### Special Thanks

[![Hosted By: Cloudsmith](https://img.shields.io/badge/OSS%20hosting%20by-cloudsmith-blue?logo=cloudsmith&style=flat-square)](https://cloudsmith.com)

Hosting for Moonlight's Debian and L4T package repositories is graciously provided for free by [Cloudsmith](https://cloudsmith.com).

## Building

### Windows Build Requirements
* Qt 6.11 SDK or later (earlier versions may work but are not officially supported)
* [Visual Studio 2026](https://visualstudio.microsoft.com/downloads/) (Community edition is fine)
* Select **MSVC** option during Qt installation. MinGW is not supported.
* [7-Zip](https://www.7-zip.org/) (only if building installers for non-development PCs)
* Graphics Tools (only if running debug builds)
  * Install "Graphics Tools" in the Optional Features page of the Windows Settings app.
  * Alternatively, run `dism /online /add-capability /capabilityname:Tools.Graphics.DirectX~~~~0.0.1.0` and reboot.

### macOS Build Requirements
* Qt 6.11 SDK or later (earlier versions may work but are not officially supported)
* Xcode 15 or later (earlier versions may work but are not officially supported)
* [create-dmg](https://github.com/sindresorhus/create-dmg) (only if building DMGs for use on non-development Macs)

### Linux/Unix Build Requirements
* Qt 6 is recommended, but Qt 5.12 or later is also supported (replace `qmake6` with `qmake` when using Qt 5).
* GCC or Clang
* FFmpeg 4.0 or later
* Install the required packages:
  * Debian/Ubuntu:
    * Base Requirements: `libegl1-mesa-dev libgl1-mesa-dev libopus-dev libsdl2-dev libsdl2-ttf-dev libssl-dev libavcodec-dev libavformat-dev libswscale-dev libva-dev libvdpau-dev libxkbcommon-dev wayland-protocols libdrm-dev libexpat1-dev`
    * Qt 6 (Recommended): `qt6-base-dev qt6-declarative-dev libqt6svg6-dev qt6-wayland qml6-module-qtquick-controls qml6-module-qtquick-templates qml6-module-qtquick-layouts qml6-module-qtqml-workerscript qml6-module-qtquick-window qml6-module-qtquick`
    * Qt 5: `qtbase5-dev qt5-qmake qtdeclarative5-dev qtquickcontrols2-5-dev qml-module-qtquick-controls2 qml-module-qtquick-layouts qml-module-qtquick-window2 qml-module-qtquick2 qtwayland5`
  * RedHat/Fedora (RPM Fusion repo required):
    * Base Requirements: `openssl-devel SDL2-devel SDL2_ttf-devel ffmpeg-devel libva-devel libvdpau-devel opus-devel pulseaudio-libs-devel alsa-lib-devel libdrm-devel expat-devel`
    * Qt 6 (Recommended): `qt6-qtsvg-devel qt6-qtdeclarative-devel`
    * Qt 5: `qt5-qtsvg-devel qt5-qtquickcontrols2-devel`
* Building the Vulkan renderer requires a `libplacebo-dev`/`libplacebo-devel` version of at least v7.349.0 and FFmpeg 6.1 or later.

### Steam Link Build Requirements
* [Steam Link SDK](https://github.com/ValveSoftware/steamlink-sdk) cloned on your build system
* STEAMLINK_SDK_PATH environment variable set to the Steam Link SDK path

**Steam Link Hardware Limitations**  
Moonlight builds for Steam Link are subject to hardware limitations of the Steam Link device:
* Maximum resolution: **1080p (1920x1080)**
* Maximum framerate: **60 FPS**
* Maximum video bitrate: **40 Mbps**
* **HDR streaming is not supported** on the original hardware

### Docker containers
If you want to use Docker for building, look at [this repo](https://github.com/cgutman/moonlight-packaging) containing canonical containers
for different architectures, which handle building deps and extra linking for you.

### Build Setup Steps
1. Install the latest Qt SDK (and optionally, the Qt Creator IDE) from https://www.qt.io/download
    * You can install Qt via Homebrew on macOS, but you will need to use `brew install qt --with-debug` to be able to create debug builds of Moonlight.
    * You may also use your Linux distro's package manager for the Qt SDK as long as the packages are Qt 5.12 or later.
    * This step is not required for building on Steam Link, because the Steam Link SDK includes Qt 5.14.
2. Download submodules and dependencies
    * Run `git submodule update --init --recursive` from within `moonlight-qt/`.
    * On Windows and macOS, you must also run `setup-deps.ps1` (Windows) or `setup-deps.py` (macOS).
    * Perform these steps each time you pull new changes from the Git repository.
3. Open the project in Qt Creator or build from qmake on the command line.
    * To build a binary for use on non-development machines, use the scripts in the `scripts` folder.
        * For portable Windows Qt builds use `scripts/build-arch.bat` from a Qt command prompt with 7-Zip on PATH. For the workspace installer see the packaging instructions below.
        * For macOS builds, use `scripts/generate-dmg.sh`. Execute this script from the root of the repository and ensure Qt's `bin` folder is in your `$PATH`.
        * For Steam Link builds, run `scripts/build-steamlink-app.sh` from the root of the repository.
    * To build from the command line for development use on macOS or Linux, run `qmake6 moonlight-qt.pro` then `make debug` or `make release`.
        * The final binary will be placed in `app/moonlight`.
    * To create an embedded build for a single-purpose device, use `qmake6 "CONFIG+=embedded" moonlight-qt.pro` and build normally.
        * This build will lack windowed mode, Discord/Help links, and other features that don't make sense on an embedded device.
        * For platforms with poor GPU performance, add `"CONFIG+=gpuslow"` to prefer direct KMSDRM rendering over GL/Vulkan renderers. Direct KMSDRM rendering can use dedicated YUV/RGB conversion and scaling hardware rather than slower GPU shaders for these operations.

## Workspace discovery and connection timing

The workspace's **호스트 관리 → 검색·연결 고급 시간 설정** controls address
resolution timeout and additional retries, transient host-readiness retry delay,
and streaming-process stop grace. Changes apply to new operations and are stored
in the normal portable/user settings. Discovery frequency is configured separately
beside **자동 네트워크 검색**. A grace period is a maximum wait: processes that
exit earlier do not wait for the remainder. Client recovery timing remains in
workspace common settings under **연결 복구 시간**.

## Text clipboard sharing

With a matching Sunshine build, plain text copied on either PC is shared with
the active streaming session. Use the normal **Ctrl+C / Ctrl+V** shortcuts;
**Shift+Insert** also waits for the remote clipboard update before pasting.
In a workspace, the selected pane shares text. When selection changes, the
previous pane finishes a read-only clipboard fetch before the new pane uploads
that text or releases a queued paste. Ctrl+C/Ctrl+X (also Ctrl+Insert/Shift+Delete)
retain the pending copy across a quick handoff. A final fetch also covers copies
made through a remote context menu. Other inactive panes do not poll.

Workspace **공통 설정 → 선택 화면과 텍스트 클립보드 공유** enables or disables
sharing immediately, including existing connections. It is enabled by default.
The legacy **Share text clipboard with the active session** setting applies to
new sessions. Initial connection and pane
selection without a pending handoff establish a baseline without replacing either existing clipboard.
An explicit paste sends the local text even if it was copied before selection.
The default poll interval is 300 ms, request timeout 2 seconds and transfer
deadline 5 seconds. Temporary request failures are retried within that deadline.
The workspace's **클립보드 전달 고급 설정** changes these values for new connections;
the transfer deadline is always at least one request timeout plus a poll interval.
Successful transfers release the queued paste immediately. At the deadline the
paste is cancelled, buffered modifier releases are preserved, and the workspace
shows a failure notice; press Ctrl+V to retry. If the source fetch failed, this
retry fetches from that original source again before uploading anything to the
destination. A new local clipboard change clears that retry source, including a
new copy whose text equals an older remote copy. Automatic pane handoffs cannot
supersede a pending explicit copy. Copy shortcuts buffered behind a
paste start their clipboard fetch only after their key reaches the host. A repeated
copy of identical host text may require the deadline because the host's content
revision does not change. Newer local copies are preserved during handoff.
Workspace copy results are published by the controller in monotonic copy-intent
order. Late replies from older panes cannot replace a newer copy, even if source
IPC messages arrive out of order. A handoff before the initial baseline uses the
source's fresh clipboard read instead of silently discarding that text.

Only valid UTF-8 plain text up to 1 MiB is exchanged. Files, images and rich-text
formats are not transferred. The host must run the updated Sunshine build, with
keyboard input enabled and access to the interactive desktop clipboard. Linux
hosts need `xclip` for X11 or `wl-clipboard` for Wayland. Older hosts retain the
existing input behavior without clipboard sharing. This feature uses the paired
host's HTTPS connection and does not require another listening port.

### Windows installer packaging

When packaging with SDL2-compat, include the matching `SDL3.dll` beside
`SDL2.dll`. SDL2-compat loads SDL3 at runtime, so checking only the executable's
PE import table does not detect this dependency. A missing SDL3 runtime causes
the startup error `Failed loading SDL3 library`. Check dynamically loaded
dependencies as well as normal DLL imports before publishing an installer.
Run `python scripts/validate-windows-runtime.py <deployment-directory>` before
packaging. It rejects missing/empty SDL runtime files and missing Qt 6 TLS plugins,
including the SDL3 dependency that a PE import-only scan cannot see.
It also checks normal and delay-loaded PE imports for every shipped executable
and plugin, including the VC++ runtime. The configurable
`scripts/windows-system-dlls.json` describes the target Windows inbox libraries;
validation does not assume that the packaging computer's installed DLLs exist
on the target.

The x64 workspace client needs the FFmpeg 9.1 runtime listed in
`scripts/ffmpeg-9.1-x64.json`: the `avcodec-63`, `avformat-63`, `avutil-61`,
`swscale-10` and `dav1d` DLLs exactly as shipped in moonlight-qt-deps `v27`
(`Windows-x64.zip`, SHA-256 `7ddf7857275f602fe342854a5ef458d0bddbca7a6dc409d266475149dff2ef59`),
and the static LGPL `ffmpeg.exe` plus `LICENSE.txt` from FFmpeg-Builds release
`autobuild-2026-12-25-12-42` (`ffmpeg-n9.1-60-g6e8d120833-win64-lgpl-9.1.zip`,
SHA-256 `d5e00fd4e4ff56d89d58b8b211c54a3dd675a8b1214c50efbdce97b55036610c`, listed in that
release's `checksums.sha256`). moonlight-qt-deps does not ship `ffmpeg.exe`. Keep
the files together. Supply this directory to
`Build.ps1 -FFmpegDir <directory>` (default `engine/bin`). Staging and
finalization check every SHA-256. To repair a release from a verified copy,
run `python scripts/ffmpeg_runtime.py dist --source <directory>`.

Run `pwsh ./scripts/build-selene.ps1 -Version 6.2.0` from a Windows x64
checkout with Python 3.13, Rust MSVC, Visual Studio C++ and .NET installed.
This downloads hash-checked dependencies and WiX, builds the locked Rust
engine and PyInstaller workspace, then embeds the validated MSI in
`dist/windows/6.2.0/Selene-6.2.0-windows-x64.exe`. Distribute the EXE.
The shortcut starts `Selene.exe --mode default --offline-start`. The x64
runtime requires Windows media components (Media Feature Pack on N editions).

For an existing build, run
`python scripts/build-windows-installers.py 6.2.0 Moonlight --workspace-root . --moonlight-dir builds/<id>/Selene --wix .build-tools/wix/tools/net6.0/any/wix.exe --wix-extensions .build-tools`.
The internal product key remains Moonlight. The default input is repository
`dist`. Use `--crt-dir`, `--runtime-dir` and `--runtime-license-dir` for
additional redistribution files. No Qt installation selects another UI.
The separate Qt PC/app lists are available in portable Qt builds only.

## Contribute
1. Fork us
2. Write code
3. Send Pull Requests

Check out our [website](https://moonlight-stream.org) for project links and information.
