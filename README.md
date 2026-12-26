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

A PC client for hosts that speak the GameStream protocol: its paired host is [Helios](https://github.com/saturnone1/Helios)
(this author's Sunshine-based fork), and other GameStream hosts such as [Sunshine](https://github.com/LizardByte/Sunshine) stay compatible.
It keeps the Moonlight client (pairing, host discovery, hardware video decoding, input) and adds a multi-host workspace,
text clipboard exchange, Korean interface text and Windows packaging for machines without internet access. Internal names,
protocol and settings paths remain compatible. The Windows installer launches `Selene.exe`. The separate Qt client uses `Moonlight.exe`.

| Studio: one pane in focus, the others in a strip | Split: PCs and web pages on one stage |
|---|---|
| ![Studio](docs/images/selene-studio-en.png) | ![Split](docs/images/selene-split-en.png) |

The captures use stand-in content (made-up PCs on `192.0.2.x`, drawn example screens, original example web pages), not real
remote video. More captures and how they were made: [docs/features.md](docs/features.md#screenshots).

## Features

- **Multi-session workspace** (`ui/`): Studio, Split, Devices, Layout and Settings pages, 1 to 9 panes, PC and web panes together.
- **Multi-host workspace window** in the Qt client (`app/workspace/`) with saved layouts and JSON import/export.
- **Text clipboard exchange** with the active session (`app/streaming/clipboardsync.cpp`), switchable off.
- **Korean interface text** with bundled Pretendard and Noto Sans KR fonts.
- **Windows packaging for offline machines**: pinned FFmpeg runtime checks, runtime validation, MSI check.
- **Rust engine** (`engine/`) behind the workspace UI. Everything else is Moonlight's.

Details and the comparison with Moonlight: [docs/features.md](docs/features.md).

## Architecture

```mermaid
flowchart LR
    subgraph Client["Selene client"]
        QT["app/ Qt client"]
        WS["ui/ workspace UI"]
        ENG["engine/ Rust library"]
        WS --> ENG
    end
    Host["Host: Helios (Sunshine-based, GameStream protocol)"]
    QT <-->|"HTTP/HTTPS, RTSP, UDP"| Host
    ENG <-->|"pinned HTTPS, RTSP, RTP, ENet"| Host
    classDef up fill:#dbeafe,stroke:#1d4ed8,color:#0b1b3a
    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class QT up
    class WS,ENG sel
```

Blue is upstream Moonlight code, orange is added by this fork. Modules, data flows and the list of changes:
[docs/architecture.md](docs/architecture.md).

## Install and build

Selene is built from source. There are no releases yet. Clone with submodules, then follow the per-platform steps in
[docs/moonlight-readme.md](docs/moonlight-readme.md#building) (Qt 6.11, `setup-deps`, `qmake`). For the Windows x64 workspace installer, run
`pwsh ./scripts/build-selene.ps1 -Version 6.2.0`. The EXE is written to `dist/windows/6.2.0/`. Full steps and tests:
[docs/features.md](docs/features.md#install-and-build).

```
git clone --recurse-submodules https://github.com/saturnone1/Selene.git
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
  from in https://github.com/saturnone1/Selene, including the submodules listed in `.gitmodules`. Anyone who distributes
  a binary must provide that source as described in section 6 of the GPL. This repository has no automation that adds
  the source to a binary package.
- Selene is not an official Moonlight release. "Moonlight" and its logo belong to their owners, and Selene uses its own
  name and icon. This is not legal advice.

The earlier README, with the original build and packaging notes, is kept as [docs/moonlight-readme.md](docs/moonlight-readme.md).
