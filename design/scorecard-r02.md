# 151-r02 독립 디자인 재심 · 2026-12-16

**불합격. UI 85/100, UX 81/100, impeccable 30/40, ui-ux-pro-max 14/32(43.75%).** 별도 시각 환산 34/40. rubric.md의 합격선은 각각 90, 90, 36, 90%이며 중대 결함이 없어야 한다. r01의 S0 한 건과 S1 두 건은 아래 검증 범위에서 해소됐다. 이번에 확인한 잔존 결함은 S0 0건, S1 0건, S2 6건이다. 최초 심사 당시 미검증이던 Direct 실영상과 호스트 수신의 후속 확인 범위는 [독립 QA 보충](#독립-qa-보충)을 따른다.

대상은 E:/Moonlight-QML-151/builds/151-r02/Moonlight다. moon151.dll SHA-256 **45B7979D8B015E569000352D026B6984670A89BB03109EEC30520455C17AD1FC**가 지정값과 일치했다. Main.qml은 199FC311206A511CCE2F0355E12BDD499563BBE80915DCA92EB73FD9CF537D64이며 r01 재심 당시 보였던 준비 중 파일과 다르다. 아래 독립 증거의 기준 디렉터리는 design/captures/after/151-r02/, UI 제공 자료는 handoff/ui/151-r02/다. 파일명에서 .png는 생략했다.

## 1. r01 차단 결함 재현 결과

### S0 R1 · 두 실행 파일에서 후속 변경 보존

Default.cmd와 Direct.cmd를 별도 Windows 데스크톱에서 각각 --profile <임시 폴더>/workspace.json --identity-dir <임시 폴더>/identity로 실행했다. APPDATA와 LOCALAPPDATA도 해당 폴더로 한정했다. UI 팀의 desktop.py 조작 도구를 심사 폴더에 복사해 별도 프로필과 검증용 사용자 정의 필드를 넣고 직접 재실행했다. 제출된 캡처 판독과 독립 실행을 구분했다.

4칸 A B C D와 192.0.2.14를 시드로 01↔04 초안 → 적용 → studio.local 등록 → 공통 2560×1440 → 동작 줄이기 켜기 → 배치 되돌리기 → 종료 및 같은 프로필로 재시작했다. 두 모드 모두 직전·직후 JSON 차이는 **layout 한 필드**였다. A B C D 복원 후 등록 2대, QHD, reducedMotion=true, 사용자 정의 필드가 그대로 남았다. 재시작 결과도 되돌린 직후와 동일했다. Main.qml 49행 undoLayout은 현재 문서의 배치에 역교환을 적용한다.

독립 증거는 native.log, checks.txt, native/{Default,Direct}-{before,after,restart}.json 및 같은 모드의 layout-before, draft, applied, later-host, options, QHD, reduce, undo, restart다. UI 제공 두 모드의 동명 캡처와도 대조했다. 이 경로의 데이터 손실은 해소됐다. 모든 유형의 레이아웃 편집 이력까지 일반화하지 않는다.

### S1 R2 · 연결 수 오표시 해소, Default 범위

- 독립 루프백 영상은 live/pre, post 및 -small에서 연결 전 0대 → 재생 중 1대였다. 640×360 흰색 시계 영상 bright0~5에서 프레임이 51→210으로 증가했다. r01의 재생 중 0대가 재현되지 않았다.
- UI 제공 Default-live.mp4(960×640, 10fps, 3.9초), Default-split-active, Default-three, Default-four-return 및 Default-trace.jsonl을 대조했다. 선택 B의 세션이 빠지고 B 세대 5가 준비되면서 **4→3→4**로 바뀌었다. 시각값 1797381328307에서 A·C·D만 남았고 8665로 끝나는 기록의 B는 아직 준비 전, 9015에서 네 세션 모두 준비됐다. three는 3대와 B 연결 대기, four-return은 4대와 B 연결 해제를 표시한다. four-return의 B 영상은 아직 대기 화면이고 뒤의 studio에서 프레임이 보인다. 연결 완료와 첫 영상 표시는 별개다.
- Main.qml 265행은 engineState.sessions의 ready 및 미종료 상태를 센다. Direct 실영상 전이는 보류한다.

### S1 R3 · B 입력 중 C 선택 유지, Default 범위

**가장 중요한 비교 장면은 Default-split-active다.** B에만 ‘입력 중’ 라임 띠가 있고 C에만 선택 테두리와 ‘선택됨’이 있다. 픽셀 (650,298)과 (32,420)은 #bcfa52, C·D 상태 바 내부는 #2b2f31이다. 좌측 하단은 선택 C와 입력 B를 두 줄로 표시한다. ‘편집실 C 연결 해제’는 윤곽, ‘편집실 C 재연결’은 일반, ‘편집실 C 입력 전환’은 라임 채움, ‘편집실 B 입력 해제’는 윤곽이다. 명령 대상이 모두 맞다. 현재 입력을 끝내는 버튼보다 전환이 강하게 강조된다. 대상명이 다른 이 장면에서 즉시 중대 결함으로 볼 증거는 없다.

|출처|조작|확인한 상태|
|---|---|---|
|독립 live/split-matched → split-active-small 및 split-active|B만 연결, 입력 시작 후 **빈 C** 선택|두 크기 모두 선택 pane2, active pane1 유지. live-results.txt에서 Esc 후 active 비움.|
|UI Default-input → Default-split-active|네 대 연결, B 입력 후 연결된 C 선택|trace 1797381325733은 B/B, 1797381326068은 C/B. 영상에서도 B 띠와 C 테두리가 공존한다.|
|UI Default-settings-release|설정 이동|1797381326766에 active 비움과 releasing=B, 6831에 해제 완료. 화면 03과 설정이 보인다.|
|UI Default-esc-release|B 재선택·입력 후 Esc|1797381327824에 active=B, 8094에 releasing=B, 8140에 해제 완료. B 선택만 남는다.|

위 로그는 클라이언트 상태다. 실제 B의 키·마우스 down/up 수신이나 A·C·D 무수신을 보증하지 않는다. 독립 live-settings, live-add는 빈 C 선택 후의 비활성 장면이다. 활성 상태에서 설정을 통한 해제 판정은 UI 제공 자료에 근거했다.

## 2. 고정 재채점

|UI|/20|근거|
|---|---:|---|
|시각 위계|18|first-run의 사진·주소 2열과 B식 영상 위 도구가 복원됐다. 활성 중 전환보다 낮은 해제 강조와 알림 중첩이 남았다.|
|그리드·여백|17|layout-small의 지도와 우측 목록, A식 행 구조가 두 크기에 들어온다. 9면 썸네일과 좁은 창 알림은 가시성 손실이 있다.|
|한글·아이콘·곡선 선명도|17|default125/studio, default150/layout-small, default200/devices-search에서 글꼴과 SVG 경계가 읽힌다. 13px 설정 설명과 실제 모니터 품질은 추가 확인이 필요하다.|
|색·상태·일관성|17|B 띠와 C 선택 테두리, 연결 수가 명료하다. 성공·오류의 동일한 갈색 표현, 일부 약한 버튼 경계가 남는다.|
|모션·화면전환|16|fade0·75·200에서 헤더만 전환하고 reduced-motion·reduced-split에서 reduced=true다. 재연결 직후 영상 대기 전이와 실제 GPU 프레임 시간은 미흡 또는 미검증이다.|

|UX|/20|근거|
|---|---:|---|
|탐색·학습|18|주소 자동 포커스, 즉시 LAN 검색 진입, 설정 한글 설명과 상속은 개선됐다. 빈 칸 배정의 두 진입점 동작이 다르다.|
|조작 효율|16|한국어 검색, 우측 목록 교환과 취소가 동작한다. 저장 알림이 다음 클릭을 흡수한다.|
|입력 안전·상태 인지|17|Default의 B/C 분리와 해제·연결 수가 정확하다. 긴 대상명 구분과 Direct 실연결·호스트 수신은 보류했다.|
|오류 예방·복구|16|R1 해소, 교환 초안 및 Esc 정상. 주소 오류가 성공 이후까지 남고 1면에서 교환 초안이 생긴다.|
|접근성·키보드|14|메뉴 Tab·Enter 복귀, 끝 행 자동 스크롤 성공. 이름 없는 Hit와 알림 가림, 내레이터·최대 글자 미검증이 남는다.|

### impeccable critique · 네이티브 Assessment A

|Nielsen 휴리스틱|/4|근거|
|---|---:|---|
|시스템 상태 가시성|3|연결 수와 B/C 상태 명시, 과거 오류 잔류|
|현실과의 일치|3|한글 설정과 현재 칸, 고정 화면 ID와 칸 표기 혼재|
|사용자 통제·자유|4|두 런처에서 초안·즉시 취소·역교환·재시작 검증, Default 입력 해제|
|일관성·표준|3|공통 조작과 메뉴 복귀, 1칸 목록 동작 예외|
|오류 예방|3|주소 차단과 파괴적 조작 분리, 긴 이름 구분 취약|
|기억보다 인식|3|상속값과 상황별 명령, 교환 전 매핑 기억 부담|
|유연성·효율|3|검색·Tab·목록 대안, 알림이 다음 행동 방해|
|미학·절제|3|B 흑연·라임과 A 행·C 배치 조합, 밀집된 도구 행|
|오류 인식·진단·복구|2|주소 보존과 되돌리기, 이전 오류가 계속 보임|
|도움말·문서|3|주소 예시·한글 효과 설명·교환 안내, 빈 칸의 다음 동작 불명확|

### ui-ux-pro-max · rubric.md의 39개 원순서

P 통과, F 실패, U 미검증, – 고정 제외. 적용 32개 중 P만 분자에 포함했다. 시각적 개선이 있어도 한 항목의 모든 조건이 충족되지 않으면 P로 바꾸지 않았다.

|영역|판정|통과/적용|근거|
|---|---|---:|---|
|Process|P P – U P F|3/5|초기 동일 focus modal 검색 및 §1~3 검토, 최대 글자 미검증, 어두운 배경 측정, 42px 버튼|
|Visual Quality|P P – P F|3/4|SVG와 고정 외곽, 개별 색 상수 잔존|
|Interaction|F F F P F P|2/6|행 누름 표현 부족, 40px 지우기, 개별 시간값, 비활성 구분, 무명 타일, 클릭 대안|
|Light/Dark|P P F P –|3/4|패널 문자·흰 영상 통과. 입력 경계 3.54대1, 윤곽 버튼 2.77대1. 팝업 배경 #303436 위 본문 11.61대1|
|Layout|P F – F F –|1/4|상·하단 창 안 유지, 알림 가림, 내부 버튼 패딩은 가변이나 외곽 32 고정, 간격 편차|
|Accessibility|U F F F P F F P – – F|2/9|장식 트리 미검증, 이름·상태와 오류 연계 부족, 색 외 문구와 클릭 대안, 글자 확대·포커스·인라인 오류 미충족|

## 3. 고정 장면과 잔존 S2

|장면·초기 항목|근거와 결론|
|---|---|
|01·05·11 / D4·D7|default100/first-run, -small, key-first, bad-address, address-demo. 주소에 자동 포커스, 빈 값에서 Tab은 LAN 찾기→설정. ??? !!! 차단 후 192.0.2.14 등록 가능. LAN 버튼이 첫 화면에서 scan을 요청하는 코드 확인, 실제 탐색 결과 미검증.|
|02·03·09 / D2·D3|menu-tab과 menu-return은 page=4 유지 후 해상도 복귀. key-scroll과 scroll에서 11번째 및 마지막 행 y=550, 높이 68. prefs/QHD→inherited-small에 화면 01 공통값 사용과 2560×1440 병기. prefs.log에서 검색 후 FHD, 자동 재연결 끔, 시스템 단축키 이 PC 확인. 전체 설정 대신 영상 목록을 끝까지 Tab으로 이동했다.|
|04·09·12·13 / D1·D8·D9|위 R2·R3 참조. live/post 두 크기와 bright0·5의 중앙 y=105,113,124,190은 #2f2f2f, #363636, #3f3f3f, 흰색. #f4f6f8 대 #3f3f3f는 9.72대1, 라임 대 먹색은 14.96대1. 헤더와 영상은 밝은 피사체에서 분리됐다.|
|05·06 / D6|devices-small의 별칭 없는 주소는 한 번만 표시되고 prefs/manage-small에서 페어링 해제·등록 삭제가 등록 관리 안에 있다. 같은 주소 재등록 후 중복 행이 생기지 않았다. 색 보정을 B의 이름에 넣어 devices-search 한 행과 B-detail 확인. 작업명 별도 검색은 미검증. 교환 후 search-D는 ‘현재 칸 01’이다.|
|07·10·13 / D5|layout-select, swap-escape, swap-preview-small, swap-cancel, swap-now, split-swapped, undo. 첫 선택 Esc가 배치를 유지하고 취소 시 원래 순서, 적용 시 D B C A, 복구 시 A B C D. map/list-draft는 지도 01→오른쪽 목록 04 동선이다.|
|08 / 빈 상태|empty, split-empty, one, assigned 및 -small. 1칸에서 이동 도구와 교환 문구가 숨겨지고 지도 클릭 시 기기로 이동한다. 배정 뒤 Default는 스튜디오, Direct는 분할이다. prefs의 C·D·C-return은 알림 중 실패, -clear는 성공했다.|

|잔존 S2|재현·영향|QML 개선 및 통과 조건|
|---|---|---|
|01 알림 가림|prefs.log에서 (600,509) 클릭 직후 A→B→A, 6.6초 뒤 C→D→C. inherited-small은 설정 행까지 가린다.|591행 notice를 입력을 가로채지 않는 전용 상태 영역으로 옮긴다. 저장 직후 C 클릭이 바로 적용돼야 한다.|
|02 성공 뒤 오류|bad-address 뒤 정상 등록해도 address-demo와 devices에 이전 오류가 남는다.|116·145·164행 메시지를 필드와 연결하고 편집·저장 성공 때 해제한다. 성공 알림과 오류의 문구·색을 나눈다.|
|03 1칸 교환 진입|edge/one-list에서 우측 01을 누르면 ‘옮길 화면’이 되고 취소 행은 없다. 4면으로 바꿔도 출발 A가 남는다.|336~349행의 지도와 목록에 같은 1칸 배정 분기를 사용하고 템플릿 변경 시 초안을 지운다.|
|04 위치와 이름|swap-preview-small에서 원래 A가 있던 칸에 D가 ‘옮길 화면’으로 표시된다. split-swapped의 첫 기기는 04 D, search-D는 현재 칸 01이다.|331·348행에서 현재→예정 양쪽을 표기하고 ‘칸 01’과 ‘화면 04’를 구분한다.|
|05 대상 식별|live/split-active-small은 입력 해제 명령에서 주소를 127.0…로 축약한다. edge/nine-next는 07 선택 중에도 01~04만 보인다.|107행 shortName에 구별되는 칸 번호·끝자리와 전체 접근 이름을 붙인다. 선택 변경 시 썸네일 ListView를 선택 인덱스까지 자동 이동한다.|
|06 포커스와 크기|208행 Accessible.name이 objectName에 의존하나 타일·행의 Hit에는 이름이 없다. 버튼 높이 42, 지우기 폭 40.|타일·행에 기기명과 선택·입력 상태를 제공하고 키보드 포커스 경계와 44 이상 히트 영역을 확보한다. 내레이터로 검증한다.|

## 4. 증거 범위

- 실제 패키지 검증은 native/의 두 런처 복구·재시작이다. 나머지 독립 클릭·키·한글 커밋은 동일 시점 ui/main.py 브리지 사본, 배포본 Main.qml·assets·DLL과 QtTest 소프트웨어 렌더러를 사용했다. 사용자 프로필과 후보는 수정하지 않았다.
- default100, default125, default150, default200, direct100 각 57장, 총 285장의 PNG 크기를 checks.txt에서 검증했다. 논리 960×640·1280×840, 125% 1200×800·1600×1050, 150% 1440×960·1920×1260, 200% 1920×1280·2560×1680이다. compare/에 왼쪽 r01과 오른쪽 r02 23쌍을 보존했다. 영상과 주소는 각 회차의 시험 자료다.
- live/는 격리된 Windows 데스크톱에서 자체 생성한 흰 시계와 루프백 Sunshine 한 세션이다. Default 4세션은 UI 인계 영상·캡처·클라이언트 trace를 사용했다. film.png는 초당 세 장으로 추출한 검토 표본이다.
- **미검증** Direct 실영상과 4→3→4, 양 모드 QA 호스트별 수신·무수신, Direct 고배율, 실제 LAN 검색, 삭제·페어링 해제 실행, 실제 모니터·GPU 전환, Windows IME 조합, 최대 글자와 내레이터. 이 항목들은 합격으로 처리하지 않았다.

## 독립 QA 보충

2026-12-16 최초 심사 이후 [독립 QA 보고서](../qa/phase2b-151-r02-report.md)와 [Default](../qa/runs/phase2b/evidence/liveDefault/), [Direct](../qa/runs/phase2b/evidence/liveDirect/)를 대조했다. r02 manifest 9A9105F7FC12D8BF02EF50CEAD19988290B126F796E78FEDF913672678AA5D4F와 위 DLL에 한정한다. 앞선 미검증 표기는 이 범위에서 갱신한다. 최초 심사 점수는 기록으로 유지한다.

- 양쪽 live.png, three.png, four.png와 liveaudit, liveauditD 기록에서 실제 연결 4→3→4와 B 송신 수 2→0→2가 일치했다. 나머지 세 호스트는 각 2를 유지했다. Direct의 실연결 장면을 확인했다.
- 두 모드 모두 B 입력 중 C를 선택해도 시험 키와 클릭은 B만 받았다. B 누적 수신은 표식·설정·재활성·Esc 순서로 9→9→16→16이고 A/C/D는 0이다. 해제 후 L/M은 전달되지 않았다. 빈 C는 liveempty, liveemptyD에서 별도 확인했다. 표본 사이의 동기 해제 완료 시점은 미검증이다.
- s0, s0D, mix1, mixD에서도 후속 변경과 재시작 보존이 확인됐다. 이 자료는 r03·r04의 독립 호스트 수신을 입증하지 않으므로 각각 재검증해야 한다.
