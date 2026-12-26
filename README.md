<div align="center">
  <img src="branding/selene/selene-512.png" alt="Selene icon" width="160">
  <h1>Selene</h1>
  <h4>A Moonlight game and desktop streaming client with a multi-host workspace, for closed networks.</h4>
  <p><a href="README.md">English</a> | <a href="README.ko.md">한국어</a></p>
</div>

> [!IMPORTANT]
> **Selene is an unofficial fork of [Moonlight (moonlight-qt)](https://github.com/moonlight-stream/moonlight-qt) by the
> Moonlight Game Streaming Project. It is not affiliated with, endorsed by, or supported by the Moonlight project or
> its authors.** It takes the Moonlight code, improves it, and publishes the result under the same license (GPL-3.0).
> Most of the code is still Moonlight's. If you want the official, supported client, use
> [moonlight-stream/moonlight-qt](https://github.com/moonlight-stream/moonlight-qt).
> Please do not report Selene problems to the upstream project.

## What is Selene?

Selene is a PC client for hosts that speak the GameStream protocol, such as [Sunshine](https://github.com/LizardByte/Sunshine).
It keeps the Moonlight client (pairing, host discovery, hardware video decoding, input) and adds a multi-host
workspace window, text clipboard exchange, Korean interface text with bundled fonts, and Windows packaging scripts
aimed at machines without internet access. The program keeps Moonlight's internal names, protocol, executable name
(`Moonlight.exe`) and settings paths, so existing pairings and settings keep working.

## Screenshots

These are the real multi-session workspace screens from `ui/` (Qt Quick, `ui/Main.qml`), rendered off-screen without any
change to the UI code. The engine library that normally feeds this interface was not available on the machine used for
this README, so a throwaway script (kept outside this repository) supplied stand-in content:

- four made-up PCs on documentation-only addresses (`192.0.2.x`),
- **two PC panes that show original, drawn example screens** (a desktop and a code editor), not real remote video,
- **two web panes that load original example pages** (a product-docs page and a status dashboard, with fictional
  content) in the real embedded browser.

Layout, menus, buttons and texts are the real ones. No real host, address or device name appears.

| Studio: a web pane in focus, PC and web panes in the strip | Split: two PCs and two web pages on one stage |
|---|---|
| ![Studio](docs/images/selene-studio-en.png) | ![Split](docs/images/selene-split-en.png) |

| Quick layout menu, opened from the top edge | Add a screen: connect a web UI or a PC |
|---|---|
| ![Quick layout menu](docs/images/selene-menu-en.png) | ![Add a screen](docs/images/selene-add-web-en.png) |

| Layout: 1 to 9 panes, source assignment, swap | Layout edit: drag the dividers to resize |
|---|---|
| ![Layout](docs/images/selene-layout-en.png) | ![Layout edit](docs/images/selene-layout-edit-en.png) |

| Devices: registered PCs, search, status check, LAN scan |
|---|
| ![Devices](docs/images/selene-devices-en.png) |

Not shown: live remote video, the pane move handles on the stage (a separate edge overlay that the off-screen capture does
not include), and the Qt Widgets workspace window of the `app/` client. In the layout page, web panes show a placeholder
icon instead of the page, as the UI does. Korean screenshots are in the [Korean README](README.ko.md). Some labels are Korean
in every language because the translation tables were never completed for them.

## Highlights

Each item below was checked against the source in this repository.

- **Multi-session workspace UI** (`ui/Main.qml`, started by `ui/main.py`). One window with five pages: **Studio** (one pane
  in focus with a strip of the others and previous/next buttons), **Split** (all panes on a stage, with an edge menu for quick
  layouts), **Devices** (registered PCs, search, check all, LAN scan, add PC, add screen, file and text transfer),
  **Layout** (1 to 9 panes, drag or two-click swap preview, source assignment as PC or web (each pane can show a Sunshine/GameStream PC or a web page; web panes and PC panes can be open together), ratio resize, quick swap,
  apply and undo) and **Settings**. Panes can be detached into their own window, and input is directed to one chosen pane.
  Needs the Rust `engine/` library (`moon151.dll`); `Build.ps1` packages it as the Windows `Moonlight.exe`.
- **Multi-host workspace window in the Qt client** (`app/workspace/`, Qt Widgets). Open it with the workspace button in the
  main window or the command line `workspace` action. It has saved layouts (presets), JSON export and import,
  optional auto-connect when opened, reconnect handling, and a host manager with discovery and connection-timing settings.
- **Text clipboard exchange** between this PC and the active streaming session (`app/streaming/clipboardsync.cpp`),
  with a setting to turn it off. Only UTF-8 plain text up to 1 MiB is exchanged. The host must support it; the notes in
  [docs/moonlight-readme.md](docs/moonlight-readme.md) say this needs a matching Sunshine build, which was not tested here.
- **Korean interface text** in the main window, settings and workspace, and bundled Pretendard and Noto Sans KR fonts
  (SIL OFL, `app/res/fonts/`).
- **No update or Discord buttons** in the main window (`app/gui/main.qml`). The upstream main window has them.
- **Windows packaging for offline machines.** `scripts/ffmpeg_runtime.py` checks the pinned FFmpeg 9.1 runtime files by
  SHA-256, `scripts/validate-windows-runtime.py` checks the deployment folder for missing runtime DLLs, and
  `scripts/Test-MoonlightMsi.ps1` checks the built MSI. Whether the result works with no network at all has not been tested.
- **A Rust crate in `engine/`** (`moonlight-workspace`, library `moon151` and a command-line tool) behind the `ui/` workspace.
  `Build.ps1` requires `moon151.dll`. The `app/` Qt client's streaming core is still moonlight-common-c and FFmpeg.
- **Everything else from Moonlight is kept.** No upstream file was deleted in this fork (compared with upstream
  revision `f36f2c67`). Hardware-accelerated decoding, H.264/HEVC/AV1, HDR, surround sound, gamepad support and the
  other client features come from Moonlight; see the upstream project for details.

## Selene compared with Moonlight

| Area | Moonlight (upstream) | Selene |
|---|---|---|
| Name, icon | Moonlight | Selene (window titles, workspace UI and window, Windows file properties, installer product name, Korean strings, icon) |
| Several hosts at once | One stream per client window | Multi-session workspace UI (studio, split, devices, layout pages) and a workspace window in the Qt client |
| Text clipboard exchange | Not in the upstream client | Setting-controlled plain-text exchange with the active session |
| Interface language | Translations through Weblate | Same translations plus Korean text in the added screens and bundled Korean fonts |
| Update and Discord buttons | Present in the main window | Removed from the main window |
| Windows packaging | Upstream scripts | Plus FFmpeg runtime SHA-256 checks, runtime validation, MSI check script |
| Rust code | None | `engine/` crate, built by `Build.ps1` |
| Core client and decoders | Maintained upstream | Same code base, merged with upstream `f36f2c67` (2026-12-25) |
| Support and releases | Moonlight project, official | None from the Moonlight project. Provided as-is by this fork, and no release has been published yet |
| License | GPL-3.0 | GPL-3.0-only, same LICENSE, upstream notices kept |

"Not in the upstream client" and "None" mean not found in the upstream source at the compared revision. Selene does
not claim better streaming speed, quality or latency than Moonlight, because that has not been measured here.

## Install and build

Selene is built from source. This repository has no releases yet, so there is no ready-made installer to link to.
If a release is added later, it is built from the matching source revision (see the license section below).

1. Clone with submodules: `git clone --recurse-submodules https://github.com/saturnone1/Moonlight.git`
2. Follow the per-platform requirements and steps in [docs/moonlight-readme.md](docs/moonlight-readme.md#building)
   (the earlier README, kept unchanged apart from a note). For Windows that means Qt 6.11 with the MSVC kit,
   Visual Studio, `setup-deps.ps1`, then `qmake` or `scripts\build-arch.bat`. For macOS, Qt 6.11, Xcode and
   `setup-deps.py`. For Linux, the packages listed there.
3. Windows workspace build with the pinned FFmpeg runtime: `Build.ps1 -FFmpegDir <directory>` (see the packaging section
   of that document). It needs `engine/bin/moon151.dll`, built from `engine/`.
4. Run the tests: `tests/workspace`, `tests/clipboard` and `tests/localhostguard` are qmake test projects (their READMEs
   explain how), `tests/runtime` holds Python tests for the installer staging, and `engine/` has Rust tests
   (`cargo test`). They were not run for this README change.
5. Pair with a host through the PC list, then start a stream.

## License, notices and source offer

- Selene is licensed under **GPL-3.0-only**. The [LICENSE](LICENSE) file is unchanged, and the upstream copyright and
  license notices are kept. [NOTICE](NOTICE) states what was modified and where the changes are recorded.
- Files written for this fork carry an SPDX `GPL-3.0-only` header and a copyright line.
- Third-party components and their licenses are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md),
  [engine/THIRD_PARTY_LICENSES.md](engine/THIRD_PARTY_LICENSES.md) and [licenses/third-party/](licenses/third-party).
  Several licenses (for example the FFmpeg build options and the Qt version in a binary) could not be verified and are
  marked as such; check them before you distribute a binary.
- **Source offer.** If you receive or distribute a Selene binary, the corresponding source is the Git revision it was built
  from in https://github.com/saturnone1/Moonlight, including the submodules listed in `.gitmodules`. Anyone who distributes
  a binary must provide that source as described in section 6 of the GPL. This repository has no automation that adds
  the source to a binary package.
- Selene is not an official Moonlight release. "Moonlight" and its logo belong to their owners, and Selene uses its own
  name and icon. This is not legal advice.

The earlier README, with the original build and packaging notes, is kept as [docs/moonlight-readme.md](docs/moonlight-readme.md).
