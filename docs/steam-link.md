# Steam Link hardware support

## Decision

**Owner decision (2026-12-27): Steam Link is not supported.**  Neither option under
"Realistic choices" will be built.  The rest of this document records why.

The current Selene desktop application cannot be packaged for the original
Steam Link hardware.  Do not label an SDK cross-compile as Steam Link support:
the Python/Qt UI has no runnable ARMv7 distribution, and the current playback
path does not use the device's video or audio APIs.

This decision applies to the original Valve Steam Link box.  It does not apply
to the Steam Link application on a modern 64-bit desktop or mobile OS.

## Evidence

The [Valve SDK](https://github.com/ValveSoftware/steamlink-sdk) describes the
box as a single-core ARMv7 hard-float system with about 256 MiB of available
RAM.  Its firmware uses Linux 3.8 and glibc 2.19, and its supported application
APIs are OpenGL ES 2.0, Qt 5.14.1, and SDL 2.0.

Selene's current UI is not that stack:

* `ui/requirements.txt` pins PySide6 Essentials, Addons, and WebEngine 6.12,
  plus PyInstaller.  The published
  [PySide6 Essentials 6.12.1 wheels](https://pypi.org/project/PySide6-Essentials/6.12.1/#files) are
  x86-64 (glibc 2.34+) and AArch64 (glibc 2.39+); there is no ARMv7 wheel.  The
  same architecture gap applies before Qt WebEngine or PyInstaller can freeze
  the application.  Building Qt for Python and Chromium from source would not
  solve the device's 256 MiB runtime budget or old glibc ABI.
* `ui/main.py` initializes Qt WebEngine unconditionally and the QML shell
  imports `QtWebEngine` in `ui/Web.qml`.  The SDK supplies Qt 5.14.1, not the
  Qt 6 Python runtime required by this UI.
* `engine/src/playback.rs` launches a separate FFmpeg executable and transfers
  decoded BGRA frames into the UI.  The old client instead selected the SDK's
  `SLVideo` hardware decoder and `SLAudio` renderer.  Software 1080p60 decode
  plus copies through the current path is not realistic on the one-core box.
* The current controller implementation loads SDL 3.  The SDK exposes SDL 2
  and specifically recommends its SDL 2 game-controller API.

Rust itself is not the blocker.  Rust's
[platform list](https://doc.rust-lang.org/rustc/platform-support.html) includes
a 32-bit hard-float ARM Linux target compatible with old kernels and glibc, but
Selene's native dependencies and its UI/runtime model still need a
device-specific port.

The archived client proves the required shape of a working implementation.
On `origin/archive/old-ui`, `.github/workflows/build-steamlink.yml` builds with
the Valve SDK, `scripts/build-steamlink-app.sh` creates the device ZIP, and
`app/app.pro` selects `SLVideo`, `SLAudio`, SDL 2, NEON Opus, and static
OpenSSL.  Those device paths are not present in the current Rust engine.  They
must not be copied wholesale into the current UI; any reused GPL code must keep
its licence notices.

## Realistic choices

### 1. Maintain the archived Qt client as a compatibility build

This is the shortest route to a usable package: refresh its pinned SDK build,
publish the existing Steam Link ZIP, and test pairing, 1080p60 H.264 video,
audio, controller input, suspend/resume, and disconnect on physical hardware.

Estimated effort: 3–6 engineering days plus access to an original Steam Link
for acceptance testing.  It preserves the old UI and therefore does **not**
meet the requirement that Steam Link use the current Selene interface.

### 2. Build a small full-screen Steam Link frontend around the Rust engine

Keep the protocol/session core, but replace Python, Qt WebEngine, FFmpeg
subprocess rendering, SDL 3, and desktop window integration.  Add narrow Rust
interfaces for the SDK's `SLVideo` and `SLAudio`, SDL 2 input, and an OpenGL ES
2 full-screen shell styled like current Selene.  Web panes would need to be
omitted or replaced with a simple non-WebEngine screen.

Estimated effort: 4–8 engineering weeks, followed by hardware profiling and
compatibility work.  A GitHub runner can cross-compile and package this client,
but only an original Steam Link can validate SDK decoding, audio latency,
controller behavior, memory use, and thermal stability.

## Recommendation

Use the archived compatibility build if immediate device support matters more
than visual parity.  Choose the small Rust frontend only if maintaining the
current Selene look on this legacy 32-bit hardware justifies a separate product
surface.  Until one of those choices is funded and tested on hardware, Steam
Link should remain explicitly unsupported by the current application.
