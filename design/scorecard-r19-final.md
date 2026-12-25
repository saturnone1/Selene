# Moonlight 151-r19 최종 디자인 심사

**고정 디자인 기준 충족.** UI 91/100 · UX 92/100 · impeccable 37/40 · ui-ux-pro-max 29/32(90.625%) · S0 0건, S1 0건, S2 2건. [고정 기준](rubric.md)의 추가 시각 환산은 36.4/40이다. 미검증 3개는 체크리스트 분모에 남겼고 통과 수에서 제외했다.

## 대상과 근거 경계

- [매니페스트](../handoff/ui/151-r19/manifest.csv) SHA256 **85ECC9C3C5B7A9D23C591648AA8D4C7DDC6634B7B82F13A78DB7E6DD48D66442**를 먼저 확인했다. [파일별 대조 결과](captures/after/151-r19-final/hash.log)에서 builds/151-r19/Moonlight의 3,140개가 모두 일치했다. 이전 점수나 약식 판정은 사용하지 않았다.
- [이번 독립 실행 자료](captures/after/151-r19-final/) 기준 M은 Default 또는 Direct다. CMD별 전용 비대화형 Windows 데스크톱, 임시 프로필과 identity, 소프트웨어 렌더링, 창 메시지 조작이다. 사용자 데스크톱·설정은 변경하지 않았다. 페어링은 PIN 표시 영역을 가렸으며 보고용 로그에는 표시 여부와 요청 수를 남겼다.
- first, scale, unique, swap, storage, pair, switch, edges, four, input, full, extra, raw, rail-native, loss-on은 실제 CMD다. probe, focus, motion, scroll은 소스 브리지와 고정 패키지의 QML·DLL을 이용한 별도 Qt 오프스크린 보조 시험이다. Qt 접근성 트리와 앱 글자 확대 결과만으로 내레이터·OS 설정 동작을 추정하지 않았다.
- [포트 인계](../handoff/design/capture-bindings.md)와 [점유표](captures/after/151-r19-final/processes.csv)에 15회 실행의 제어 포트·송신 자식 58행·UTC·원본 경로를 기록했다. four와 input은 출고 호스트 네 개가 각각 시험 창의 실시간 영상과 합성 무음을 전송했다. 앱은 실제로 수신·디코딩했다. loss-on만 손실 유도 호스트다. 클라이언트에 물리 장치를 연결한 시험은 아니다.

## 독립 실측에서 승인에 중요한 결과

### 125% contain 최대화와 입력 귀속

[영상 원본](captures/after/151-r19-final/edges/max-before.png), [16점 좌표·시각](captures/after/151-r19-final/points.csv), [클라이언트](captures/after/151-r19-final/edges/Default-observed.jsonl), [호스트](captures/after/151-r19-final/edges/Default-receiver.jsonl)를 대조했다. Default 2560×1369 클라이언트에서 B 1세대의 밝은 영상 경계를 다시 측정했다. 아래는 양 끝 픽셀을 포함한 실제 클라이언트 좌표다.

|위치|안쪽, 각 down/up 한 쌍|1픽셀 바깥, 이벤트 0|
|---|---|---|
|좌·우|(1436,233) (2369,233)|(1435,233) (2370,233)|
|상·하|(1567,101) (1567,626)|(1567,100) (1567,627)|
|좌상·우상|(1436,101) (2369,101)|(1435,100) (2370,100)|
|좌하·우하|(1436,626) (2369,626)|(1435,627) (2370,627)|

안팎 순서를 교차했다. 안쪽 8/8은 이동 메시지를 제외하면 513→514 각 한 번, 바깥 8/8은 이동 포함 무수신이었다. 첫 외부점 (2370,233)은 무수신, 다음 내부점 (2369,233)은 호스트 (639,90) 한 쌍이었다. 분리 구간 17회 잔류 0, 16개 구간을 합친 기록이 전체 수신 로그와 일치했다. 다른 배율과 Direct에 같은 경계 결과를 확대하지 않는다.

- **선택과 입력** — [Default](captures/after/151-r19-final/input/Default-split-active.png)와 [Direct](captures/after/151-r19-final/input/Direct-split-active.png)에서 A·B·C·D 네 세션 연결 후 B 입력, C 클릭. C에는 선택 테두리와 ‘선택됨’, B에만 라임 띠와 ‘입력 중’이 있다. 하단 해제·재연결·입력 전환은 C, 입력 해제는 B다. 두 모드 모두 C 선택과 B 활성 상태에서 시험 키를 보내고 B 영상 안을 클릭했다. [Default B](captures/after/151-r19-final/input/Default-B-events.jsonl)와 [Direct B](captures/after/151-r19-final/input/Direct-B-events.jsonl)에만 키 256→257, 버튼 513→514 각 한 쌍이 있었다. input/M-{A,C,D}-events.jsonl은 6개 모두 비었다. four는 시각·지속 관측용으로 키 수신을 기록하지 않아 수신 판정은 input 재시험을 썼다.
- **해제** — input/M-four.jsonl에서 설정 진입 및 재활성 뒤 Esc 모두 active 공란, releaseStatus=dispatched. extra/M-observed.jsonl에서 기기 → PC 추가도 해제 상태다. extra/M-receiver.jsonl에서 영상 내부에서 시작해 외부로 끈 버튼은 원 세션에서 한 번 해제됐다. full/M-select-c.png에서 빈 C 클릭도 B 입력을 유지했다. 이동 메시지만으로는 전체 화면에서 선택 변화가 재현되지 않아 실제 호버 전환을 보류했다.
- **전경 거부** — [안내](captures/after/151-r19-final/raw/Default-f9.png)와 [상세](captures/after/151-r19-final/raw/Direct-enter.png). 두 모드 모두 전경 불일치에서 입력 대기, rawMouse=false, active 공란이었다. 창 클릭 후 ‘입력 시작’을 다시 누르라는 한국어 안내가 보이고 기술 원문은 접혀 있었다. 상세 Tab·Enter·Esc 왕복 중 시도 수 1, 명시적 재시도 후 2다. [검산 기록](captures/after/151-r19-final/audit.log) 참조.

### 취소와 복구

- **페어링** — [Default](captures/after/151-r19-final/pair/Default-pair.jsonl)와 [Direct](captures/after/151-r19-final/pair/Direct-pair.jsonl). 반복 요청은 1개로 유지됐다. 다른 기기에서 기존 PIN은 숨겨졌고 로컬 취소 뒤에도 원 호스트 대기 1, 신뢰 0이었다. 앞에 0을 붙인 포트 별칭과 동일 프로필 재기동에서 재시도 확인 취소까지 누적 1개였다. 호스트 자연 만료 후 명시적으로 재시도·승인해 누적 2, 대기 0, 신뢰 1을 확인했다. 다른 기기 보호 이력도 남았다.
- **앱 교체** — 출고 호스트 hostCurrent=0에서 [확인창](captures/after/151-r19-final/switch/Default-confirm.png)이 앱 종료와 미저장 영향을 경고했다. [Default 기록](captures/after/151-r19-final/switch/Default-app-state.jsonl)의 Desktop PID 36408과 [Direct 기록](captures/after/151-r19-final/switch/Direct-app-state.jsonl)의 54992는 각각 확인창·Esc·취소 버튼·시험 identity 누락·복구·승인 직전까지 살아 있었다. A 1세대, 배정과 프로필 해시도 불변이었다. 승인 성공 후에만 Second 56136·41920, A 2세대로 바뀌었다. [인증 실패](captures/after/151-r19-final/switch/Direct-replace-failed.png) 안내는 기존 연결이 변경되지 않았음을 알려준다.
- **배치** — swap/M-{empty,mixed,same}.jsonl에서 초안·취소 시 원본 바이트 유지, 빈칸·혼합은 ABCD→DBCA→ABCD, 동명은 ACBD→DCBA→ACBD였다. [미리보기](captures/after/151-r19-final/unique/Default-ko-preview.png)의 두 이동 행만 화살표가 있다. [교환 뒤 D 검색](captures/after/151-r19-final/unique/Direct-ko-search.png)은 현재 01이다. search의 D는 공통 앱명 Desktop까지 일치해 네 결과가 나왔으므로 unique에서 공통 앱명을 Photo로 바꿔 단일 결과를 검증했다. scale의 최초 검색은 입력 좌표가 빗나가 제외했다.
- **숨긴 화면** — [복원 예고](captures/after/151-r19-final/storage/Default-picker.png)대로 A 01 유지·C 02 추가, 되돌리면 A 단독이다. [삭제 전](captures/after/151-r19-final/storage/Direct-confirm.png)에는 B·D, 2개, 즉시 저장·복구 불가와 ‘숨긴 화면 2개 삭제’가 보인다. storage/M-check.jsonl에서 기본 Enter·Esc·취소 클릭은 각각 같은 해시를 보존했다. 확정 뒤에만 A·C가 남았으며 삭제는 취소할 수 없다.

## 고정 장면과 시각 비교

[승인 참조 장면](captures/before/run/previews/)의 B 스튜디오, A 기기 행, C 지도와 목록에 맞춰 비교했다. 후보에 없는 데모·사진은 실영상으로 대체한 범위를 명시했다.

|장면|이번 후보에서 본 근거와 차이|
|---|---|
|01·05·11|first/M-normal-first, normal-tab, normal-error, normal-detail. 사진과 입력란이 두 열로 분리되고 잘못된 ‘??? !!!’를 지우지 않는다. studio.local 등록 후 상세로 간다. 자동 LAN 결과와 데모 시작은 미확인이다.|
|02·03|unique/M-ko-qhd → ko-fhd, unique.log에서 2560×1440→1920×1080. probe/reduced는 설정 검색으로 동작 줄이기를 켰다. rail-native/M-{dark,light}-enter와 scroll/enter-after-scroll.tree에서 레일 이동 후 Enter가 보이는 화면 맞춤을 열었다. Esc 뒤 y=185로 복귀했다. 자동 재연결 전환과 단축키 전체 저장은 미확인이다.|
|04·09·12·13|four/M-studio와 bright, input/M-split-active, settings-release, esc, extra/M-add, raw/M-esc. 밝은 시험 영상을 5초 간격으로 보고 제목과 통계는 어두운 받침 위에서 읽었다. B 참조보다 통계 문자가 조밀하다.|
|06·07·10|unique/M-ko-search와 detail, swap/M-same-draft, cancel, applied, undo. A 참조의 사진 썸네일은 없고 주소와 현재 칸이 주 식별자다. C와 같이 지도와 목록을 동시에 볼 수 있다.|
|08|scale/M-{ko,en,ja,he}-{studio,devices,command} 중 한국어는 command 대신 popup·wide. 960×640 논리 창에서 한국어 100% 960×640, 영어 125% 1200×800, 일본어 150% 1440×960, 히브리어 200% 1920×1280을 두 CMD에서 각각 확인했다. 한국어 1280×840은 scale/M-ko-wide와 first/M-normal-wide다. 히브리어에서 탐색 시작선이 오른쪽으로 바뀌고 주소 숫자 순서는 유지된다. C 썸네일 좌우키 연속 이동은 미확인이다.|
|12·13|first.log에 실제 캡처 완료 시각을 기록했다. 0/75/200은 목표 시점이며 Direct 저동작 75ms 표본은 256ms에 끝나 정밀 계측에서 제외했다. Qt motion/early·middle·settled에서 변화는 헤더에 국한됐다. probe/motion0과 motion200은 저동작에서 픽셀 동일, 시간 토큰 140→0ms다.|

## UI 91/100 · 시각 환산 36.4/40

|항목|점수 /20|관측 근거|
|---|---:|---|
|시각 위계|19|first/Default-normal-first의 입력·LAN 순서, four/Default-studio의 영상 우선 구조가 명확하다. 통계가 켜지면 영상 우상단을 차지한다.|
|그리드·여백|18|probe.log에서 좁은 창 여백 24, 넓은 창 32. 지도와 목록의 정렬은 유지되지만 9면에서는 목록이 접혀 스크롤이 필요하다.|
|한글·아이콘·곡선|18|scale의 네 배율과 probe 팝업에서 아이콘과 곡선이 뭉개지지 않았다. 960 폭 실영상의 통계와 주소 보조 글자는 상대적으로 작다.|
|색·상태·일관성|19|input의 선택선·상태어·입력 띠와 두 테마의 눌린 행 대비가 명확하다. 일본어·히브리어 일부 명령에 영어가 섞인다.|
|모션·전환|17|상세·배치·설정 전환에 잔류 덮개가 없고 저동작이 적용된다. 일반 전환은 헤더만 부드럽게 바뀌며 지도에서 분할로 본문이 즉시 교체된다. 실제 표시 주기 계측은 하지 않았다.|

## UX 92/100

|항목|점수 /20|관측 근거|
|---|---:|---|
|탐색·학습|18|첫 진입 예시, 현재 칸과 검색 일치 이유가 보인다. 일부 번역 공백으로 명령어를 다시 해석해야 한다.|
|조작 효율|18|지도·목록 어느 쪽에서도 취소·적용이 가능하다. 대기 기기 일부는 상세에서 주소로 다시 식별해야 한다.|
|입력 안전·상태 인지|20|경계와 네 호스트 수신, C 선택 중 B 단독 수신, 설정·Esc 해제, 전경 거부 상태가 시험 범위에서 일치한다. 물리 상대 입력과 강제 단절은 이 점수로 승인하지 않는다.|
|오류 예방·복구|19|주소 오류 보존, 교체 전 해시 유지, 명시적 페어링 재승인, 삭제 확인과 기본 취소가 일치한다. 삭제 자체는 복원 수단이 없다.|
|접근성·키보드|17|상세 복귀와 스크롤 뒤 보이는 초점, 9면 조절 버튼을 확인했다. 실제 내레이터·OS 최대 글자와 물리 조작은 입증하지 못했다.|

## impeccable critique 37/40

|휴리스틱|/4|근거|
|---|---:|---|
|1 시스템 상태 가시성|4|네 연결, B 입력, C 선택과 전경 거부를 별도 표시|
|2 현실과의 대응|4|복원 위치·현재 칸·실제 앱명과 호스트 상태가 대응|
|3 사용자 제어와 자유|4|Esc, 취소 기본 초점, 교환·복원 되돌리기, 삭제의 비가역성 고지|
|4 일관성과 표준|3|일본어와 히브리어에 영어 명령 혼재|
|5 오류 예방|4|영상 외부 차단과 교체 승인 전 보존|
|6 기억보다 인식|3|검색 결과 이름이 상세 제목에서 주소로 바뀜|
|7 유연성과 효율|4|Tab, Enter, F키, 지도·목록 이중 경로와 검색|
|8 미니멀한 구성|4|실영상과 주 행동이 우선이며 기술 원문은 상세 안에 있음|
|9 오류 인지·진단·복구|4|주소 오류와 기존 세션 유지, 전경 복구 후 재시도 절차 제공|
|10 도움말과 문서|3|인라인 복구 문구는 유효하나 번역되지 않은 설정 설명과 명령 검색이 남음|

## ui-ux-pro-max 29/32 · 90.625%

원문 순서와 고정 제외 항목은 rubric.md를 따른다. P는 시험 범위에서 관측한 통과, U는 보류다. P 29, F 0, U 3. [대비 측정](captures/after/151-r19-final/colors.log)과 [트리·모션 검산](captures/after/151-r19-final/audit.log)을 사용했다. 네 보조 시험의 보이는 focusable 표본은 중복 포함 821개다. 44 미만 한 건은 조작이 없는 19 높이 안내 StaticText였다. 아래 크기는 논리 단위다.

|원문|판정|근거|
|---|---|---|
|Process 1 관련 검색|P|ux-check.txt의 키보드·모달 초점 검색|
|Process 2 핵심 규칙 검토|P|접근성, 조작, 피드백을 대조하고 아래에 각각 기록|
|Process 4 저동작·시스템 최대 글자|U|저동작 실측, OS 최대 미확인|
|Process 5 다크 독립 대비|P|어두운 설정 화면과 눌린 행을 별도 측정|
|Process 6 터치 목표·안전영역|P|조작 표본 44 이상, 960 하단 CTA 노출. 물리 터치 제외|
|Visual 1 이모지 대체|P|도구 모음과 설정에 SVG 아이콘|
|Visual 2 일관된 아이콘|P|기기·배치·설정의 선 굵기와 테마 변형 일치|
|Visual 4 누름 이동 없음|P|row-hover→press 차이는 행 내부, opt-hover→press는 선택지 내부|
|Visual 5 의미 색 토큰|P|Main.qml의 panel·muted·outline과 실제 두 테마 설정 색 대응|
|Interaction 1 누름 피드백|P|행, 타일, 옵션 누름 화면과 pressed 상태|
|Interaction 2 조작 크기|P|focus/grips.tree에 44×44 조절점 8개, 목록 230×62|
|Interaction 3 공통 시간|P|probe.log의 140ms와 저동작 0ms|
|Interaction 4 비활성|P|빈 주소 등록·삭제 후 되돌리기 비활성, 클릭 후 상태 유지|
|Interaction 5 스크린리더 순서·이름|U|Qt 이름과 키 순서만 확인, 실제 내레이터 미검증|
|Interaction 6 조작 충돌|P|레일 드래그 후 인접 행 보존, 영상 밖 클릭 0, 내부 드래그 단일 해제|
|Dark 1 주 문자|P|어두운 13.87, 밝은 17.45 대 1|
|Dark 2 보조 문자|P|설정 7.27·7.92, 눌린 기기 행 5.18·5.67 대 1|
|Dark 3 윤곽·상호작용|P|outline 대 panel 어두운 4.33·밝은 6.52 대 1, 흰색 또는 어두운 초점선|
|Dark 4 모달 배경|P|팝업 좌측 배경 RGB 18/20/21→29/30/31, 238/240/235→139/140/138. 패널 본문 대비 11.61·17.45 대 1|
|Layout 1 안전영역|P|네 배율의 헤더와 하단 명령이 창 내부에 노출|
|Layout 2 고정 막대|P|관리 하단 글자 조절과 설정 레일 후 행 노출|
|Layout 4 반응 여백|P|960·1280에서 24→32|
|Layout 5 간격 체계|P|탐색 간격 4, 설정 행 간격 8, 주 여백 24·32|
|Accessibility 1 장식 제외|P|Main.qml 장식 아이콘 ignored, Qt 표본에 별도 Graphic 노드 0|
|Accessibility 2 대체 이름|P|아이콘 검색·지우기와 지도 칸에 이름 제공|
|Accessibility 3 상태 전달|P|selected.tree 선택, row-held.tree 누름, popup.tree 확장과 선택 항목 노출|
|Accessibility 4 필드 안내|P|bad.tree의 주소 이름과 오류 설명, 수정할 필드에 초점|
|Accessibility 5 색 외 표시|P|선택됨·입력 중·칸 번호·버튼 대상명|
|Accessibility 6 저동작·동적 글자|U|앱 18 및 Qt 36px 표본, OS 글자 확대와 동등성 미입증|
|Accessibility 7 초점 가림|P|스크롤 후 Enter와 Esc 복귀, focus/tab11의 하단 초점 노출|
|Accessibility 8 드래그 대안|P|교환 목록, 비율 조절 버튼과 키보드 선택|
|Accessibility 11 오류 보존|P|단일 주소 오류와 원문 유지, 필드 설명 연결. 다중 오류 양식은 해당 장면에 없음|

## 결함 목록

- **S0 0건, S1 0건.** 승인 전 교체나 데이터 손실, 관측한 네 세션 사이의 오입력, 주요 동선 차단은 재현되지 않았다.
- **S2-1 · 번역되지 않은 기기 및 명령 문구.** [일본어 기기](captures/after/151-r19-final/scale/Direct-ja-devices.png)에 Find PCs·Add PC·Manage, [일본어 명령](captures/after/151-r19-final/scale/Direct-ja-command.png)에 Find a command·Restore layout, [히브리어 기기](captures/after/151-r19-final/scale/Default-he-devices.png)에 Refresh all이 남는다. RTL 배치와 주소 순서는 유지된다. 각 명령과 접근 이름에 동일한 번역 키를 사용하고 두 배율의 줄바꿈을 재확인한다.
- **S2-2 · 검색 결과에서 상세로 이동하면 기기명이 사라짐.** [편집실 D · 현재 01](captures/after/151-r19-final/unique/Direct-ko-search.png)을 클릭하면 [상세 제목](captures/after/151-r19-final/unique/Direct-ko-detail.png)은 127.0.0.1:37881만 표시한다. 주소와 배정 버튼으로 확인 가능하지만 동명 기기를 관리할 때 재대조가 필요하다. 제목에 표시 이름과 현재 칸, 다음 줄에 전체 주소를 남긴다.

## 구현팀 제출과 미검증

[구현팀 r19 인계](../handoff/ui/151-r19/README.md)와 [복원·삭제 자료](../handoff/ui/151-r19/layout/)의 01 유지, 02 복원, 다음 위치 03, 취소 기본 초점과 확정 결과는 이번 storage 실측과 일치했다. 삭제 뒤 재기동 보존은 구현팀 관측이다. 포트·프로필·호스트 수신 검산에는 디자인팀의 이번 실행 로그를 사용했다. 참조 QML의 사진과 이전 후보의 결과는 채점 근거로 이월하지 않았다.

**미검증** — 실제 전경 복귀 및 물리 WM_INPUT 등록·이동·활성 뒤 해제, 실물 키를 누른 채 전체 화면 호버 전환, 물리 터치, 실제 내레이터 낭독과 탐색 순서, OS 전역 최대 글자, 원어민 품질 검수, 강제 단절 뒤 잔류, 방화벽과 장시간 손실, 다른 배율·런처의 경계 전수, 모든 언어×테마×배율 조합을 검증하지 않았다. 앱 내 저동작과 Qt 확대, 창 메시지, 정상 해제 데이터는 이 범위를 대신하지 않는다.

## 최종 합격 가능 여부

r19는 고정 디자인 합격선인 UI·UX 각 90점, 휴리스틱 36점, 체크리스트 29개, 중대 결함 0건을 모두 충족해 **검증한 범위에서 디자인 승인 가능**하다. 특히 최대화 경계의 외부 시작 0건과 네 세션 중 B 단독 수신을 직접 확인했다. 체크리스트는 최소 통과 수와 같으며 미검증 3개를 합격으로 계산하지 않았다. 남은 두 S2는 번역과 기기 식별 개선 사항이다. 이 판정은 물리 입력·보조기술·장애 환경까지 포함하는 무조건적인 출고 승인을 의미하지 않는다.
공유 클립보드 점검 — r19 최종 디자인 시험의 스크립트와 실행 기록상 읽기·쓰기·복원 및 주소 복사 실행은 없었다. OS 차원의 접근 추적은 수행하지 않았다. 이후에도 공유 클립보드 접근은 제외하고 주소 복사 주변 조작은 UIA로 대상과 역할을 확인한 경우에만 진행하며 불명확한 단계는 건너뛴다.
