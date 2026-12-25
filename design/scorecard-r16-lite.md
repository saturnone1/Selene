# 151-r16 약식 디자인 재심

**부분 통과, 상대 입력 거부 안내 개선 필요.** Default와 Direct에서 영상 경고 표시·해소, 절대 입력과 선택 구분, 상대 입력 거부 시 비활성 표시는 일치했다. 관측 범위 내 신규 S0 0건, S1 0건, S2 1건. 상대 입력 성공과 물리 장치 동작은 판정 보류다. 전체 점수와 출고 승인은 이번 범위에서 제외했다.

## 후보와 방법

[독립 해시 대조](captures/after/151-r16-lite/hashes.txt)에서 builds/151-r16/Moonlight의 3,140개 파일과 handoff/ui/151-r16/manifest.csv를 확인했다.

- manifest.csv SHA256 C8D8940A10B30066263077317A6EB459CF744A6ACF5309E1F9953FA2DDC194C4
- moon151.dll SHA256 515A063A78334552836979F3301854E30AAC2D3BA1E70A848F6B609EE83E7F2B
- moon151-cli.exe SHA256 AFFCDA50CD8086EB2780D835E891F7D04A65574E7FB96DA467F1A4FFD816DBE6
- Main.qml SHA256 8E332C55E4073F871F73CEBA15D8DC9780F806902F516EEEE5AF50464173992B

[독립 실측 폴더](captures/after/151-r16-lite/) 기준 M은 Default와 Direct 양쪽이다. 구현팀 시험 도구를 바탕으로 별도 포트와 동선을 사용했다. 각 CMD를 전용 데스크톱에서 임시 프로필·identity로 실행했다. 한국어 960×640, 100%, contain, 소프트웨어 렌더링, 창 메시지로 조작했다. 사용자 데스크톱 전환과 PIN 노출은 없었다. 각 장면의 M-observed.jsonl과 M-trace.jsonl을 화면에 대조했다.

## 양 진입점 독립 판정

|장면|Default|Direct|화면과 상태|
|---|---|---|---|
|연결 경고 켬|통과|통과|loss-on/M-split → loss → settled.png. 시험 호스트에서 영상 패킷 손실을 유도했다. B 1세대 복구 수 0→1, 경고 false→true→false. 밝은 영상 위 B에만 어두운 바탕의 ‘영상 복구 요청 · 1’이 보였다. 약 3.3초 뒤 표본에서 수는 1로 유지되고 경고는 사라졌다.|
|연결 경고 끔|통과|통과|loss-off/M-loss.png와 settled 표본에서 복구 수 1, 경고 false. 경고 묶음을 함께 전환해 개별 옵션 간 의존성은 분리하지 않았다.|
|선택과 절대 입력|통과|통과|F9로 B 입력 시작 후 빈 C 클릭. C에 선택 테두리와 ‘선택됨’, B에 라임 입력 띠, 하단에 ‘편집실 A 입력 해제’. 경고 중에도 selected=C, active=B. Esc 후 loss-on/M-released.png에서 C 유지, B 보기, active 공란, 해제 dispatched. 원격 해제 수신까지 뜻하지 않는다.|
|상대 입력 거부|상태 통과, 안내 S2|상태 통과, 안내 S2|출고 호스트, absoluteMouseMode=false. retry/M-f9.png와 M-button.png에서 Qt focused=true, Windows foregroundMatch=false, rawMouse=false, active 공란, ‘입력 대기’. F9와 약 4초 뒤 ‘입력 시작’ 재클릭 모두 거부. raw/M-activated.png는 시도 직후 화면이다. M-split.png에서 C만 선택되고 입력 띠가 없다. 일반 마우스 이동 메시지에 따른 호스트 이동 수신 0건.|
|설정 경고 보조 시험|표시·숨김 확인|표시·숨김 확인|config3/M-settings.jsonl 및 M-configurationWarnings-on.png, M-cleared.png. FFmpeg 실행 파일을 제외한 임시 복사본에서만 검사했다. 설정 경고 켬에서 error와 ‘H.264 디코더 검사 불가 · FFmpeg 설치를 확인하세요.’, 끔에서 disabled 및 경고 소멸. 원본 실행 시 verified였다. 끄기는 검사 장애 복구를 증명하지 않는다.|

[Default 경고](captures/after/151-r16-lite/loss-on/Default-loss.png) · [Direct 해소](captures/after/151-r16-lite/loss-on/Direct-settled.png) · [Default F9](captures/after/151-r16-lite/retry/Default-f9.png) · [Direct 재시도](captures/after/151-r16-lite/retry/Direct-button.png)

### 신규 S2 한 건 — 상대 입력 거부 후 복구 안내

두 모드 모두 ‘Relative mouse requires the focused Qt window on its owner thread’가 한국어 화면 상단을 가린다. 좁은 창에서 owner가 단어 중간에 줄바꿈된다. 사용자는 입력이 대기 중임을 확인하고 버튼을 다시 누를 수 있지만, 창을 앞으로 가져와야 한다는 안내가 없다. Qt 초점과 Windows 전경이 다른 표본이며 스레드 오류로 단정할 근거는 없다. 전경 불일치가 확인된 경우 ‘상대 마우스 입력을 시작하지 못했습니다. Moonlight 창을 앞으로 가져온 뒤 입력 시작을 다시 누르세요.’를 입력 버튼 근처에 표시하고 기술 문구는 상세에 둔다. 실제 전경 복귀 후 성공 여부는 미검증이다.

## 근거 구분과 한계

- 구현팀 handoff/ui/151-r16의 loss-on, loss-off, raw, switch-raw에서 보고한 복구 수 0→1과 경고 유무, 상대 입력 거부가 독립 관측과 일치한다. 구현팀 raw의 selected-C 표본은 실제 선택값이 B여서 C 전환 증거로 제외했다. 독립 raw/M-split.png와 관측 로그를 사용했다.
- **구현팀 관측, 디자인팀 독립 미검증 유지.** [r16 README](../handoff/ui/151-r16/README.md)와 [16개 좌표 표본](../handoff/ui/151-r16/edges/results.csv)에 따르면 Default 125% contain 최대화(2560×1369)에서 B 1세대 영상의 네 변과 네 모서리 안쪽 8곳은 각각 누름·해제 1쌍, 바로 바깥 8곳과 표본 사이 잔류 수신은 모두 0건이었다. y=233에서 x=2369는 호스트 (639, 90)에 1쌍, x=2370은 무수신이었다. r14 최초 표본의 귀속은 여전히 미확정이며 이번 통과 판정에 포함하지 않았다.
- **[독립 QA 관측](../qa/phase2m-151-r16-report.md#default-125-contain-최대화-표적-재확인)** — r16 Default 125% contain 최대화에서 B 1세대 내부 8/8은 각 누름·해제 1쌍, 외부 8/8은 무수신으로 r14 단발 의심 현상이 재현되지 않았다. 디자인팀은 최종 후보에서 독립 재현한다.
- **최종 후보 독립 재현 절차** — 같은 조건에서 실영상 경계를 다시 측정하고 (2369, 233)·(2370, 233)을 포함해 네 변과 모서리 안팎 1픽셀을 교차 클릭한 뒤, 클라이언트 좌표·시각(µs)·칸·세대를 기준으로 Default-observed.jsonl과 Default-receiver.jsonl의 세대별 누름·해제 쌍 및 구간 사이 잔류 수신을 대조한다.
- 물리 장치 WM_INPUT 등록·델타 수신·활성 후 해제, 실제 전경에서 상대 입력 재시도 성공, 다른 배율·장시간 품질 변동은 미검증이다.
- 변경 없는 장면의 이월 참고는 [r14](scorecard-r14.md) 매니페스트 10D3A9C18FC7F2022A48A5751675DAD639280AB3F3E9F08DA36C55D94F72116D의 페어링 안내와 [r15](scorecard-r15-lite.md) A302C227D01F4059EB3F2D609AFEA722312B1A4D799BD0933EB19D67DE286989의 동명 3대·일본어·간체 메뉴다. r16에서 QML과 엔진이 바뀌어 과거 점수나 입력 성공을 이월하지 않았다.
- config와 config2는 초기 시험 중단분으로 제외했다. config2에서 시험 의존성 누락으로 남은 프로세스는 종료했다. 자동 승인 정책이 재귀 삭제를 차단해 독립 실측 폴더 아래 tmptt9bqh1j에 임시 복사본 659,875,872바이트가 남았다. config3은 양쪽 정상 종료했다.
