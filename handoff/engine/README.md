# Moonlight 151 engine handoff

## Build and source

From E:/Moonlight-QML-151, run `pwsh -File engine/Build.ps1`. Ship all 19 files in engine/bin. The integrated r02 DLL matches tested-build.csv, SHA-256 45B7979D8B015E569000352D026B6984670A89BB03109EEC30520455C17AD1FC. The build writes moon151.dll and moon151-cli.exe. Preserve the other bin files as inputs, including the pinned FFmpeg executable, shared libraries and licenses. Do not ship target, test profiles or development scripts.

The local build uses E:/dev/rust/cargo and rustup, stable Rust 1.100.1 x86_64-pc-windows-msvc, VS 18 Community x64 tools and C:/msys64/ucrt64/include for OpenSSL headers. Build.ps1 generates MSVC import libraries from the packaged OpenSSL DLL exports. Cargo.lock pins Rust dependency resolution. Initial Cargo fetch needed the network for missing crates. Later test runs passed offline. A clean-room or bit-for-bit rebuild on a different system has not been established.

Baseline checked on 2026-12-16. C:/Users/taewon/orca/workspaces/Moonlight/rust-rewrite HEAD ebc25e8b10990322bb4ff2dc82e52257de9ab60f has local edits and untracked engine code. See worktree.txt. Source came from that effective native-client checkout, including untracked modules and test media. The checkout and its compiled output were left untouched. E:/Moonlight-142-QA-b81f/qa-B-final-ko.md records release tree 22cf9a18a061c1cd17321f165bab0f9175dffc66. supplement-ko.md records test-only tree 306f2ce0595e28f271cc193b990159dca982efee. Recomputed four shipped binary hashes match the release report. Default used browser, Iced and UI DLL, Direct used the workspace executable. Neither launch chain runs in 151. comparison.csv compares all 56 confirmed-sources.csv entries after CRLF normalization. Only iced-shell/src/interaction_tests.rs differs, consistent with the documented test-only fix. raw-source.csv also compares all 45 native-client/src files against the release source directory. 24 are byte-identical and the other 21 match after newline normalization.

The snapshot keeps the Rust library and historical source for traceability. Cargo autobins is off. Interactive entry is Qt. Cargo builds examples/moon151.rs as a cdylib plus the non-graphical src/cli.rs diagnostics. The player, pinned pairing control, media path and reliable encrypted input come from the effective baseline. Added a release counter in playback.rs and media.rs after control event processing. localized.rs reuses only the catalog repair routines and their test. New tests and fixture scripts are in verification. Cargo manifest and test selection were adapted for the Qt entry. Binary inputs in bin other than the two engine products were copied from the shipped release/bin. runtime.csv and sources.csv give local file hashes.

## Engineering evidence

* ABI.md specifies the C and JSON contracts. settings.csv lists 18 stream options, 28 workspace choices and four bounded numeric controls. coverage.csv maps every QA ID separately for each mode. Evidence entries cover portions of scenarios. They are not independent QA verdicts.
* loopback.txt contains the isolated DLL test for both modes with four fresh Sunshine instances, real PIN proof and app lists, live named-window capture at 640×360, H.264 software playback and PCM output counters. Input used the sandbox host's owned observer windows. A/B/C/D-live.png and B-first.png/B-later.png were read through ml_frame. Four frame hashes differ. The clock advances. No user desktop, physical host or existing profile was used. Audio source is stereo silence. Counters do not prove audible playback.
* In Direct, after selecting C, B retained capture. Only B received WM_MOUSEMOVE, WM_LBUTTONDOWN and WM_LBUTTONUP across focus loss. The Rust release status reached dispatched. A/C/D received zero pointer events. Layout swap and reconnect did not restore capture. A stale B generation was rejected. B changed from generation 2 to 5 and a subsequent bitrate override restarted A alone. Default then reused the temporary identity and saved document, reconnected all four, and B alone received move, down and up across explicit release. This exercised the DLL directly. Qt presentation and physical input handling require integration evidence.
* offline.txt covers both modes, 50 settings, invalid requests, unsaved edits, export collisions, unknown fields, Korean paths and isolated web-v2 promotion. tests.txt records 45 passing Rust tests including the pinned HEVC/AV1/chroma and tone-map decoder cases. One obsolete Win32 UI test was filtered. The separate synthetic IPC fixture is disabled for release.
* Live transfer grants, move durability on a real remote host, Wake-on-LAN, physical XInput, OS-level system-key capture, hardware decoding, Discord, LAN discovery, remote application replacement/quit, failure recovery after a real network outage and Qt web rendering remain outside these checks. HDR presentation is unavailable. Background gamepad forwarding is currently unavailable even when that setting persists. Release on blur wins. System shortcut interception and the UI-facing settings actions require Qt integration. Do not infer parity solely from a stored option.

## Recheck

From engine in PowerShell, dot-source `. ./Build.ps1` to establish the test environment and run the following commands. The loopback harness depends on the existing local QA fixture library, host and FFmpeg under E:/Moonlight-142-QA-b81f and E:/MoonParity1e36, Python with Pillow, and a private Windows desktop. Use it only when test ports 42101/42161/42221/42281 and RTP range 42720–42755 are free. It writes fresh fixture evidence under handoff/engine.

```powershell
cargo test --offline --release --locked --lib --test workspace --test web_profile --example moon151 -- --include-ignored --skip native_window_keyboard_ime_focus_and_import
python -B verification/offline.py
$oldPath = $env:Path
try {
    $env:Path = "C:/msys64/ucrt64/bin;$oldPath"
    gcc -municode verification/capture.c -o target/engine-capture.exe
} finally { $env:Path = $oldPath }
python -B verification/loopback.py
```

