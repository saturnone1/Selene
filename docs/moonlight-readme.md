> **Archived text.** This is the previous top-level README of this repository, kept for its packaging notes.
> The build and feature notes of the old Qt client were removed with it and remain on the [`archive/old-ui`](https://github.com/saturnone1/Selene/tree/archive/old-ui) branch. Links to "Downloads" and "Special Thanks" refer to the upstream Moonlight project, not to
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

## Windows installer packaging

Run `python scripts/validate-windows-runtime.py <deployment-directory>` to check
a staged folder; the installer build runs the same check.
It checks normal and delay-loaded PE imports for every shipped executable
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
additional redistribution files.

## Contribute
1. Fork us
2. Write code
3. Send Pull Requests

Check out our [website](https://moonlight-stream.org) for project links and information.
