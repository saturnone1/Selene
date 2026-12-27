# Selene features, comparison and build details

[한국어](features.ko.md) | [README](../README.md) | [Architecture](architecture.md)

The longer material from the README. The old Qt client (`Moonlight.exe`, `app/`) is no longer on this branch; its sources are on
[`archive/old-ui`](https://github.com/saturnone1/Selene/tree/archive/old-ui).

## Highlights

Each item below was checked against the source in this repository.

- **Multi-session workspace UI** (`ui/Main.qml`, started by `ui/main.py`). One window with five pages: **Studio** (one pane
  in focus with a strip of the others and previous/next buttons), **Split** (all panes on a stage, with an edge menu for quick
  layouts), **Devices** (registered PCs, search, check all, LAN scan, add PC, add screen, file and text transfer),
  **Layout** (1 to 9 panes, drag or two-click swap preview, source assignment as PC or web (each pane can show a Sunshine/GameStream PC or a web page; web panes and PC panes can be open together), ratio resize, quick swap,
  apply and undo) and **Settings**. Panes can be detached into their own window, and input is directed to one chosen pane.
  Needs the Rust `engine/` library (`moon151.dll`); `Build.ps1` packages it as the Windows `Selene.exe`.
- **File and text transfer** with the selected session, after confirmation (`ui/sharing.py`, `engine/src/transfer.rs`).
- **Automatic text clipboard** (`engine/src/clipboard.rs`, Settings > Input > Share text clipboard automatically, on by default).
  Plain text up to 1 MiB travels both ways with the one session that has the input, through Helios' `/clipboard`. Text that came
  from one host is never sent to another. Sunshine has no such route, so there only the confirmed transfer is available.
- **Native multi-touch** (`engine/src/touchpad.rs`, Settings > Input > Touch input mode). Every finger goes to the PC with its place,
  pressure and contact size when the host reports touch support (Sunshine, Helios). Other hosts, and the trackpad choice, use the
  relative trackpad gestures. A tap on the top edge still shows Selene's own menu button.
- **Portable version** (`ui/portable.py`), see [Portable version](#portable-version).
- **Command line** (`ui/cli.py`). `pair`, `list`, `quit`, `stream` and `open`, see [Command line](#command-line).
- **HDR output** (`ui/hdr.py`, `engine/src/hdr.rs`, Settings > Video > HDR output, off by default). 10-bit HEVC or AV1 from an HDR
  host. On a Windows monitor in HDR mode the window switches to an scRGB swap chain, with the controls at the system's SDR brightness;
  other monitors get a tone-mapped picture. A host without a 10-bit profile streams in SDR. Not yet seen on a real HDR monitor.
- **Korean interface text**, and Pretendard and Noto Sans KR fonts (SIL OFL, `app/res/fonts/`) compiled into the engine.
- **Windows packaging for offline machines.** `scripts/ffmpeg_runtime.py` checks the pinned FFmpeg 9.1 runtime files by
  SHA-256, `scripts/validate-windows-runtime.py` checks the deployment folder for missing runtime DLLs, and
  `scripts/Test-MoonlightMsi.ps1` checks the built MSI. Whether the result works with no network at all has not been tested.
- **A Rust crate in `engine/`** (`moonlight-workspace`, library `moon151` and a command-line tool) behind the `ui/` workspace.
  `Build.ps1` requires `moon151.dll`. Video is decoded by the pinned `ffmpeg.exe`.

## Portable version

`Selene-<version>-windows-<arch>-portable.zip` runs from any folder you can write to, without installing. Unpack it and start `Selene.exe`.
Settings, registered PCs, pairings and caches are kept in the `data` folder next to it, so the folder can move to another PC.

- **Anyone who has the `data` folder can connect to your paired PCs.** The installed version seals its key with the Windows account.
  The portable version stores it without encryption (`data/identity/identity.pem`), because it has to open on other PCs.
  Selene says so at the first start, and later under Settings > About this portable version.
- Delete `data` before you give the folder to someone. If you lose the folder, unpair the device on each host.
- To update, unpack the new version to a new folder and move `data` there. The installed version's pairings are not taken over; pair again.
- The file `portable.dat` next to the program turns the mode on. An AppImage does the same when `portable.dat` is next to it. macOS is not covered.
- The installer also adds Windows Firewall rules. The portable version does not, so Windows may ask at the first LAN scan.

## Command line

| Command | What it does |
|---|---|
| `Selene-cli pair HOST [--pin 1234]` | Pairs with a host. Shows the PIN to enter there and waits for the result |
| `Selene-cli list HOST [--csv]` | Lists the apps |
| `Selene-cli stream HOST APP [options]` | Streams one app in its own window. The saved settings apply, options win for this start only |
| `Selene-cli quit HOST` | Quits the app that runs on the host, which ends its stream |
| `Selene-cli open [LAYOUT] [--connect]` | Opens the workspace, with a layout saved under that name; `--connect` connects the visible panes |

- `HOST` is an address, `address:port`, or the name of a registered PC. `Selene-cli stream --help` lists the options
  (`--1080`, `--fps 60`, `--bitrate 20000`, `--video-codec HEVC`, `--display-mode fullscreen`, `--no-vsync` and more).
- On Windows `Selene-cli.cmd` is next to `Selene.exe` and waits for the command. `Selene.exe` takes the same commands, for shortcuts;
  a command prompt does not wait for it. On Linux and macOS give the commands to the program itself.
- Exit codes: 0 done, 1 failed (the reason is on stderr), 2 wrong usage. When a `stream` or `open` shortcut fails, the workspace
  opens and shows the reason.
- Close Selene before `pair`. A running window can overwrite the device list with its own copy. The pairing itself is kept.

## Selene compared with Moonlight

| Area | Moonlight (upstream) | Selene |
|---|---|---|
| Name, icon | Moonlight | Selene (window titles, workspace UI, Windows file properties, installer product name, Korean strings, icon) |
| Several hosts at once | One stream per client window | Multi-session workspace UI (studio, split, devices, layout pages) |
| File and text transfer | Not in the upstream client | Confirmed transfer with the selected session |
| Text clipboard | Not in the upstream client | Automatic with the active session on Helios hosts, can be switched off |
| Interface language | Translations through Weblate | Bundled tables (`ui/assets/legacy_locales.json`) plus Korean text and fonts |
| Windows packaging | Upstream scripts | Plus FFmpeg runtime SHA-256 checks, runtime validation, MSI check script |
| Rust code | None | `engine/` crate, built by `Build.ps1` |
| Platforms | Windows, macOS, Linux, Steam Link | Windows x64 |
| Core client and decoders | Qt client, maintained upstream | Rust engine and pinned FFmpeg; the Qt client was removed |
| Support and releases | Moonlight project, official | None from the Moonlight project. Provided as-is by this fork, and no release has been published yet |
| License | GPL-3.0 | GPL-3.0-only, same LICENSE, upstream notices kept |

"Not in the upstream client" and "None" mean not found in the upstream source at the compared revision. Selene does
not claim better streaming speed, quality or latency than Moonlight, because that has not been measured here.

## Install and build

Selene is built from source. This repository has no releases yet, so there is no ready-made installer to link to.
If a release is added later, it is built from the matching source revision (see the license section below).

1. Install Python 3.13, Rust (MSVC toolchain), Visual Studio with the C++ tools and a Windows SDK, and .NET. Windows x64 only.
2. Clone: `git clone https://github.com/saturnone1/Selene.git`. There are no submodules.
3. Run `pwsh ./scripts/build-selene.ps1 -Version 6.2.0`. It downloads hash-checked dependencies, builds `engine/` and `ui/`, and writes
   the installer to `dist/windows/6.2.0/`. See the [packaging notes](moonlight-readme.md#windows-installer-packaging).
4. Run the tests: `python -m unittest discover -s tests/runtime` (packaging), `python ui/sharing_checks.py` (transfer), `python ui/top_menu_checks.py` (top-edge menu button, off-screen), `python ui/touch_checks.py` (multi-touch, off-screen), `python ui/portable_checks.py` (portable copy, its first lines say how), `python ui/cli_checks.py` (command line, its first lines say how), `python ui/hdr_checks.py` (HDR output, on a hidden desktop), and `cargo test`
   in `engine/`. `engine/tests/fake_session.py` runs the built DLL against a fake host on this PC (its first lines say how). The Rust tests need the `OPENSSL_*` variables that `build-selene.ps1` sets, and its `.build-tools/runtime-*` folder on `PATH`.
5. Pair with a host through the PC list, then start a stream.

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
| ![Studio](images/selene-studio-en.png) | ![Split](images/selene-split-en.png) |

| Quick layout menu, opened with the button at the top edge | Add a screen: connect a web UI or a PC |
|---|---|
| ![Quick layout menu](images/selene-menu-en.png) | ![Add a screen](images/selene-add-web-en.png) |

| Layout: 1 to 9 panes, source assignment, swap | Layout edit: drag the dividers to resize |
|---|---|
| ![Layout](images/selene-layout-en.png) | ![Layout edit](images/selene-layout-edit-en.png) |

| Devices: registered PCs, search, status check, LAN scan |
|---|
| ![Devices](images/selene-devices-en.png) |

Not shown: live remote video and the pane move handles on the stage (a separate edge overlay that the off-screen capture does
not include). In the layout page, web panes show a placeholder
icon instead of the page, as the UI does. Korean screenshots are in the [Korean README](../README.ko.md). Some labels are Korean
in every language because the translation tables were never completed for them.
