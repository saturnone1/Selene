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

Selene은 [Sunshine](https://github.com/LizardByte/Sunshine) 같은 GameStream 프로토콜 호스트에 접속하는 PC 클라이언트입니다.
Moonlight 클라이언트(페어링, 호스트 검색, 하드웨어 영상 디코딩, 입력)를 그대로 두고, 여러 호스트를 한 창에서 보는 작업 공간 창,
텍스트 클립보드 교환, 번들 글꼴을 포함한 한국어 화면 문구, 인터넷이 없는 PC를 겨냥한 Windows 패키징 스크립트를 더했습니다.
내부 이름, 프로토콜, 실행 파일 이름(`Moonlight.exe`), 설정 경로는 Moonlight 그대로라서 기존 페어링과 설정이 계속 동작합니다.

## 화면

아래는 `ui/`(Qt Quick, `ui/Main.qml`)의 실제 다중 접속 작업 공간 화면을, UI 코드를 바꾸지 않고 화면 밖(오프스크린)에서 그린 것입니다.
이 인터페이스에 데이터를 넣는 엔진 라이브러리를 이 README를 쓴 PC에서 쓸 수 없어, 저장소 밖의 임시 스크립트가 예시 내용을 넣었습니다.

- 문서용 전용 주소(`192.0.2.x`)를 쓴 지어낸 PC 4대,
- **PC 칸 2개는 직접 그린 원본 예시 화면**(데스크톱, 코드 편집기)이며 실제 원격 영상이 아닙니다,
- **웹 칸 2개는 직접 만든 예시 페이지**(제품 문서 페이지, 상태 대시보드, 모두 가상의 내용)를 실제 내장 브라우저로 불러온 것입니다.

배치, 메뉴, 버튼, 문구는 실제 그대로이고 실제 호스트·주소·기기 이름은 나오지 않습니다.

| 스튜디오: 웹 칸을 크게, 띠에 PC·웹 칸 | 분할: PC 2대와 웹 페이지 2개를 한 무대에 |
|---|---|
| ![스튜디오](docs/images/selene-studio.png) | ![분할](docs/images/selene-split.png) |

| 상단 가장자리에서 여는 빠른 배치 메뉴 | 화면 추가: 웹 UI 또는 PC 연결 |
|---|---|
| ![빠른 배치 메뉴](docs/images/selene-menu.png) | ![화면 추가](docs/images/selene-add-web.png) |

| 배치: 1~9칸, 소스 배정, 교환 | 배치 편집: 구분선을 끌어 비율 조절 |
|---|---|
| ![배치](docs/images/selene-layout.png) | ![배치 편집](docs/images/selene-layout-edit.png) |

| 기기: 등록 PC, 검색, 전체 상태 확인, LAN 검색 |
|---|
| ![기기](docs/images/selene-devices.png) |

포함하지 않은 것: 실제 원격 영상, 무대 위 칸 이동 핸들(별도의 가장자리 오버레이라 오프스크린 캡처에 들어가지 않음), `app/` 클라이언트의
Qt Widgets 작업 공간 창. 배치 페이지에서 웹 칸은 UI가 원래 그렇듯 페이지 대신 자리표시 아이콘으로 보입니다. 영어 화면은
[영어 README](README.md)에 있습니다.

## 주요 기능

아래 항목은 모두 이 저장소의 소스에서 확인했습니다.

- **다중 접속 작업 공간 UI**(`ui/Main.qml`, `ui/main.py`로 실행). 한 창에 다섯 페이지가 있습니다: **스튜디오**(한 칸을 크게, 나머지는 띠로,
  이전·다음 버튼), **분할**(모든 칸을 한 무대에, 가장자리 메뉴로 빠른 배치), **기기**(등록 PC, 검색, 전체 상태 확인, LAN 검색, PC 추가,
  화면 추가, 파일·텍스트 전송), **배치**(1~9칸, 끌어놓기 또는 두 번 클릭 교환 미리보기, PC·웹 소스 배정(한 칸마다 Sunshine/GameStream PC 또는 웹 페이지를 보이며 웹 칸과 PC 칸을 함께 열 수 있음), 비율 조절, 빠른 교환,
  적용·되돌리기), **설정**. 칸을 별도 창으로 분리할 수 있고 입력은 선택한 한 칸에 전달됩니다. Rust `engine/` 라이브러리(`moon151.dll`)가
  필요하며 `Build.ps1`이 이를 Windows `Moonlight.exe`로 패키징합니다.
- **Qt 클라이언트의 다중 호스트 작업 공간 창**(`app/workspace/`, Qt Widgets). 메인 창의 작업 공간 버튼이나 명령줄 `workspace` 동작으로
  엽니다. 저장 가능한 배치(프리셋), JSON 내보내기·가져오기, 열 때 자동 연결 옵션, 재연결 처리, 검색·연결 시간 설정이 있는 호스트 관리가 들어 있습니다.
- **텍스트 클립보드 교환.** 이 PC와 활성 스트리밍 세션 사이에서 텍스트를 주고받습니다(`app/streaming/clipboardsync.cpp`). 설정으로 끌 수
  있고, 1 MiB 이하의 UTF-8 일반 텍스트만 교환합니다. 호스트도 지원해야 하며,
  [docs/moonlight-readme.md](docs/moonlight-readme.md)에는 맞는 Sunshine 빌드가 필요하다고 적혀 있으나 여기서는 시험하지 못했습니다.
- **한국어 화면 문구**(메인 창, 설정, 작업 공간)와 번들 Pretendard·Noto Sans KR 글꼴(SIL OFL, `app/res/fonts/`).
- **메인 창에서 업데이트·Discord 버튼 제거**(`app/gui/main.qml`). 원본 메인 창에는 이 버튼들이 있습니다.
- **인터넷 없는 PC용 Windows 패키징.** `scripts/ffmpeg_runtime.py`는 고정된 FFmpeg 9.1 런타임 파일을 SHA-256으로 검사하고,
  `scripts/validate-windows-runtime.py`는 배포 폴더의 누락된 런타임 DLL을 검사하며, `scripts/Test-MoonlightMsi.ps1`은 만든 MSI를
  검사합니다. 네트워크가 완전히 없는 환경에서 동작하는지는 시험하지 않았습니다.
- **`engine/`의 Rust 크레이트**(`moonlight-workspace`, 라이브러리 `moon151`과 명령줄 도구). `ui/` 작업 공간 뒤에서 동작하며 `Build.ps1`이
  `moon151.dll`을 요구합니다. `app/` Qt 클라이언트의 스트리밍 핵심은 여전히 moonlight-common-c와 FFmpeg입니다.
- **나머지는 Moonlight 그대로.** 이 fork에서 삭제한 원본 파일은 없습니다(원본 `f36f2c67`과 비교). 하드웨어 가속 디코딩,
  H.264/HEVC/AV1, HDR, 서라운드 사운드, 게임패드 지원 같은 기본 기능은 Moonlight의 것이며 자세한 내용은 원본 프로젝트를 보세요.

## Moonlight와 비교

| 영역 | Moonlight(원본) | Selene |
|---|---|---|
| 이름·아이콘 | Moonlight | Selene(창 제목, 작업 공간 UI·창, Windows 파일 속성, 설치 제품 이름, 한국어 문구, 아이콘) |
| 여러 호스트 동시 | 클라이언트 창 하나에 스트림 하나 | 다중 접속 작업 공간 UI(스튜디오·분할·기기·배치 페이지)와 Qt 클라이언트의 작업 공간 창 |
| 텍스트 클립보드 교환 | 원본 클라이언트에 없음 | 설정으로 제어하는 활성 세션과의 텍스트 교환 |
| 화면 언어 | Weblate 번역 | 같은 번역에 더해 추가 화면의 한국어 문구와 번들 한국어 글꼴 |
| 업데이트·Discord 버튼 | 메인 창에 있음 | 메인 창에서 제거 |
| Windows 패키징 | 원본 스크립트 | 추가로 FFmpeg 런타임 SHA-256 검사, 런타임 검증, MSI 검사 스크립트 |
| Rust 코드 | 없음 | `Build.ps1`이 쓰는 `engine/` 크레이트 |
| 핵심 클라이언트·디코더 | 원본이 유지 | 같은 코드 기반, 원본 `f36f2c67`(2026-12-25)까지 병합 |
| 지원·릴리스 | Moonlight 프로젝트가 공식 제공 | Moonlight 프로젝트 지원 없음. 이 fork가 있는 그대로 제공하며 아직 릴리스를 게시하지 않았음 |
| 라이선스 | GPL-3.0 | GPL-3.0-only, 같은 LICENSE, 원본 고지 유지 |

"원본에 없음"과 "없음"은 비교한 시점의 원본 소스에서 찾지 못했다는 뜻입니다. 스트리밍 속도·화질·지연이 Moonlight보다 낫다고 주장하지
않습니다. 여기서 측정하지 않았기 때문입니다.

## 설치와 빌드

Selene은 소스에서 빌드합니다. 이 저장소에는 아직 릴리스가 없어 연결할 설치 파일이 없습니다. 이후 릴리스가 생기면 해당 소스 리비전에서
빌드한 것이어야 합니다(아래 라이선스 절 참고).

1. 서브모듈과 함께 복제: `git clone --recurse-submodules https://github.com/saturnone1/Moonlight.git`
2. 플랫폼별 요구사항과 절차는 [docs/moonlight-readme.md](docs/moonlight-readme.md#building)를 따릅니다(이전 README를 안내 문구 외에는
   그대로 보관한 문서입니다). Windows는 MSVC 키트의 Qt 6.11, Visual Studio, `setup-deps.ps1`을 준비한 뒤 `qmake` 또는
   `scripts\build-arch.bat`을 씁니다. macOS는 Qt 6.11, Xcode, `setup-deps.py`, Linux는 그 문서에 적힌 패키지가 필요합니다.
3. 고정 FFmpeg 런타임을 쓰는 Windows 작업 공간 빌드: `Build.ps1 -FFmpegDir <폴더>`(해당 문서의 패키징 절 참고).
   `engine/`에서 빌드한 `engine/bin/moon151.dll`이 필요합니다.
4. 테스트: `tests/workspace`, `tests/clipboard`, `tests/localhostguard`는 qmake 테스트 프로젝트(각 README에 방법이 있음),
   `tests/runtime`은 설치 스테이징용 Python 테스트, `engine/`에는 Rust 테스트(`cargo test`)가 있습니다. 이번 README 변경에서는 실행하지 않았습니다.
5. PC 목록에서 호스트와 페어링한 뒤 스트림을 시작합니다.

## 라이선스, 고지, 소스 제공

- Selene은 **GPL-3.0-only**입니다. [LICENSE](LICENSE)는 바꾸지 않았고 원본 저작권·라이선스 고지는 유지합니다.
  [NOTICE](NOTICE)에 수정 사실과 변경 기록 위치를 적었습니다.
- 이 fork에서 새로 쓴 파일에는 SPDX `GPL-3.0-only` 헤더와 저작권 줄이 있습니다.
- 서드파티 구성요소와 라이선스는 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md),
  [engine/THIRD_PARTY_LICENSES.md](engine/THIRD_PARTY_LICENSES.md), [licenses/third-party/](licenses/third-party)에 정리했습니다.
  FFmpeg 빌드 옵션, 바이너리에 든 Qt 버전처럼 확인하지 못한 항목은 그렇게 표시했으니 바이너리를 배포하기 전에 직접 확인하세요.
- **소스 제공.** Selene 바이너리를 받거나 배포하는 경우, 대응 소스는 그 바이너리를 빌드한 https://github.com/saturnone1/Moonlight 의 Git
  리비전과 `.gitmodules`에 적힌 서브모듈입니다. 바이너리를 배포하는 사람은 GPL 6조에 따라 그 소스를 제공해야 합니다. 이 저장소에는
  소스를 바이너리 패키지에 넣는 자동화가 없습니다.
- Selene은 Moonlight 공식 릴리스가 아닙니다. "Moonlight"와 로고는 각 소유자의 것이며 Selene은 자체 이름과 아이콘을 씁니다.
  법률 자문이 아닙니다.

원본 빌드·패키징 안내가 담긴 이전 README는 [docs/moonlight-readme.md](docs/moonlight-readme.md)에 보관했습니다.
