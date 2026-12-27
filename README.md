<div align="center">
  <img src="branding/selene/selene-512.png" alt="Selene icon" width="160">
  <h1>Selene</h1>
  <h4>A Moonlight game and desktop streaming client with a multi-host workspace, for closed networks.</h4>
  <p><a href="README.md">English</a> | <a href="README.ko.md">한국어</a></p>
</div>

> [!IMPORTANT]
> **Selene is an unofficial fork of [Moonlight (moonlight-qt)](https://github.com/moonlight-stream/moonlight-qt) by the
> Moonlight Game Streaming Project. It is not affiliated with, endorsed by, or supported by the Moonlight project or
> its authors.** It is derived from Moonlight and is published under the same license (GPL-3.0). If you want the official, supported client, use
> [moonlight-stream/moonlight-qt](https://github.com/moonlight-stream/moonlight-qt).
> Please do not report Selene problems to the upstream project.

## What is Selene?

A PC client for hosts that speak the GameStream protocol: its paired host is [Helios](https://github.com/saturnone1/Helios)
(this author's Sunshine-based fork), and other GameStream hosts such as [Sunshine](https://github.com/LizardByte/Sunshine) stay compatible.
It is a multi-host workspace for Windows x64 with its own Rust streaming engine (pairing, host discovery, video decoding, input),
confirmed file and text transfer, Korean interface text and Windows packaging for machines without internet access. Internal names,
protocol and settings paths remain compatible. The Windows installer launches `Selene.exe`.
The old Qt client (`Moonlight.exe`, `app/`) was removed from this branch; its sources are kept on the [`archive/old-ui`](https://github.com/saturnone1/Selene/tree/archive/old-ui) branch.

| Studio: one pane in focus, the others in a strip | Split: PCs and web pages on one stage |
|---|---|
| ![Studio](docs/images/selene-studio-en.png) | ![Split](docs/images/selene-split-en.png) |

The captures use stand-in content (made-up PCs on `192.0.2.x`, drawn example screens, original example web pages), not real
remote video. More captures and how they were made: [docs/features.md](docs/features.md#screenshots).

## Features

- **Multi-session workspace** (`ui/`): Studio, Split, Devices, Layout and Settings pages, 1 to 9 panes, PC and web panes together.
- **Confirmed file and text transfer** with the selected session.
- **Automatic text clipboard** with the PC that has the input, on Helios hosts. It can be switched off.
- **Native multi-touch** to hosts that support it, or a trackpad mode.
- **Portable version**: runs from a folder and keeps settings and pairings in it. Sharing the folder shares the access. [Details](docs/features.md#portable-version)
- **Command line**: pair, list apps, start and quit streams or open the workspace from a prompt or shortcut. [Usage](docs/features.md#command-line)
- **Korean interface text** with bundled Pretendard and Noto Sans KR fonts.
- **Windows packaging for offline machines**: pinned FFmpeg runtime checks, runtime validation, MSI check.
- **Rust engine** (`engine/`) behind the workspace UI.

Details and the comparison with Moonlight: [docs/features.md](docs/features.md).

## Architecture

```mermaid
flowchart LR
    subgraph Client["Selene client"]
        WS["ui/ workspace UI"]
        ENG["engine/ Rust library"]
        WS --> ENG
    end
    Host["Host: Helios (Sunshine-based, GameStream protocol)"]
    ENG <-->|"pinned HTTPS, RTSP, RTP, ENet"| Host
    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class WS,ENG sel
```

Modules, data flows and the list of changes:
[docs/architecture.md](docs/architecture.md).

## Install and build

Selene is built from source on Windows x64. There are no releases yet. With Python 3.13, Rust (MSVC), Visual Studio C++ and .NET
installed, run `pwsh ./scripts/build-selene.ps1 -Version 6.2.0`. The EXE is written to `dist/windows/6.2.0/`. Full steps and tests:
[docs/features.md](docs/features.md#install-and-build).

```
git clone https://github.com/saturnone1/Selene.git
```

## Based on Moonlight

Selene is based on [moonlight-stream/moonlight-qt](https://github.com/moonlight-stream/moonlight-qt) (GPL-3.0), last merged
with upstream revision `f36f2c67`. The earlier README is kept as [docs/moonlight-readme.md](docs/moonlight-readme.md).

## License, notices and source offer

- Selene is licensed under **GPL-3.0-only**. The [LICENSE](LICENSE) file is unchanged, and the upstream copyright and
  license notices are kept. [NOTICE](NOTICE) states what was modified and where the changes are recorded.
- Files written for this fork carry an SPDX `GPL-3.0-only` header and a copyright line.
- Third-party components and their licenses are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md),
  [engine/THIRD_PARTY_LICENSES.md](engine/THIRD_PARTY_LICENSES.md) and [licenses/third-party/](licenses/third-party).
  Several licenses (for example the FFmpeg build options and the Qt version in a binary) could not be verified and are
  marked as such; check them before you distribute a binary.
- **Source offer.** If you receive or distribute a Selene binary, the corresponding source is the Git revision it was built
  from in https://github.com/saturnone1/Selene, including any submodules that revision pins. Anyone who distributes
  a binary must provide that source as described in section 6 of the GPL. This repository has no automation that adds
  the source to a binary package.
- Selene is not an official Moonlight release. "Moonlight" and its logo belong to their owners, and Selene uses its own
  name and icon. This is not legal advice.

The earlier README, with the packaging notes, is kept as [docs/moonlight-readme.md](docs/moonlight-readme.md).
