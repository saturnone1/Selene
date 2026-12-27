# Selene 기능, 비교, 빌드 상세

[English](features.md) | [README](../README.ko.md) | [아키텍처](architecture.ko.md)

README에서 옮겨 온 긴 설명입니다. 구형 Qt 클라이언트(`Moonlight.exe`, `app/`)는 이 브랜치에 없으며, 소스는
[`archive/old-ui`](https://github.com/saturnone1/Selene/tree/archive/old-ui) 브랜치에 있습니다.

## 주요 기능

아래 항목은 모두 이 저장소의 소스에서 확인했습니다.

- **다중 접속 작업 공간 UI**(`ui/Main.qml`, `ui/main.py`로 실행). 한 창에 다섯 페이지가 있습니다: **스튜디오**(한 칸을 크게, 나머지는 띠로,
  이전·다음 버튼), **분할**(모든 칸을 한 무대에, 가장자리 메뉴로 빠른 배치), **기기**(등록 PC, 검색, 전체 상태 확인, LAN 검색, PC 추가,
  화면 추가, 파일·텍스트 전송), **배치**(1~9칸, 끌어놓기 또는 두 번 클릭 교환 미리보기, PC·웹 소스 배정(한 칸마다 Sunshine/GameStream PC 또는 웹 페이지를 보이며 웹 칸과 PC 칸을 함께 열 수 있음), 비율 조절, 빠른 교환,
  적용·되돌리기), **설정**. 칸을 별도 창으로 분리할 수 있고 입력은 선택한 한 칸에 전달됩니다. Rust `engine/` 라이브러리(`moon151.dll`)가
  필요하며 `Build.ps1`이 이를 Windows `Selene.exe`로 패키징합니다.
- **파일·텍스트 전송.** 확인을 거쳐 선택한 세션과 주고받습니다(`ui/sharing.py`, `engine/src/transfer.rs`).
- **텍스트 클립보드 자동 공유.** 설정 > 입력 장치 > 텍스트 클립보드 자동 공유(기본 켜기, `engine/src/clipboard.rs`). 1 MiB까지의 일반 텍스트를
  지금 입력을 받는 세션 하나와 양방향으로 주고받습니다. Helios의 `/clipboard`를 쓰며, 한 호스트에서 온 텍스트를 다른 호스트로 보내지 않습니다.
  Sunshine에는 이 기능이 없어 확인 후 전송만 쓸 수 있습니다.
- **멀티터치 직접 전달.** 설정 > 입력 장치 > 터치 입력 방식(`engine/src/touchpad.rs`). 터치를 지원하는 호스트(Sunshine, Helios)에는 손가락마다
  위치·압력·접촉 크기를 보냅니다. 지원하지 않는 호스트이거나 터치패드 모드를 고르면 상대 이동 터치패드로 동작합니다. 화면 맨 위를 누르면
  Selene 메뉴 버튼은 그대로 나타납니다.
- **포터블 버전**(`ui/portable.py`). [포터블 버전](#포터블-버전) 절을 참고하세요.
- **명령줄 실행**(`ui/cli.py`). `pair`, `list`, `quit`, `stream`, `open` 명령입니다. [명령줄](#명령줄) 절을 참고하세요.
- **HDR 출력.** 설정 > 영상 > HDR 출력(기본 끄기, `ui/hdr.py`, `engine/src/hdr.rs`). HDR 호스트의 10비트 HEVC·AV1을 받습니다. HDR이 켜진
  Windows 모니터에서는 창이 scRGB 스왑체인으로 바뀌고 버튼과 글자는 시스템의 SDR 밝기를 따릅니다. 다른 모니터에는 SDR로 톤 매핑해 보입니다.
  10비트를 지원하지 않는 호스트는 SDR로 재생합니다. 실제 HDR 모니터에서는 아직 확인하지 못했습니다.
- **한국어 화면 문구**와 엔진에 포함되는 Pretendard·Noto Sans KR 글꼴(SIL OFL, `app/res/fonts/`).
- **인터넷 없는 PC용 Windows 패키징.** `scripts/ffmpeg_runtime.py`는 고정된 FFmpeg 9.1 런타임 파일을 SHA-256으로 검사하고,
  `scripts/validate-windows-runtime.py`는 배포 폴더의 누락된 런타임 DLL을 검사하며, `scripts/Test-MoonlightMsi.ps1`은 만든 MSI를
  검사합니다. 네트워크가 완전히 없는 환경에서 동작하는지는 시험하지 않았습니다.
- **`engine/`의 Rust 크레이트**(`moonlight-workspace`, 라이브러리 `moon151`과 명령줄 도구). `ui/` 작업 공간 뒤에서 동작하며 `Build.ps1`이
  `moon151.dll`을 요구합니다. 영상은 고정된 `ffmpeg.exe`로 디코딩합니다.

## 포터블 버전

`Selene-<버전>-windows-<아키텍처>-portable.zip`은 설치 없이 쓰기가 되는 폴더 어디서나 실행됩니다. 압축을 풀고 `Selene.exe`를 실행하세요.
설정, 등록한 PC, 페어링 정보, 캐시를 옆의 `data` 폴더에 저장하므로 폴더째 다른 PC로 옮길 수 있습니다.

- **`data` 폴더를 가진 사람은 페어링한 PC에 그대로 접속할 수 있습니다.** 설치판은 인증 키를 Windows 계정으로 암호화하지만, 포터블 버전은
  다른 PC에서도 열려야 하므로 암호화하지 않고 저장합니다(`data/identity/identity.pem`). 첫 실행 때 알려 주고, 이후에는 설정 > 포터블 버전 안내에서 볼 수 있습니다.
- 다른 사람에게 줄 때는 `data`를 먼저 지우세요. 폴더를 잃어버렸다면 각 호스트에서 이 기기의 페어링을 해제하세요.
- 업데이트할 때는 새 버전을 새 폴더에 풀고 `data`를 옮기세요. 설치판의 페어링은 가져오지 않으므로 다시 페어링해야 합니다.
- 프로그램 옆의 `portable.dat` 파일이 이 방식을 켭니다. AppImage도 옆에 `portable.dat`를 두면 같습니다. macOS는 지원하지 않습니다.
- 설치판과 달리 Windows 방화벽 규칙을 추가하지 않으므로, 처음 LAN을 검색할 때 Windows가 물어볼 수 있습니다.

## 명령줄

| 명령 | 하는 일 |
|---|---|
| `Selene-cli pair HOST [--pin 1234]` | 호스트와 페어링합니다. 호스트에 입력할 PIN을 보여 주고 결과를 기다립니다 |
| `Selene-cli list HOST [--csv]` | 앱 목록을 출력합니다 |
| `Selene-cli stream HOST APP [옵션]` | 앱 하나를 별도 창으로 스트리밍합니다. 저장된 설정을 쓰고, 옵션은 이번 실행에만 우선합니다 |
| `Selene-cli quit HOST` | 호스트에서 실행 중인 앱을 종료해 스트리밍을 끝냅니다 |
| `Selene-cli open [배치 이름] [--connect]` | 작업 공간을 엽니다. 저장한 배치 이름을 줄 수 있고, `--connect`는 보이는 칸을 연결합니다 |

- `HOST`에는 주소, `주소:포트`, 등록된 PC 이름을 쓸 수 있습니다. 옵션 목록은 `Selene-cli stream --help`로 봅니다
  (`--1080`, `--fps 60`, `--bitrate 20000`, `--video-codec HEVC`, `--display-mode fullscreen`, `--no-vsync` 등).
- Windows에서는 `Selene.exe` 옆의 `Selene-cli.cmd`가 명령이 끝날 때까지 기다립니다. 바로 가기에는 `Selene.exe`에 같은 명령을
  써도 되지만, 명령 프롬프트는 이를 기다리지 않습니다. Linux와 macOS에서는 프로그램에 명령을 바로 붙입니다.
- 종료 코드: 0 성공, 1 실패(이유는 stderr), 2 잘못된 사용법. 바로 가기로 실행한 `stream`이나 `open`이 실패하면 작업 공간이
  열리면서 이유를 보여 줍니다.
- `pair`는 Selene을 닫고 실행하세요. 열려 있는 창이 기기 목록을 자기 내용으로 덮어쓸 수 있습니다. 페어링 자체는 유지됩니다.

## Moonlight와 비교

| 영역 | Moonlight(원본) | Selene |
|---|---|---|
| 이름·아이콘 | Moonlight | Selene(창 제목, 작업 공간 UI, Windows 파일 속성, 설치 제품 이름, 한국어 문구, 아이콘) |
| 여러 호스트 동시 | 클라이언트 창 하나에 스트림 하나 | 다중 접속 작업 공간 UI(스튜디오·분할·기기·배치 페이지) |
| 파일·텍스트 전송 | 원본 클라이언트에 없음 | 확인 후 선택한 세션과 전송 |
| 텍스트 클립보드 | 원본 클라이언트에 없음 | Helios 호스트의 활성 세션과 자동 공유, 끌 수 있음 |
| 화면 언어 | Weblate 번역 | 번들 번역표(`ui/assets/legacy_locales.json`)와 한국어 문구·글꼴 |
| Windows 패키징 | 원본 스크립트 | 추가로 FFmpeg 런타임 SHA-256 검사, 런타임 검증, MSI 검사 스크립트 |
| Rust 코드 | 없음 | `Build.ps1`이 쓰는 `engine/` 크레이트 |
| 플랫폼 | Windows, macOS, Linux, Steam Link | Windows x64 |
| 핵심 클라이언트·디코더 | Qt 클라이언트, 원본이 유지 | Rust 엔진과 고정 FFmpeg. Qt 클라이언트는 제거함 |
| 지원·릴리스 | Moonlight 프로젝트가 공식 제공 | Moonlight 프로젝트 지원 없음. 이 fork가 있는 그대로 제공하며 아직 릴리스를 게시하지 않았음 |
| 라이선스 | GPL-3.0 | GPL-3.0-only, 같은 LICENSE, 원본 고지 유지 |

"원본에 없음"과 "없음"은 비교한 시점의 원본 소스에서 찾지 못했다는 뜻입니다. 스트리밍 속도·화질·지연이 Moonlight보다 낫다고 주장하지
않습니다. 여기서 측정하지 않았기 때문입니다.

## 설치와 빌드

Selene은 소스에서 빌드합니다. 이 저장소에는 아직 릴리스가 없어 연결할 설치 파일이 없습니다. 이후 릴리스가 생기면 해당 소스 리비전에서
빌드한 것이어야 합니다(아래 라이선스 절 참고).

1. Python 3.13, Rust(MSVC), C++ 도구와 Windows SDK가 든 Visual Studio, .NET을 설치합니다. Windows x64 전용입니다.
2. 복제: `git clone https://github.com/saturnone1/Selene.git`. 서브모듈은 없습니다.
3. `pwsh ./scripts/build-selene.ps1 -Version 6.2.0`을 실행합니다. 해시를 확인한 의존성을 내려받아 `engine/`과 `ui/`를 빌드하고
   설치 파일을 `dist/windows/6.2.0/`에 만듭니다. [패키징 안내](moonlight-readme.md#windows-installer-packaging)를 참고하세요.
4. 테스트: `python -m unittest discover -s tests/runtime`(패키징), `python ui/sharing_checks.py`(전송), `python ui/top_menu_checks.py`(상단 메뉴 버튼, 화면 밖 실행), `python ui/portable_checks.py`(포터블 버전, 실행 방법은 파일 첫머리), `python ui/cli_checks.py`(명령줄, 실행 방법은 파일 첫머리), `engine/`에서 `cargo test`.
   Rust 테스트에는 `build-selene.ps1`이 설정하는 `OPENSSL_*` 변수와 `PATH`에 넣은 `.build-tools/runtime-*` 폴더가 필요합니다.
5. PC 목록에서 호스트와 페어링한 뒤 스트림을 시작합니다.

## 화면

아래는 `ui/`(Qt Quick, `ui/Main.qml`)의 실제 다중 접속 작업 공간 화면을, UI 코드를 바꾸지 않고 화면 밖(오프스크린)에서 그린 것입니다.
이 인터페이스에 데이터를 넣는 엔진 라이브러리를 이 README를 쓴 PC에서 쓸 수 없어, 저장소 밖의 임시 스크립트가 예시 내용을 넣었습니다.

- 문서용 전용 주소(`192.0.2.x`)를 쓴 지어낸 PC 4대,
- **PC 칸 2개는 직접 그린 원본 예시 화면**(데스크톱, 코드 편집기)이며 실제 원격 영상이 아닙니다,
- **웹 칸 2개는 직접 만든 예시 페이지**(제품 문서 페이지, 상태 대시보드, 모두 가상의 내용)를 실제 내장 브라우저로 불러온 것입니다.

배치, 메뉴, 버튼, 문구는 실제 그대로이고 실제 호스트·주소·기기 이름은 나오지 않습니다.

| 스튜디오: 웹 칸을 크게, 띠에 PC·웹 칸 | 분할: PC 2대와 웹 페이지 2개를 한 무대에 |
|---|---|
| ![스튜디오](images/selene-studio.png) | ![분할](images/selene-split.png) |

| 상단 가장자리의 버튼을 클릭해 여는 빠른 배치 메뉴 | 화면 추가: 웹 UI 또는 PC 연결 |
|---|---|
| ![빠른 배치 메뉴](images/selene-menu.png) | ![화면 추가](images/selene-add-web.png) |

| 배치: 1~9칸, 소스 배정, 교환 | 배치 편집: 구분선을 끌어 비율 조절 |
|---|---|
| ![배치](images/selene-layout.png) | ![배치 편집](images/selene-layout-edit.png) |

| 기기: 등록 PC, 검색, 전체 상태 확인, LAN 검색 |
|---|
| ![기기](images/selene-devices.png) |

포함하지 않은 것: 실제 원격 영상, 무대 위 칸 이동 핸들(별도의 가장자리 오버레이라 오프스크린 캡처에 들어가지 않음). 배치 페이지에서 웹 칸은 UI가 원래 그렇듯 페이지 대신 자리표시 아이콘으로 보입니다. 영어 화면은
[영어 README](../README.md)에 있습니다.
