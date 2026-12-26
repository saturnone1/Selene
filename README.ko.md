<div align="center">
  <img src="branding/selene/selene-512.png" alt="Selene 아이콘" width="160">
  <h1>Selene</h1>
  <h4>여러 호스트를 한 창에서 다루는 작업 공간을 갖춘, 폐쇄망용 Moonlight 게임·데스크톱 스트리밍 클라이언트.</h4>
  <p><a href="README.md">English</a> | <a href="README.ko.md">한국어</a></p>
</div>

> [!IMPORTANT]
> **Selene은 Moonlight Game Streaming Project의 [Moonlight(moonlight-qt)](https://github.com/moonlight-stream/moonlight-qt)를
> 가져와 개선한 비공식 fork입니다. Moonlight 프로젝트 및 원 저작자와 무관하며, 그들이 보증하거나 지원하지 않습니다.**
> Moonlight 코드를 바탕으로 개선하고 같은 라이선스(GPL-3.0)로 공개합니다. 코드 대부분은 여전히 Moonlight의 것입니다.
> 공식 지원되는 클라이언트가 필요하면 [moonlight-stream/moonlight-qt](https://github.com/moonlight-stream/moonlight-qt)를 사용하세요.
> Selene 문제를 원본 프로젝트에 보고하지 마세요.

## Selene이란?

GameStream 프로토콜 호스트에 접속하는 PC 클라이언트입니다. 짝 호스트는 Sunshine 기반 fork인 [Helios](https://github.com/saturnone1/Helios)이며,
[Sunshine](https://github.com/LizardByte/Sunshine) 같은 다른 GameStream 호스트와도 호환됩니다.
Moonlight 클라이언트(페어링, 호스트 검색, 하드웨어 영상 디코딩, 입력)를 그대로 두고 다중 호스트 작업 공간, 텍스트 클립보드 교환,
한국어 화면 문구, 인터넷이 없는 PC용 Windows 패키징을 더했습니다. 내부 이름과 프로토콜, 설정 경로는 유지합니다.
Windows 설치판은 `Selene.exe`로 작업 공간을 열고, 별도 Qt 클라이언트는 `Moonlight.exe`를 사용합니다.

| 스튜디오: 한 칸을 크게, 나머지는 띠로 | 분할: PC와 웹 페이지를 한 무대에 |
|---|---|
| ![스튜디오](docs/images/selene-studio.png) | ![분할](docs/images/selene-split.png) |

캡처는 예시 내용(`192.0.2.x`의 지어낸 PC, 직접 그린 예시 화면, 원본 예시 웹 페이지)이며 실제 원격 영상이 아닙니다. 더 많은 캡처와
만든 방법: [docs/features.ko.md](docs/features.ko.md#화면).

## 주요 기능

- **다중 접속 작업 공간**(`ui/`): 스튜디오·분할·기기·배치·설정 페이지, 1~9칸, PC 칸과 웹 칸 혼용.
- **Qt 클라이언트의 다중 호스트 작업 공간 창**(`app/workspace/`): 저장 배치, JSON 가져오기·내보내기.
- **텍스트 클립보드 교환**(`app/streaming/clipboardsync.cpp`): 활성 세션과 교환, 설정으로 끌 수 있음.
- **한국어 화면 문구**와 번들 Pretendard·Noto Sans KR 글꼴.
- **인터넷 없는 PC용 Windows 패키징**: 고정 FFmpeg 런타임 검사, 런타임 검증, MSI 검사.
- **Rust 엔진**(`engine/`)이 작업 공간 UI 뒤에서 동작. 나머지는 Moonlight 그대로입니다.

자세한 설명과 Moonlight와의 비교: [docs/features.ko.md](docs/features.ko.md).

## 아키텍처

```mermaid
flowchart LR
    subgraph Client["Selene 클라이언트"]
        QT["app/ Qt 클라이언트"]
        WS["ui/ 작업 공간 UI"]
        ENG["engine/ Rust 라이브러리"]
        WS --> ENG
    end
    Host["호스트: Helios (Sunshine 기반, GameStream 프로토콜)"]
    QT <-->|"HTTP/HTTPS, RTSP, UDP"| Host
    ENG <-->|"인증서 고정 HTTPS, RTSP, RTP, ENet"| Host
    classDef up fill:#dbeafe,stroke:#1d4ed8,color:#0b1b3a
    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class QT up
    class WS,ENG sel
```

파란색은 원본 Moonlight 코드, 주황색은 이 fork가 더한 부분입니다. 모듈, 데이터 흐름, 변경 목록:
[docs/architecture.ko.md](docs/architecture.ko.md).

## 설치와 빌드

소스에서 빌드합니다. 아직 릴리스는 없습니다. 서브모듈과 함께 복제한 뒤 플랫폼별 절차는
[docs/moonlight-readme.md](docs/moonlight-readme.md#building)를 따르세요(Qt 6.11, `setup-deps`, `qmake`). Windows x64 작업 공간 설치 파일은
`pwsh ./scripts/build-selene.ps1 -Version 6.2.0`으로 빌드합니다. 결과 EXE는 `dist/windows/6.2.0/`에 있습니다. 전체 절차와 테스트:
[docs/features.ko.md](docs/features.ko.md#설치와-빌드).

```
git clone --recurse-submodules https://github.com/saturnone1/Selene.git
```

## Moonlight 기반

Selene은 [moonlight-stream/moonlight-qt](https://github.com/moonlight-stream/moonlight-qt)(GPL-3.0)를 바탕으로 하며 원본 리비전
`f36f2c67`까지 병합했습니다. 이전 README는 [docs/moonlight-readme.md](docs/moonlight-readme.md)에 보관했습니다.

## 라이선스, 고지, 소스 제공

- Selene은 **GPL-3.0-only**입니다. [LICENSE](LICENSE)는 바꾸지 않았고 원본 저작권·라이선스 고지는 유지합니다.
  [NOTICE](NOTICE)에 수정 사실과 변경 기록 위치를 적었습니다.
- 이 fork에서 새로 쓴 파일에는 SPDX `GPL-3.0-only` 헤더와 저작권 줄이 있습니다.
- 서드파티 구성요소와 라이선스는 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md),
  [engine/THIRD_PARTY_LICENSES.md](engine/THIRD_PARTY_LICENSES.md), [licenses/third-party/](licenses/third-party)에 정리했습니다.
  FFmpeg 빌드 옵션, 바이너리에 든 Qt 버전처럼 확인하지 못한 항목은 그렇게 표시했으니 바이너리를 배포하기 전에 직접 확인하세요.
- **소스 제공.** Selene 바이너리를 받거나 배포하는 경우, 대응 소스는 그 바이너리를 빌드한 https://github.com/saturnone1/Selene 의 Git
  리비전과 `.gitmodules`에 적힌 서브모듈입니다. 바이너리를 배포하는 사람은 GPL 6조에 따라 그 소스를 제공해야 합니다. 이 저장소에는
  소스를 바이너리 패키지에 넣는 자동화가 없습니다.
- Selene은 Moonlight 공식 릴리스가 아닙니다. "Moonlight"와 로고는 각 소유자의 것이며 Selene은 자체 이름과 아이콘을 씁니다.
  법률 자문이 아닙니다.

원본 빌드·패키징 안내가 담긴 이전 README는 [docs/moonlight-readme.md](docs/moonlight-readme.md)에 보관했습니다.
