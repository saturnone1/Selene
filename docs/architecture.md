# Selene architecture

[한국어](architecture.ko.md) | [README](../README.md)

This page describes how this repository is put together, based on the source in it. Statements were checked against the
files named in each section. Where something could not be confirmed, it is listed under [Not verified](#not-verified).

Selene is an unofficial fork of [moonlight-qt](https://github.com/moonlight-stream/moonlight-qt). The upstream-based Qt client
(`Moonlight.exe`, `app/`) was removed from this branch; its sources are on [`archive/old-ui`](https://github.com/saturnone1/Selene/tree/archive/old-ui).

## 1. System overview: Selene client and the host

The paired host is [Helios](https://github.com/saturnone1/Helios), the author's Sunshine-based fork. Any other host that
speaks the GameStream protocol, such as [Sunshine](https://github.com/LizardByte/Sunshine), stays compatible. This repository
contains no host code, so the host side below is described only by the GameStream/Sunshine protocol the client code uses;
Helios-specific changes were not reviewed.

```mermaid
flowchart LR
    subgraph Client["Selene client (Windows PC)"]
        direction TB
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
    ENG -->|"HTTP + pinned HTTPS"| H1
    ENG -->|"encrypted RTSP"| H2
    H3 -->|"RTP"| ENG
    ENG -->|"ENet, encrypted"| H4
    ENG -. "mDNS _nvstream._tcp" .-> Host

    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class WS,ENG sel
```

What the code shows for each leg:

| Leg | Evidence |
|---|---|
| Discovery by mDNS service `_nvstream._tcp.local.` | `engine/src/discovery.rs` (`mdns-sd`) |
| Host info and pairing over HTTP/HTTPS | `engine/src/control.rs` (`getservercert`, `clientchallenge`, `pairchallenge`, certificate pinning) |
| App list, launch, resume, cancel | `engine/src/control.rs` (`applist`, `launch`, `resume`, `cancel`) |
| Stream setup | `engine/src/rtsp.rs` builds an encrypted RTSP session (`X-GS-ClientVersion: 14`) |
| Video and audio | `engine/src/media.rs` (UDP, Opus), `playback.rs` (decodes with a pinned `ffmpeg.exe` process) |
| Input | `engine/src/input.rs` (ENet through `rusty_enet`, encrypted packets, HDR mode messages from the host) |

## 2. Repository modules and their jobs

```mermaid
flowchart TB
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
    subgraph deps["Packaging"]
        pack["Build.ps1, scripts/"]
    end
    main --> abi
    abi --> lib
    abi --> proto
    abi --> xfer
    pack --> ui
    pack --> engine

    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class main,pages,lib,proto,xfer,abi,pack sel
```

| Module | Responsibility |
|---|---|
| `app/` | Only the shared files that the current build uses: `version.txt`, `moonlight.ico` (installer icon) and `res/fonts/` (compiled into the engine). |
| `ui/` | The fork's Qt Quick workspace: five pages (Studio, Split, Devices, Layout, Settings), the embedded web panes, and the bridge to the Rust DLL in `ui/main.py`. Many `*.py` files beside it are verification and QA scripts. |
| `engine/` | The fork's Rust crate. `lib.rs` holds the workspace document (panes, split-layout tree, presets) and its validation. The protocol modules implement pairing, RTSP, UDP media, decoding through FFmpeg, ENet input and file/text transfer. `examples/moon151.rs` exports it as `moon151.dll` with a JSON command entry `ml_call` and a frame getter `ml_frame` (`handoff/engine/ABI.md`). |
| `engine/src/platform/`, `ui/hostos/` | Everything that depends on the operating system: decoder choice, key storage, controllers, file publication, clipboard, locks, window capture. Windows and Unix modules supply the same names. `tests/platform/stream_check.py` streams from a local test host to check them. |
| `Build.ps1`, `scripts/` | Packaging: PyInstaller build of `ui/main.py` named `Selene`, pinned FFmpeg runtime checks, runtime DLL validation, MSI scripts. |
| `tests/`, `engine/tests` | Python tests for branding and installer staging, Rust tests. |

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

## 4. What the fork adds or changes

| Area | Upstream moonlight-qt | This fork | Where |
|---|---|---|---|
| Multi-host view | one stream per client window | Qt Quick workspace UI | `ui/` |
| Native stream engine | none (Qt client only) | Rust crate with its own pairing, RTSP, media, input and transfer code | `engine/` |
| Text clipboard | not in the upstream client | automatic exchange with the session that has the input (`/clipboard` on Helios) | `engine/src/clipboard.rs` |
| Files and text transfer | not compared | confirmed transfers to the selected session in the workspace UI | `engine/src/transfer.rs`, `ui/` |
| Language | Weblate translations | plus Korean text and bundled Pretendard and Noto Sans KR fonts | `app/res/fonts/`, `ui/` |
| Windows packaging | upstream scripts | FFmpeg SHA-256 runtime check, runtime DLL validation, MSI check | `scripts/`, `Build.ps1` |
| Name and icon | Moonlight | Selene (`Selene.exe`, same settings paths) | `NOTICE`, `branding/` |
| Qt client | the product | removed from this branch | `archive/old-ui` |

The comparison is against upstream revision `f36f2c67` as recorded in `NOTICE`. "None found" means not found by searching
the repository. No upstream comparison was re-run for this document.

## Not verified

- **Helios internals.** The Helios repository was not read. Nothing here claims what Helios changes relative to Sunshine, or that every Helios feature is used by Selene.
- Live behaviour. Nothing was built or run for this page. The flows are read from source, and the
  `handoff/engine` notes say that physical input, hardware decoding, LAN discovery and live transfers were outside their checks.
- Whether the ENet input port and RTP ports used by the engine match Sunshine's defaults in every configuration.
