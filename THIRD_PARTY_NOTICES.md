<!-- SPDX-License-Identifier: GPL-3.0-only -->
# Third-party notices

Selene is a modified version of [Moonlight (moonlight-qt)](https://github.com/moonlight-stream/moonlight-qt) and is
distributed under GPL-3.0-only (see [LICENSE](LICENSE) and [NOTICE](NOTICE)). It builds on, links to, or bundles the
third-party components below. Each component keeps its own license and copyright; those terms are not replaced by
this file. This list is an inventory for convenience and is not legal advice.

Exact pins: Rust crate versions are in
[engine/Cargo.lock](engine/Cargo.lock) with licenses listed in
[engine/THIRD_PARTY_LICENSES.md](engine/THIRD_PARTY_LICENSES.md).

License texts that could be fetched at the revision named in the file name are stored in
[licenses/third-party/](licenses/third-party). The "Verified" column says what was checked on 2026-12-26. Anything
marked "not verified" was not read, and **you must check it before you distribute a binary**.

## Source-level components (files in this repository)

| Component | Role | License | Verified |
|---|---|---|---|
| Moonlight (moonlight-qt), merged up to `f36f2c67` | The project this program is derived from | GPL-3.0 | [LICENSE](LICENSE) is the unchanged GPL-3.0 text of the base project |
| Pretendard and Noto Sans KR fonts (`app/res/fonts/`, also `ui/assets/font.ttf`, which is Pretendard Variable) | Korean UI fonts | SIL Open Font License 1.1 as stated in their license files | [Pretendard](app/res/fonts/LICENSE-Pretendard.txt), [Noto Sans KR](app/res/fonts/LICENSE-NotoSansKR.txt). Bundled unmodified |
| Desktop and Steam cover images in `engine/src/workbench-art/` | Fallback application art | GPL-3.0 (copies of LizardByte Sunshine assets) | Origin as stated in `engine/src/workbench-art/README.md`; not independently re-checked |
| Rust crates of the `engine` crate | Workspace engine | 169 crates, each permissive or with a permissive option | [engine/THIRD_PARTY_LICENSES.md](engine/THIRD_PARTY_LICENSES.md). License texts are in each crate's source, not copied here |
| `engine/assets/gamecontrollerdb*.txt` | Windows, Linux and macOS gamepad mappings (from [SDL_GameControllerDB](https://github.com/mdqinc/SDL_GameControllerDB)) | Zlib | [SDL_GameControllerDB license](licenses/third-party/SDL_GameControllerDB-3fcd764_LICENSE) |
| `ui/assets/intro.jpg`, `ui/assets/VideoBounds.js` | Prototype UI assets | Not stated in the repository | **Not verified.** Origin and license unknown |

The old Qt client and the components only it used (moonlight-common-c, qmdnsengine, SDL_GameControllerDB, mini-sps-patcher, AntiHooking,
SDL2, libplacebo) are no longer on this branch. Their sources are on the [`archive/old-ui`](https://github.com/saturnone1/Selene/tree/archive/old-ui) branch, and their
license texts stay in [licenses/third-party/](licenses/third-party) for binaries built from earlier revisions.

## Libraries linked or bundled by the build

`scripts/build-selene.ps1` downloads the pinned native libraries and `ui/requirements.txt` pins the Python packages. The license column
is what each project itself declares, not what a given binary was checked to contain.

| Component | Role | License | Verified |
|---|---|---|---|
| Qt 6 (through PySide6) | UI framework | Qt offers LGPL-3.0, GPL-2.0/3.0 and a commercial license; most modules are under LGPL-3.0 | [LGPL-3.0 text](licenses/third-party/Qt-LGPL-3.0.txt) (from qtbase). Which Qt version and modules a binary contains was not verified. If you ship Qt DLLs, the LGPL requires a notice, the license text, and a way for users to replace the library |
| FFmpeg (libavcodec, libavutil, libswscale) | Video decoding | LGPL-2.1-or-later, or GPL-2.0-or-later depending on how it was built | [LICENSE.md](licenses/third-party/FFmpeg-n8.1.2_LICENSE.md), [LGPL-2.1](licenses/third-party/FFmpeg-n8.1.2_COPYING.LGPLv2.1), [GPL-2.0](licenses/third-party/FFmpeg-n8.1.2_COPYING.GPLv2) at tag n8.1.2. The Windows packaging pins (`scripts/ffmpeg-9.1-x64.json`) the `avcodec-63`, `avformat-63`, `avutil-61`, `swscale-10` and `dav1d` DLLs from moonlight-qt-deps v27, plus a static `ffmpeg.exe` taken from an FFmpeg-Builds archive named `win64-lgpl-9.1` (an LGPL build by its name; its `LICENSE.txt` was not read here). **The configure options and license files of the moonlight-qt-deps v27 DLLs were not verified**, so whether they are LGPL or GPL is not known, and the license texts above are for tag n8.1.2, not 9.1. `engine/bin/LICENSE-FFmpeg.txt` is only a short note |
| OpenSSL | TLS, pairing crypto | Apache-2.0 for OpenSSL 3.x | [engine/bin/LICENSE-OpenSSL.txt](engine/bin/LICENSE-OpenSSL.txt). The OpenSSL version in a binary was not verified |
| Opus | Audio codec | BSD-3-Clause | [engine/bin/LICENSE-Opus.txt](engine/bin/LICENSE-Opus.txt) |
| mDNS crate `mdns-sd` | Host discovery | Its own license | [engine/bin/LICENSE-mdns-sd.txt](engine/bin/LICENSE-mdns-sd.txt) |
| PySide6, Qt WebEngine, PyInstaller (used by `Build.ps1` for the Python-based `ui/` launcher on Windows) | Prototype UI runtime | PySide6 and Qt WebEngine are LGPL-3.0 or GPL based; PyInstaller is GPL-2.0 with a bootloader exception | **Not verified** for the packaged output. Qt WebEngine also contains Chromium and its own third-party licenses |
| SDL3 (Windows: `SDL3.dll` from moonlight-qt-deps v27; Linux and macOS: built from the 3.4.22 source release) | Gamepad input, rumble, sensors and LEDs | Zlib | [engine/bin/LICENSE-SDL3.txt](engine/bin/LICENSE-SDL3.txt). Loaded at run time beside the engine library; bundled by `scripts/build-selene.ps1` and `scripts/build_platform.py` |
| moonlight-qt-deps v27 `Windows-x64.zip`, from `scripts/build-selene.ps1` | FFmpeg, dav1d, OpenSSL, Opus and SDL3 DLLs | Mixed | **Not verified** what the downloaded archive contains or its license files |
| Microsoft Visual C++ Redistributable (DLLs copied into the package) | C++ runtime | Microsoft redistribution terms | Not verified |

## What this means for a binary you distribute

- Ship the top-level [LICENSE](LICENSE), [NOTICE](NOTICE), this file, [engine/THIRD_PARTY_LICENSES.md](engine/THIRD_PARTY_LICENSES.md)
  and the license texts of the libraries inside your binary.
- Provide the corresponding source (this repository at the built revision) as GPL section 6 requires.
- For FFmpeg and Qt, follow the LGPL or GPL terms that match how your copy was built.
- Selene does not claim to be an official Moonlight release, and uses its own name and icon.
