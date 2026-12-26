# Selene architecture

[한국어](architecture.ko.md) | [README](../README.md)

This page describes how this repository is put together, based on the source in it. Statements were checked against the
files named in each section. Where something could not be confirmed, it is listed under [Not verified](#not-verified).

Selene is an unofficial fork of [moonlight-qt](https://github.com/moonlight-stream/moonlight-qt). Most of the code
is still upstream's. In the diagrams, **blue** boxes are code that comes from upstream and **orange** boxes are
what this fork adds.

## 1. System overview: Selene client and the host

The paired host is [Helios](https://github.com/saturnone1/Helios), the author's Sunshine-based fork. Any other host that
speaks the GameStream protocol, such as [Sunshine](https://github.com/LizardByte/Sunshine), stays compatible. This repository
contains no host code, so the host side below is described only by the GameStream/Sunshine protocol the client code uses;
Helios-specific changes were not reviewed.

There are two client paths in this repository. Both talk to the same kind of host.

```mermaid
flowchart LR
    subgraph Client["Selene client (Windows PC)"]
        direction TB
        QT["app/ : Qt client<br/>(Moonlight.exe, upstream code base)"]
        WS["ui/ : multi-session workspace UI<br/>(Python, Qt Quick)"]
        ENG["engine/ : Rust library moon151.dll<br/>pairing, RTSP, media, input"]
        WS -->|"ctypes: ml_call JSON, ml_frame"| ENG
    end
    subgraph Host["Host: Helios (Sunshine-based, GameStream protocol)"]
        H1["HTTP / HTTPS control<br/>serverinfo, pair, applist, launch, resume, cancel"]
        H2["RTSP session setup"]
        H3["Video and audio over UDP"]
        H4["Input channel"]
    end
    QT -->|"HTTP + HTTPS"| H1
    QT -->|"moonlight-common-c"| H2
    ENG -->|"HTTP + pinned HTTPS"| H1
    ENG -->|"encrypted RTSP"| H2
    H3 -->|"RTP"| ENG
    ENG -->|"ENet, encrypted"| H4
    QT -. "mDNS _nvstream._tcp" .-> Host
    ENG -. "mDNS _nvstream._tcp" .-> Host

    classDef up fill:#dbeafe,stroke:#1d4ed8,color:#0b1b3a
    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class QT up
    class WS,ENG sel
```

What the code shows for each leg:

| Leg | Evidence |
|---|---|
| Discovery by mDNS service `_nvstream._tcp.local.` | `app/backend/computerdiscovery.cpp` (QmDnsEngine browser), `engine/src/discovery.rs` (`mdns-sd`) |
| Host info and pairing over HTTP/HTTPS | `app/backend/nvhttp.cpp`, `nvpairingmanager.cpp`; `engine/src/control.rs` (`getservercert`, `clientchallenge`, `pairchallenge`, certificate pinning) |
| App list, launch, resume, cancel | `app/backend/nvhttp.cpp`; `engine/src/control.rs` (`applist`, `launch`, `resume`, `cancel`) |
| Stream setup | `app/streaming/session.cpp` calls `LiStartConnection` (moonlight-common-c); `engine/src/rtsp.rs` builds an encrypted RTSP session (`X-GS-ClientVersion: 14`) |
| Video and audio | `app/streaming/video`, `audio` (FFmpeg, SDL, Opus); `engine/src/media.rs` (UDP, Opus), `playback.rs` (decodes with a pinned `ffmpeg.exe` process) |
| Input | `app/streaming/input`; `engine/src/input.rs` (ENet through `rusty_enet`, encrypted packets, HDR mode messages from the host) |

## 2. Repository modules and their jobs

```mermaid
flowchart TB
    subgraph app["app/ : Qt client (upstream base, extended)"]
        backend["backend/<br/>NvHTTP, pairing, ComputerManager,<br/>discovery, boxart"]
        streaming["streaming/<br/>Session, video (FFmpeg renderers),<br/>audio, input, bandwidth"]
        gui["gui/ : QML views<br/>PC list, app list, settings"]
        settings["settings/<br/>StreamingPreferences, gamepad mappings"]
        cli["cli/<br/>pair, list, stream, quit, workspace"]
        workspace["workspace/<br/>Qt Widgets multi-host window"]
        clip["streaming/clipboardsync"]
    end
    subgraph ui["ui/ : Selene workspace UI (Python + Qt Quick)"]
        main["main.py, Main.qml, Shell.qml, Web.qml"]
        pages["pages: Studio, Split, Devices,<br/>Layout, Settings"]
    end
    subgraph engine["engine/ : Rust crate moonlight-workspace"]
        lib["lib.rs: workspace document,<br/>layout tree, presets, import/export"]
        proto["control, rtsp, discovery,<br/>media, playback, input, hdr"]
        xfer["transfer, presence, web_profile"]
        abi["examples/moon151.rs:<br/>C ABI ml_call / ml_frame"]
    end
    subgraph deps["Submodules and packaging"]
        mlc["moonlight-common-c"]
        mdns["qmdnsengine"]
        pack["Build.ps1, scripts/, wix/"]
    end
    backend --> mlc
    streaming --> mlc
    backend --> mdns
    cli --> backend
    gui --> backend
    gui --> workspace
    streaming --> clip
    main --> abi
    abi --> lib
    abi --> proto
    abi --> xfer
    pack --> ui
    pack --> engine

    classDef up fill:#dbeafe,stroke:#1d4ed8,color:#0b1b3a
    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class backend,streaming,gui,settings,cli,mlc,mdns up
    class workspace,clip,main,pages,lib,proto,xfer,abi,pack sel
```

| Module | Responsibility |
|---|---|
| `app/backend` | Host model (`NvComputer`, `NvApp`), GameStream HTTP/HTTPS client (`NvHTTP`), pairing (`NvPairingManager`), host list and polling (`ComputerManager`), mDNS discovery. |
| `app/streaming` | `Session` starts and stops the stream through `moonlight-common-c`; `video/` has the FFmpeg decoder and renderers, `audio/` the audio renderers, `input/` keyboard, mouse, touch and gamepad. `clipboardsync.cpp` is the fork's text clipboard exchange. |
| `app/gui`, `app/cli`, `app/settings` | QML screens, command-line actions (`pair`, `list`, `stream`, `quit`, and the fork's `workspace`), and stored preferences. |
| `app/workspace` | The fork's Qt Widgets window that shows several hosts at once: layouts (presets), JSON import/export, reconnect handling, and a worker mode (`MOONLIGHT_WORKSPACE_SERVER`, a local socket) used by streams started from it. |
| `ui/` | The fork's Qt Quick workspace: five pages (Studio, Split, Devices, Layout, Settings), the embedded web panes, and the bridge to the Rust DLL in `ui/main.py`. Many `*.py` files beside it are verification and QA scripts. |
| `engine/` | The fork's Rust crate. `lib.rs` holds the workspace document (panes, split-layout tree, presets) and its validation. The protocol modules implement pairing, RTSP, UDP media, decoding through FFmpeg, ENet input and file/text transfer. `examples/moon151.rs` exports it as `moon151.dll` with a JSON command entry `ml_call` and a frame getter `ml_frame` (`handoff/engine/ABI.md`). |
| `moonlight-common-c`, `qmdnsengine` | Submodules, both pointing to forks under `saturnone1` (`.gitmodules`). |
| `Build.ps1`, `scripts/`, `wix/` | Packaging: PyInstaller build of `ui/main.py` named `Moonlight`, pinned FFmpeg runtime checks, runtime DLL validation, MSI scripts. |
| `tests/`, `engine/tests` | qmake tests (workspace, clipboard, localhost guard), Python tests for branding and installer staging, Rust tests. |

`engine/src/main.rs` and the files only it uses (`library.rs`, `studio.rs`, `sidebar.rs`, ...) are older code kept
for traceability. `Cargo.toml` sets `autobins = false` and builds only the `moon151` cdylib example and the
`src/cli.rs` command-line tool, and `handoff/engine/README.md` says the same.

## 3. Key data flows

### 3.1 Pairing and starting a stream (Rust engine path)

```mermaid
sequenceDiagram
    participant U as ui/ (QML + Python)
    participant E as engine (moon151.dll)
    participant H as Host
    U->>E: ml_call {op: pair, address}
    E->>H: HTTP pair: getservercert, clientchallenge, pairchallenge
    H-->>E: server certificate (pinned afterwards)
    E-->>U: PIN to enter on the host, state.pair
    U->>E: ml_call {op: connect, id}
    E->>H: HTTPS serverinfo, applist, then launch or resume
    E->>H: encrypted RTSP describe and setup
    H-->>E: RTP video and audio over UDP
    E->>E: decode with pinned ffmpeg.exe, Opus to PCM
    U->>E: ml_frame(slot) each tick
    E-->>U: latest picture for that pane
    U->>E: ml_call {op: input, id, generation, ...}
    E->>H: encrypted input over ENet
```

Evidence: `engine/src/control.rs`, `rtsp.rs`, `media.rs`, `playback.rs`, `input.rs`, `examples/moon151.rs`, and the op list in
`handoff/engine/ABI.md`. The UI polls `state` to drive pairing, retry and release transitions.

### 3.2 Multi-pane workspace and input routing

```mermaid
flowchart LR
    doc["workspace.json<br/>(panes, layout tree, presets)"] --> eng["engine: validate and apply"]
    eng --> sessions["one session per PC pane<br/>(slot, generation)"]
    sessions --> frames["ml_frame: picture per slot"]
    frames --> stage["Studio / Split stage"]
    web["web pane<br/>(Qt WebEngine, Web.qml)"] --> stage
    kb["keyboard, mouse"] --> route["input routed to ONE selected pane"]
    route -->|"ml_call input<br/>with generation"| sessions

    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class doc,eng,sessions,frames,stage,web,kb,route sel
```

Each session has a `generation` number. A stale generation is rejected by the engine (`handoff/engine/ABI.md`), so input
meant for a replaced session is not delivered to its successor. Web panes are rendered by Qt, not by the engine.

### 3.3 Text clipboard exchange (Qt client)

```mermaid
flowchart LR
    pc["this PC clipboard"] <--> cs["ClipboardSync<br/>app/streaming/clipboardsync.cpp"]
    cs <-->|"active stream session"| host["host (must support it)"]
    pref["setting: clipboardSync"] --> cs

    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class pc,cs,host,pref sel
```

`ClipboardState::MaxTextBytes` is 1 MiB (`app/streaming/clipboardstate.h`). The host-side requirement is taken from
`docs/moonlight-readme.md` and was not tested.

## 4. What the fork adds or changes

| Area | Upstream moonlight-qt | This fork | Where |
|---|---|---|---|
| Multi-host view | one stream per client window | Qt Widgets workspace window; separate Qt Quick workspace UI | `app/workspace/`, `ui/` |
| Native stream engine | none (Qt client only) | Rust crate with its own pairing, RTSP, media, input and transfer code | `engine/` |
| Text clipboard | none found | setting-controlled plain-text exchange | `app/streaming/clipboardsync.cpp` |
| Files and text transfer | not compared | confirmed transfers to the selected session in the workspace UI | `engine/src/transfer.rs`, `ui/` |
| Language | Weblate translations | plus Korean text and bundled Pretendard and Noto Sans KR fonts | `app/res/fonts/`, `ui/` |
| Main window | has update and Discord buttons | buttons removed | `app/gui/main.qml` |
| Windows packaging | upstream scripts | FFmpeg SHA-256 runtime check, runtime DLL validation, MSI check | `scripts/`, `Build.ps1` |
| Name and icon | Moonlight | Selene (display name only; `Moonlight.exe` and settings paths unchanged) | `NOTICE`, `branding/` |
| Everything else | decoders, HDR, surround, gamepad | unchanged, same code base | `app/streaming/` |

The comparison is against upstream revision `f36f2c67` as recorded in `NOTICE`. "None found" means not found by searching
the repository. No upstream comparison was re-run for this document.

## Not verified

- **Helios internals.** The Helios repository was not read. Nothing here claims what Helios changes relative to Sunshine, or that every Helios feature is used by Selene.
- Live behaviour. Nothing was built or run for this page. The flows are read from source, and the
  `handoff/engine` notes say that physical input, hardware decoding, LAN discovery and live transfers were outside their checks.
- Which of `ui/` and `app/` is the shipped `Moonlight.exe`. `Build.ps1` packages `ui/main.py` under the name `Moonlight`,
  while the README text also refers to `app/` as the Qt client. How both are released together was not established.
- How the Qt worker mode (`MOONLIGHT_WORKSPACE_SERVER`) is launched from the Rust side. `engine/src/session.rs` starts a
  worker with `--fixture-worker`, which looks like a test fixture. The link between the two was not confirmed.
- Whether the ENet input port and RTP ports used by the engine match Sunshine's defaults in every configuration.
