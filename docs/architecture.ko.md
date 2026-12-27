# Selene 아키텍처

[English](architecture.md) | [README](../README.ko.md)

이 문서는 저장소의 소스를 읽고 구성을 정리한 것입니다. 각 절에 적은 파일에서 확인한 내용만 담았고, 확인하지 못한 것은
[확인하지 못한 것](#확인하지-못한-것)에 따로 적었습니다.

Selene은 [moonlight-qt](https://github.com/moonlight-stream/moonlight-qt)의 비공식 fork입니다. 원본 기반 Qt 클라이언트(`Moonlight.exe`, `app/`)는
이 브랜치에서 제거했으며, 소스는 [`archive/old-ui`](https://github.com/saturnone1/Selene/tree/archive/old-ui) 브랜치에 있습니다.

## 1. 전체 구성: Selene 클라이언트와 호스트

짝 호스트는 Sunshine 기반 fork인 [Helios](https://github.com/saturnone1/Helios)입니다. [Sunshine](https://github.com/LizardByte/Sunshine)
같은 다른 GameStream 호스트와도 호환됩니다. 이 저장소에는 호스트 코드가 없으므로 아래 호스트 쪽은 클라이언트 코드가 쓰는
GameStream/Sunshine 프로토콜로만 설명했고, Helios 고유 변경은 검토하지 않았습니다.

```mermaid
flowchart LR
    subgraph Client["Selene 클라이언트 (Windows PC)"]
        direction TB
        WS["ui/ : 다중 접속 작업 공간 UI<br/>(Python, Qt Quick)"]
        ENG["engine/ : Rust 라이브러리 moon151.dll<br/>페어링, RTSP, 미디어, 입력"]
        WS -->|"ctypes: ml_call JSON, ml_frame"| ENG
    end
    subgraph Host["호스트: Helios (Sunshine 기반, GameStream 프로토콜)"]
        H1["HTTP / HTTPS 제어<br/>serverinfo, pair, applist, launch, resume, cancel"]
        H2["RTSP 세션 설정"]
        H3["UDP 영상·음성"]
        H4["입력 채널"]
    end
    ENG -->|"HTTP + 인증서 고정 HTTPS"| H1
    ENG -->|"암호화 RTSP"| H2
    H3 -->|"RTP"| ENG
    ENG -->|"ENet, 암호화"| H4
    ENG -. "mDNS _nvstream._tcp" .-> Host

    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class WS,ENG sel
```

구간별 근거:

| 구간 | 근거 |
|---|---|
| mDNS 서비스 `_nvstream._tcp.local.`로 검색 | `engine/src/discovery.rs`(`mdns-sd`) |
| HTTP/HTTPS로 호스트 정보 확인과 페어링 | `engine/src/control.rs`(`getservercert`, `clientchallenge`, `pairchallenge`, 인증서 고정) |
| 앱 목록, 실행, 재개, 취소 | `engine/src/control.rs`(`applist`, `launch`, `resume`, `cancel`) |
| 스트림 시작 | `engine/src/rtsp.rs`가 암호화 RTSP 세션 구성(`X-GS-ClientVersion: 14`) |
| 영상·음성 | `engine/src/media.rs`(UDP, Opus), `playback.rs`(고정된 `ffmpeg.exe` 프로세스로 디코딩) |
| 입력 | `engine/src/input.rs`(`rusty_enet`의 ENet, 암호화 패킷, 호스트의 HDR 모드 메시지) |

## 2. 저장소 모듈과 책임

```mermaid
flowchart TB
    subgraph ui["ui/ : Selene 작업 공간 UI (Python + Qt Quick)"]
        main["main.py, Main.qml, Shell.qml, Web.qml"]
        pages["페이지: 스튜디오, 분할, 기기,<br/>배치, 설정"]
    end
    subgraph engine["engine/ : Rust 크레이트 moonlight-workspace"]
        lib["lib.rs: 작업 공간 문서,<br/>배치 트리, 프리셋, 가져오기·내보내기"]
        proto["control, rtsp, discovery,<br/>media, playback, input, hdr"]
        xfer["transfer, presence, web_profile"]
        abi["examples/moon151.rs:<br/>C ABI ml_call / ml_frame"]
    end
    subgraph deps["패키징"]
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

| 모듈 | 책임 |
|---|---|
| `app/` | 현재 빌드가 쓰는 공용 파일만 있습니다: `version.txt`, `moonlight.ico`(설치 파일 아이콘), `res/fonts/`(엔진에 포함). |
| `ui/` | fork의 Qt Quick 작업 공간. 다섯 페이지(스튜디오, 분할, 기기, 배치, 설정), 내장 웹 칸, `ui/main.py`의 Rust DLL 연결부. 옆에 있는 다수의 `*.py`는 검증·QA 스크립트입니다. |
| `engine/` | fork의 Rust 크레이트. `lib.rs`는 작업 공간 문서(칸, 분할 배치 트리, 프리셋)와 검증을 담고, 프로토콜 모듈은 페어링, RTSP, UDP 미디어, FFmpeg 디코딩, ENet 입력, 파일·텍스트 전송을 구현합니다. `examples/moon151.rs`가 JSON 명령 진입점 `ml_call`과 프레임 getter `ml_frame`을 가진 `moon151.dll`로 내보냅니다(`handoff/engine/ABI.md`). |
| `Build.ps1`, `scripts/` | 패키징: `ui/main.py`를 `Selene` 이름으로 PyInstaller 빌드, 고정 FFmpeg 런타임 검사, 런타임 DLL 검증, MSI 스크립트. |
| `tests/`, `engine/tests` | 브랜딩·설치 스테이징 Python 테스트, Rust 테스트. |

`engine/src/main.rs`와 그것만 쓰는 파일들(`library.rs`, `studio.rs`, `sidebar.rs` 등)은 이력 보존용 옛 코드입니다.
`Cargo.toml`이 `autobins = false`이고 `moon151` cdylib 예제와 `src/cli.rs` 명령줄 도구만 빌드하며,
`handoff/engine/README.md`도 같은 내용을 적고 있습니다.

## 3. 핵심 데이터 흐름

### 3.1 페어링과 스트림 시작 (Rust 엔진 경로)

```mermaid
sequenceDiagram
    participant U as ui/ (QML + Python)
    participant E as engine (moon151.dll)
    participant H as 호스트
    U->>E: ml_call {op: pair, address}
    E->>H: HTTP pair: getservercert, clientchallenge, pairchallenge
    H-->>E: 서버 인증서 (이후 고정)
    E-->>U: 호스트에 입력할 PIN, state.pair
    U->>E: ml_call {op: connect, id}
    E->>H: HTTPS serverinfo, applist, 이어서 launch 또는 resume
    E->>H: 암호화 RTSP describe, setup
    H-->>E: UDP로 RTP 영상·음성
    E->>E: 고정 ffmpeg.exe로 디코딩, Opus를 PCM으로
    U->>E: 틱마다 ml_frame(slot)
    E-->>U: 해당 칸의 최신 화면
    U->>E: ml_call {op: input, id, generation, ...}
    E->>H: ENet으로 암호화 입력 전송
```

근거: `engine/src/control.rs`, `rtsp.rs`, `media.rs`, `playback.rs`, `input.rs`, `examples/moon151.rs`, `handoff/engine/ABI.md`의 op 목록.
UI는 `state`를 폴링해 페어링, 재시도, 입력 해제 전환을 진행합니다.

### 3.2 다중 칸 작업 공간과 입력 전달

```mermaid
flowchart LR
    doc["workspace.json<br/>(칸, 배치 트리, 프리셋)"] --> eng["엔진: 검증 후 적용"]
    eng --> sessions["PC 칸마다 세션 하나<br/>(slot, generation)"]
    sessions --> frames["ml_frame: slot별 화면"]
    frames --> stage["스튜디오 / 분할 무대"]
    web["웹 칸<br/>(Qt WebEngine, Web.qml)"] --> stage
    kb["키보드, 마우스"] --> route["입력은 선택한 한 칸에만 전달"]
    route -->|"ml_call input<br/>generation 포함"| sessions

    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class doc,eng,sessions,frames,stage,web,kb,route sel
```

세션마다 `generation` 번호가 있고, 엔진은 오래된 generation을 거부합니다(`handoff/engine/ABI.md`). 그래서 교체된 세션을 겨냥한
입력이 후속 세션에 전달되지 않습니다. 웹 칸은 엔진이 아니라 Qt가 그립니다.

## 4. 원본 대비 이 fork가 더하거나 바꾼 것

| 영역 | 원본 moonlight-qt | 이 fork | 위치 |
|---|---|---|---|
| 다중 호스트 보기 | 클라이언트 창 하나에 스트림 하나 | Qt Quick 작업 공간 UI | `ui/` |
| 자체 스트림 엔진 | 없음(Qt 클라이언트뿐) | 자체 페어링·RTSP·미디어·입력·전송 코드를 가진 Rust 크레이트 | `engine/` |
| 파일·텍스트 전송 | 비교하지 않음 | 작업 공간 UI에서 선택한 세션으로 확인 후 전송 | `engine/src/transfer.rs`, `ui/` |
| 언어 | Weblate 번역 | 한국어 문구와 번들 Pretendard·Noto Sans KR 글꼴 추가 | `app/res/fonts/`, `ui/` |
| Windows 패키징 | 원본 스크립트 | FFmpeg SHA-256 런타임 검사, 런타임 DLL 검증, MSI 검사 | `scripts/`, `Build.ps1` |
| 이름·아이콘 | Moonlight | Selene(`Selene.exe`, 설정 경로 유지) | `NOTICE`, `branding/` |
| Qt 클라이언트 | 원본 제품 | 이 브랜치에서 제거 | `archive/old-ui` |

비교 기준은 `NOTICE`에 적힌 원본 리비전 `f36f2c67`입니다. "찾지 못함"은 저장소를 검색해 찾지 못했다는 뜻이며, 이 문서를 위해
원본과의 비교를 다시 실행하지는 않았습니다.

## 확인하지 못한 것

- **Helios 내부.** Helios 저장소는 읽지 않았습니다. Helios가 Sunshine과 무엇이 다른지, Selene이 Helios 고유 기능을 쓰는지는 적지 않았습니다.
- 실제 동작. 이 문서를 위해 빌드하거나 실행하지 않았습니다. 흐름은 소스에서 읽은 것이며, `handoff/engine` 문서는 물리 입력, 하드웨어
  디코딩, LAN 검색, 실제 전송이 그들의 검사 범위 밖이라고 적고 있습니다.
- 엔진이 쓰는 ENet 입력 포트와 RTP 포트가 모든 설정에서 Sunshine 기본값과 일치하는지.
