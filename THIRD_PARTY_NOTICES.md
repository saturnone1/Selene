<!-- SPDX-License-Identifier: GPL-3.0-only -->
# Third-party notices

Selene is a modified version of [Moonlight (moonlight-qt)](https://github.com/moonlight-stream/moonlight-qt) and is
distributed under GPL-3.0-only (see [LICENSE](LICENSE) and [NOTICE](NOTICE)). It builds on, links to, or bundles the
third-party components below. Each component keeps its own license and copyright; those terms are not replaced by
this file. This list is an inventory for convenience and is not legal advice.

Exact pins: submodule commits are in the Git tree (see [.gitmodules](.gitmodules)); Rust crate versions are in
[engine/Cargo.lock](engine/Cargo.lock) with licenses listed in
[engine/THIRD_PARTY_LICENSES.md](engine/THIRD_PARTY_LICENSES.md).

License texts that could be fetched at the revision named in the file name are stored in
[licenses/third-party/](licenses/third-party). The "Verified" column says what was checked on 2026-12-26. Anything
marked "not verified" was not read, and **you must check it before you distribute a binary**.

## Source-level components (submodules and files in this repository)

| Component | Role | License | Verified |
|---|---|---|---|
| Moonlight (moonlight-qt), merged up to `f36f2c67` | The base of this program | GPL-3.0 | [LICENSE](LICENSE) is the unchanged GPL-3.0 text of the base project |
| moonlight-common-c at `8d3181d` (fork `saturnone1/moonlight-common-c`) | GameStream protocol library | GPL-3.0 | [text](licenses/third-party/moonlight-common-c-8d3181d_LICENSE.txt). Its own nested components (for example ENet and nanors) were not checked |
| qmdnsengine at `cecc695` (fork `saturnone1/qmdnsengine`) | mDNS host discovery | MIT | [text](licenses/third-party/qmdnsengine-cecb_LICENSE.txt) |
| SDL_GameControllerDB at `3fcd764` | Gamepad mapping database | zlib | [text](licenses/third-party/SDL_GameControllerDB-3fcd764_LICENSE) |
| mini-sps-patcher at `722bb75` | H.264 SPS patching helper | LGPL-2.1 | [text](licenses/third-party/mini-sps-patcher-722bb75_LICENSE). It builds with an h264bitstream copy; that copy's license was not read at the pinned revision |
| AntiHooking (in `AntiHooking/`) | Windows hooking protection | Part of Moonlight, GPL-3.0 | Taken from the upstream repository; no separate license file |
| Pretendard and Noto Sans KR fonts (`app/res/fonts/`, also `ui/assets/font.ttf`, which is Pretendard Variable) | Korean UI fonts | SIL Open Font License 1.1 as stated in their license files | [Pretendard](app/res/fonts/LICENSE-Pretendard.txt), [Noto Sans KR](app/res/fonts/LICENSE-NotoSansKR.txt). Bundled unmodified |
| Desktop and Steam cover images in `engine/src/workbench-art/` | Fallback application art | GPL-3.0 (copies of LizardByte Sunshine assets) | Origin as stated in `engine/src/workbench-art/README.md`; not independently re-checked |
| Rust crates of the `engine` crate | Workspace engine | 169 crates, each permissive or with a permissive option | [engine/THIRD_PARTY_LICENSES.md](engine/THIRD_PARTY_LICENSES.md). License texts are in each crate's source, not copied here |
| `ui/assets/intro.jpg`, `ui/assets/VideoBounds.js` | Prototype UI assets | Not stated in the repository | **Not verified.** Origin and license unknown |

## Libraries linked or bundled by the build

The qmake build ([app/app.pro](app/app.pro)) uses these through `pkg-config` or the prebuilt Windows and macOS
libraries that `setup-deps.ps1` / `setup-deps.py` download. The exact versions in a release build are not recorded
in this repository, so the license column is what the project itself declares, not what a given binary contains.

| Component | Role | License | Verified |
|---|---|---|---|
| Qt 6 (core, quick, network, quickcontrols2, svg, widgets, qml) | UI framework | Qt offers LGPL-3.0, GPL-2.0/3.0 and a commercial license; most modules are under LGPL-3.0 | [LGPL-3.0 text](licenses/third-party/Qt-LGPL-3.0.txt) (from qtbase). Which Qt version and modules a binary contains was not verified. If you ship Qt DLLs, the LGPL requires a notice, the license text, and a way for users to replace the library |
| SDL2 and SDL2_ttf | Video, audio, input | zlib | [text](licenses/third-party/SDL-release-2.32.0_LICENSE.txt) (SDL 2.32.0). SDL2_ttf and any SDL2-compat/SDL3 runtime were not checked |
| FFmpeg (libavcodec, libavutil, libswscale) | Video decoding | LGPL-2.1-or-later, or GPL-2.0-or-later depending on how it was built | [LICENSE.md](licenses/third-party/FFmpeg-n8.1.2_LICENSE.md), [LGPL-2.1](licenses/third-party/FFmpeg-n8.1.2_COPYING.LGPLv2.1), [GPL-2.0](licenses/third-party/FFmpeg-n8.1.2_COPYING.GPLv2) at tag n8.1.2. The Windows packaging pins (`scripts/ffmpeg-9.1-x64.json`) the `avcodec-63`, `avformat-63`, `avutil-61`, `swscale-10` and `dav1d` DLLs from moonlight-qt-deps v27, plus a static `ffmpeg.exe` taken from an FFmpeg-Builds archive named `win64-lgpl-9.1` (an LGPL build by its name; its `LICENSE.txt` was not read here). **The configure options and license files of the moonlight-qt-deps v27 DLLs were not verified**, so whether they are LGPL or GPL is not known, and the license texts above are for tag n8.1.2, not 9.1. `engine/bin/LICENSE-FFmpeg.txt` is only a short note |
| OpenSSL | TLS, pairing crypto | Apache-2.0 for OpenSSL 3.x | [engine/bin/LICENSE-OpenSSL.txt](engine/bin/LICENSE-OpenSSL.txt). The OpenSSL version in a binary was not verified |
| Opus | Audio codec | BSD-3-Clause | [engine/bin/LICENSE-Opus.txt](engine/bin/LICENSE-Opus.txt) |
| libplacebo (optional Vulkan renderer) | Video rendering | LGPL-2.1-or-later | [text](licenses/third-party/libplacebo-v7.349.0_LICENSE) (v7.349.0). The version actually linked was not verified |
| expat, libva, libvdpau, libdrm, Wayland and X11 client libraries (Linux), mDNS crate `mdns-sd` | Platform support | Their own licenses | `mdns-sd`: [engine/bin/LICENSE-mdns-sd.txt](engine/bin/LICENSE-mdns-sd.txt). The others were **not verified** |
| PySide6, Qt WebEngine, PyInstaller (used by `Build.ps1` for the Python-based `ui/` launcher on Windows) | Prototype UI runtime | PySide6 and Qt WebEngine are LGPL-3.0 or GPL based; PyInstaller is GPL-2.0 with a bootloader exception | **Not verified** for the packaged output. Qt WebEngine also contains Chromium and its own third-party licenses |
| Windows prebuilt dependency set from `setup-deps.ps1` | Qt-independent libraries for Windows builds | Mixed | **Not verified** what the downloaded archive contains or its license files |
| Microsoft Visual C++ Redistributable (bundled by the WiX bundle) | C++ runtime | Microsoft redistribution terms | Not verified; see the bundle project |

## What this means for a binary you distribute

- Ship the top-level [LICENSE](LICENSE), [NOTICE](NOTICE), this file, [engine/THIRD_PARTY_LICENSES.md](engine/THIRD_PARTY_LICENSES.md)
  and the license texts of the libraries inside your binary.
- Provide the corresponding source (this repository at the built revision and its submodules) as GPL section 6 requires.
- For FFmpeg, Qt and libplacebo, follow the LGPL or GPL terms that match how your copy was built.
- Selene does not claim to be an official Moonlight release, and uses its own name and icon.
