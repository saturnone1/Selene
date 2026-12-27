<div align="center">
  <img src="branding/selene/selene-512.png" alt="Selene 아이콘" width="160">
  <h1>Selene</h1>
  <h4>여러 호스트를 한 창에서 다루는 작업 공간을 갖춘, 폐쇄망용 Moonlight 게임·데스크톱 스트리밍 클라이언트.</h4>
  <p><a href="README.md">English</a> | <a href="README.ko.md">한국어</a></p>
</div>

> [!IMPORTANT]
> **Selene은 Moonlight Game Streaming Project의 [Moonlight(moonlight-qt)](https://github.com/moonlight-stream/moonlight-qt)를
> 가져와 개선한 비공식 fork입니다. Moonlight 프로젝트 및 원 저작자와 무관하며, 그들이 보증하거나 지원하지 않습니다.**
> Moonlight에서 파생되었으며 같은 라이선스(GPL-3.0)로 공개합니다.
> 공식 지원되는 클라이언트가 필요하면 [moonlight-stream/moonlight-qt](https://github.com/moonlight-stream/moonlight-qt)를 사용하세요.
> Selene 문제를 원본 프로젝트에 보고하지 마세요.

## Selene이란?

GameStream 프로토콜 호스트에 접속하는 PC 클라이언트입니다. 짝 호스트는 Sunshine 기반 fork인 [Helios](https://github.com/saturnone1/Helios)이며,
[Sunshine](https://github.com/LizardByte/Sunshine) 같은 다른 GameStream 호스트와도 호환됩니다.
자체 Rust 스트리밍 엔진(페어링, 호스트 검색, 영상 디코딩, 입력)을 쓰는 Windows x64용 다중 호스트 작업 공간이며, 확인 후 파일·텍스트 전송,
한국어 화면 문구, 인터넷이 없는 PC용 Windows 패키징을 갖췄습니다. 내부 이름과 프로토콜, 설정 경로는 유지합니다.
Windows 설치판은 `Selene.exe`를 실행합니다.
구형 Qt 클라이언트(`Moonlight.exe`, `app/`)는 이 브랜치에서 제거했으며, 소스는 [`archive/old-ui`](https://github.com/saturnone1/Selene/tree/archive/old-ui) 브랜치에 보관합니다.

| 스튜디오: 한 칸을 크게, 나머지는 띠로 | 분할: PC와 웹 페이지를 한 무대에 |
|---|---|
| ![스튜디오](docs/images/selene-studio.png) | ![분할](docs/images/selene-split.png) |

캡처는 예시 내용(`192.0.2.x`의 지어낸 PC, 직접 그린 예시 화면, 원본 예시 웹 페이지)이며 실제 원격 영상이 아닙니다. 더 많은 캡처와
만든 방법: [docs/features.ko.md](docs/features.ko.md#화면).

## 주요 기능

- **다중 접속 작업 공간**(`ui/`): 스튜디오·분할·기기·배치·설정 페이지, 1~9칸, PC 칸과 웹 칸 혼용.
- **확인 후 파일·텍스트 전송**: 선택한 세션과 주고받습니다.
- **텍스트 클립보드 자동 공유**: 입력 중인 Helios PC와 일반 텍스트를 양방향으로 복사합니다. 끌 수 있습니다.
- **멀티터치 직접 전달**: 지원하는 호스트에 손가락을 그대로 보내거나 터치패드 모드로 씁니다.
- **포터블 버전**: 설치 없이 폴더째 실행하고 설정과 페어링을 그 폴더에 저장합니다. 폴더를 공유하면 접속 권한도 넘어갑니다. [안내](docs/features.ko.md#포터블-버전)
- **명령줄 실행**: 페어링, 앱 목록, 스트리밍 시작과 종료, 작업 공간 열기를 명령이나 바로 가기로 합니다. [사용법](docs/features.ko.md#명령줄)
- **한국어 화면 문구**와 번들 Pretendard·Noto Sans KR 글꼴.
- **인터넷 없는 PC용 Windows 패키징**: 고정 FFmpeg 런타임 검사, 런타임 검증, MSI 검사.
- **Rust 엔진**(`engine/`)이 작업 공간 UI 뒤에서 동작.

자세한 설명과 Moonlight와의 비교: [docs/features.ko.md](docs/features.ko.md).

## 아키텍처

```mermaid
flowchart LR
    subgraph Client["Selene 클라이언트"]
        WS["ui/ 작업 공간 UI"]
        ENG["engine/ Rust 라이브러리"]
        WS --> ENG
    end
    Host["호스트: Helios (Sunshine 기반, GameStream 프로토콜)"]
    ENG <-->|"인증서 고정 HTTPS, RTSP, RTP, ENet"| Host
    classDef sel fill:#ffedd5,stroke:#c2410c,color:#3a1a05
    class WS,ENG sel
```

모듈, 데이터 흐름, 변경 목록:
[docs/architecture.ko.md](docs/architecture.ko.md).

## 설치와 빌드

Windows x64에서 소스로 빌드합니다. 아직 릴리스는 없습니다. Python 3.13, Rust(MSVC), Visual Studio C++, .NET을 설치한 뒤
`pwsh ./scripts/build-selene.ps1 -Version 6.2.0`을 실행합니다. 결과 EXE는 `dist/windows/6.2.0/`에 있습니다. 전체 절차와 테스트:
[docs/features.ko.md](docs/features.ko.md#설치와-빌드).

```
git clone https://github.com/saturnone1/Selene.git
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
  리비전과 그 리비전이 고정한 서브모듈입니다. 바이너리를 배포하는 사람은 GPL 6조에 따라 그 소스를 제공해야 합니다. 이 저장소에는
  소스를 바이너리 패키지에 넣는 자동화가 없습니다.
- Selene은 Moonlight 공식 릴리스가 아닙니다. "Moonlight"와 로고는 각 소유자의 것이며 Selene은 자체 이름과 아이콘을 씁니다.
  법률 자문이 아닙니다.

패키징 안내가 담긴 이전 README는 [docs/moonlight-readme.md](docs/moonlight-readme.md)에 보관했습니다.
