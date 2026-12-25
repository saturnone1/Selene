# Moonlight 151-r09 독립 재심 · 2026-12-16

**출고 승인 보류. UI 90/100(시각 환산 36/40), UX 76/100, impeccable 32/40, ui-ux-pro-max 27/32(84.375%, P27 F3 U2). S0 1건, S1 0건, S2 2건.** 앱 교체 경고·복구 두 건은 검사한 조건에서 해소됐다. 영상 밖 클릭이 실제 원격 입력으로 전달돼 [고정 기준](rubric.md)의 중대 결함 금지 조건에 걸린다. 잠정 S1을 실제 수신과 기준 대조 후 S0로 정정했다.

## 동일 후보와 독립 실행 범위

- builds/151-r09/Moonlight/Default.cmd와 Direct.cmd를 사용했다. 시작 전 SHA-256 세 값이 인계와 일치했다.
- handoff/ui/151-r09/manifest.csv 90FE09CF7207A4CD37181D7FE6DBB5B95178F62EFAB0CFCF934DAD73FC65970E
- Main.qml 402187D5A21BCD1A5F44661898FD5050DD3B85C04F4ED74B727C22E0242F0B4A
- moon151.dll BAB7BF10ED31822D40F7B93370DBE300281FBA1DDF1BE00D933D19FEFD7BFBA0
- 아래 경로는 [독립 증거 폴더](captures/after/151-r09/) 기준이다. 화면·상태 파일의 M은 Default 또는 Direct다. 새 비대화형 데스크톱, 실행별 임시 프로필과 identity, 시험 창 영상·무음, 소프트웨어 렌더링을 사용했다. 독립 실행은 구현팀 public_live.py 계열을 복사해 출력과 포트를 분리했다. 경계 시험은 별도 boundary.py로 픽셀과 시험 창 수신을 함께 기록했다. 공유 하네스에 따른 공통 오차 가능성이 있다. probe·focus·motion·scroll·edge는 후보 Shell.qml과 심사용 Python 브리지로 실행한 Qt 오프스크린 시험이다.
- [포트 표](../handoff/design/capture-bindings.md)에 제어 37701, 실제 0.0.0.0 UDP 36720/36721·36724/36725를 기록했다. 16회 실행 24개 점유 표본에서 부모·래퍼·송신 PID를 대조했다. 실행 전후 네 포트는 비어 있었다.

## S0 · QA-058 원격 입력 경계

[기존 QA](../qa/phase2e-151-r07-report.md)는 r07 결과다. 아래는 r09에서 새로 관측했다. 960×640 논리 창, 프로세스별 QT_SCALE_FACTOR, 4분할 중 B 하나만 실제 연결했다. B 선택 → F8 → 입력 시작 → 오른쪽 영상 끝을 가로질러 물리 좌표 1px 간격으로 내부 3점·배경 5점에 왼쪽 클릭을 보냈다. M-active.png와 M-boundary.jsonl에 영상 색, 좌표, 원격 시험 앱의 이동·누름·뗌을 남겼다. 두 런처 결과가 같았다.

|폴더|배율|y|마지막 영상 x|첫 배경 x|배경의 원격 수신|
|---|---|---:|---:|---:|---|
|boundary-1|100%|129|881|882|양쪽 639,89 → 513·514|
|boundary-1.25|125%|161|1102|1103|양쪽 5점 모두 없음|
|boundary-1.5|150%|194|1322|1323|양쪽 639,89 → 513·514|
|boundary-2|200%|258|1763|1764|양쪽 639,89 → 513·514|

배경 RGB(11,14,16) 40점 중 6점에서 수신했다. [Default](captures/after/151-r09/boundary-1/Default-boundary.jsonl)와 [Direct](captures/after/151-r09/boundary-1/Direct-boundary.jsonl)에서 x883부터는 무수신이다. 같은 B의 오른쪽 끝에 실제 클릭이 도달했다. 다른 호스트 입력이나 데이터 손실은 관측하지 않았다. 영상에 칠한 물리 픽셀과 입력 판정의 경계가 일치하지 않는다. 실제 반올림 원인은 미확정이다. 렌더러와 포인터 변환이 동일한 물리 사각형을 공유하고 우·하단 제외 범위 검사 후에만 원격 좌표로 변환하도록 권고한다. 바깥에서 시작한 누름을 배제하고 유효 드래그의 해제는 보존해야 한다. 양 런처의 네 변·최대화·배율별 외부 수신 0과 내부 수신을 재검증한다.

## 앱 교체 승인 및 복구

실행별 M-app-state.jsonl, M-trace.jsonl, M-frames.jsonl, M-switch.mp4, M-denials.txt와 M-*.png를 대조했다. 8회 112표본에서 최종 성공 4표본만 기존 앱 PID·세대·배정·프로필 SHA-256이 바뀌었다. 세대 1에서 2, 앱 1에서 2로 바뀌었다. PID는 아래 시험 앱 PID이며 송신 PID와 분리했다.

|폴더 및 호스트|Default|Direct|관측|
|---|---|---|---|
|shipped 출고 current=0|56012 → 6092|49332 → 42260|호스트 상태 미확인, 최종 승인 후 Second|
|status 계측|55228 → 51616|30864 → 29784|Desktop을 보고하고 최종 승인 후 Second|
|auth401 XML 401 시험용|40784 유지|29644 유지|TEST_AUTH_CANCEL_401, 기존 앱과 세대 유지|
|denied 인증 후 종료 거절 시험용|40488 유지|9344 유지|TEST_AUTH_CANCEL_DENIED, 기존 앱과 세대 유지|

1. **종료 영향과 미저장 안내 해소.** shipped/M-uncertain은 연결 전 저장 앱과 호스트 미확인을 구별했다. M-cold.jsonl의 idle·uncertain·dismissed에서 세션과 앱 PID가 없고 저장 해시가 같았다. M-confirm은 연결 칸 01 Desktop, 호스트 보고, 시작할 Second를 나눴다. 기존 앱 종료 가능성과 취소 후 저장을 안내하고 취소에 초점을 둔다. Esc와 버튼 취소, 동일 앱 선택, 배정 취소에서 기존 상태를 유지했다.
2. **인증 실패 후 상태·복구 안내 해소.** 임시 identity를 치운 M-replace-failed에서 읽기 권한과 인증 폴더를 안내했다. 클라이언트의 배정·새 실행 미변경과 원격 상태 미확인을 분리했다. M-failure-details는 identity_unavailable과 OS 오류 3, Esc는 원래 오류로 복귀했다. 누락 상태 재확인은 실패를 유지했다. 복원 후 M-verified의 인증 확인은 조회만 하고 M-retry에서 다시 승인받았다. shipped는 인증 성공 후에도 호스트 상태를 미확인으로 유지했다.
3. **서버 측 두 거절 분리.** auth401/M-denied는 PC 인증 실패와 연결·페어링 확인, denied/M-denied는 호스트의 앱 종료 거절과 종료 권한 확인을 안내했다. M-denied-details는 각각 authentication_failed / GameStream request rejected, quit_denied / Host did not confirm quit였다. M-denied-verified에서 조회가 성공하면 Desktop을 보고했다. 닫아도 배정은 유지됐다. 조회 성공을 종료 권한 회복으로 오해할 수 있어 “앱 목록 조회 성공 · 종료 권한은 다시 시도할 때 확인”으로 구체화할 여지가 있다. 거절 호스트에서 권한을 실제 복원한 후의 성공은 미검증이다.
4. **영상 시간.** 독립 12세대에서 trace 최초 ready와 frames의 trace_epoch_us + 첫 stage 2를 대조했다. 첫 디코딩은 ready 관측 후 130.011~214.971ms였고 첫 영상 전 10054는 없었다. status-Default.log와 status-Direct.log에서 이전 세대가 각각 426·424프레임 디코딩 후 10054로 종료됐고 새 세대는 83·90프레임을 디코딩했다. 녹화 CSV의 검은 표본은 0건이다. [8개 MP4 재디코딩](captures/after/151-r09/decode-review.txt)에서 각각의 프레임 수가 CSV 행 수와 같았다. 모니터 출력까지의 시간은 측정하지 않았다.
5. **구현팀 자료.** [UI 보고](../handoff/ui/151-r09/README.md)는 별도 8회 112표본, 12세대 102.815~223.066ms다. 첫 영상 전 오류 0건과 교체 시 이전 세대 오류 두 건의 구분은 독립 관측과 일치한다. [엔진 보고](../handoff/engine/r08-start/README-ko.md)의 과거 5건은 동시 실행 구간만 겹친다. 원인이나 해결을 확정하지 않는다.

## 잔존 S2

- **설정 초점 이탈.** scroll/drag933.tree에서 해상도 버튼이 y=-195인데 focused다. 해상도 변경 뒤 레일 x894·933을 끌고 Enter를 누르면 화면 밖 항목의 선택창이 열린다. scroll/enter-after-scroll.tree와 scroll.log에서 Esc 뒤 y154 복귀와 Tab 이동을 확인했다. 레일 조작 후 가려진 행의 키 입력을 받기 전에 행을 노출하거나 레일로 초점을 옮긴다.
- **기기 행 누름 대비.** probe/row-press.png의 표시 이름 없음 글자 #bec3c9와 배경 #5b5e61은 3.68대 1이다. 누름 오버레이를 글자 뒤로 옮기고 배경 밝기 변화를 줄여 4.5 이상을 확보한다.

## UI 및 UX · 각 항목 20점

|UI|점수|근거|
|---|---:|---|
|시각 위계|19|status/Default-confirm의 현재·목표 구분, shipped/Direct-replaced의 영상 우선 구조|
|그리드·여백|18|probe/layout의 지도와 목록 정렬, 960에서 하단 조작군 밀집|
|한글·아이콘·곡선|18|probe/light-popup, focus/tab11의 확대 한글과 체크는 읽히고 확대 윤곽에 계단이 보임|
|색·상태·일관성|17|boundary-1/Direct-active의 입력 띠와 글자, 기기 누름 대비 부족|
|모션·전환|18|motion/early·middle·settled, probe.log 140→0ms, 앱 교체 녹화 표본 한계|
|UX|점수|근거|
|탐색·학습|18|motion/search의 검색 결과, probe/devices와 confirm의 대상 구분|
|조작 효율|17|verified.log 양쪽 되돌리기·재시작 보존, 오류 상세 왕복과 재인증 단계|
|입력 안전·상태 인지|10|B 입력 표시는 명확하나 3개 배율에서 영상 외 클릭 전달|
|오류 예방·복구|15|취소·재승인·실패 보존은 재현, 경계 오입력을 사전 차단하지 못함|
|접근성·키보드|16|focus/tab11과 probe/bad.tree는 양호, 레일 뒤 숨은 포커스가 Enter를 받음|

## impeccable critique · 32/40

|휴리스틱|점수|관측|
|---|---:|---|
|상태 가시성|4|연결과 호스트 보고, 인증 확인을 분리|
|현실 일치|4|앱 이름과 미저장 작업 영향 명시|
|사용자 통제|3|취소와 재승인 가능, 경계 클릭 회수 불가|
|일관성|3|두 런처 공통 동선, 누름 대비 편차|
|오류 예방|1|외곽 배경이 원격 클릭으로 전달됨|
|기억 부담 완화|4|교체 전 현재 칸과 목적 앱 병기|
|유연성·효율|3|목록과 지도 대체 가능, 레일 후 키 위치 불명확|
|미니멀리즘|3|상세 분리, 호스트 보고와 미확인 문구 중복|
|오류 진단·복구|4|세 오류별 원인·조치·확인·안전한 복귀|
|도움말|3|상황별 설명은 제공, 종료 권한 재확인 범위 보완 여지|

## ui-ux-pro-max 고정 32항목

|원순번|판정|r09 관측 근거|
|---|---|---|
|Process 1|P|destructive action modal keyboard focus UX 검색 후 취소 초점 확인|
|Process 2|P|quick-reference 1~3 접근·입력·성능 점검|
|Process 4|U|앱 18px·프로세스 36px·저동작 확인, OS 최대 글자 미검증|
|Process 5|P|probe/settings와 light-settings 별도 실측|
|Process 6|P|probe 가시 focusable 트리 44 미만 0, start와 split 하단 노출|
|Visual Quality 1|P|probe/start·devices 선형 아이콘|
|Visual Quality 2|P|layout·settings의 동일 탐색 기호|
|Visual Quality 4|P|focus/opt-hover와 opt-press 차이 296×46 내부|
|Visual Quality 5|P|Main.qml 공통 panel·outline·accent와 밝은 메뉴|
|Interaction 1|P|row-held·opt-held의 pressed와 tile-press|
|Interaction 2|P|edge10·90 지도 44×118 및 53×185, 목록 230×62, 레일 44|
|Interaction 3|P|probe.log 공통 140ms·감소 0|
|Interaction 4|P|start 빈 주소 비활성, edge10 편집 중 지도 Tab 0|
|Interaction 5|U|Qt 접근 트리 확인, 실제 내레이터 순서 미검증|
|Interaction 6|F|경계 배경과 영상 입력 영역 충돌|
|Light/Dark Mode 1|P|settings 기본 문자 어두움 13.87, 밝음 17.45대 1|
|Light/Dark Mode 2|F|보조 문자 기본 7.27·7.92, 누름 3.68대 1|
|Light/Dark Mode 3|P|outline과 panel 대비 4.33·6.52대 1|
|Light/Dark Mode 4|P|popup·light-popup 배경 #262729·#939394와 메뉴 #303436·흰색|
|Layout 1|P|960 active와 1280 wide의 헤더·작업영역 노출|
|Layout 2|P|motion/adjacent와 drag933의 레일·메뉴 분리|
|Layout 4|P|probe.log 거터 24·32|
|Layout 5|P|Main.qml 기본 4, 복구 열 간격 12, 메뉴 간격 8|
|Accessibility 1|P|probe/start.tree 가시 장식 아이콘 중복 없음|
|Accessibility 2|P|selected.tree 칸 번호·빈 화면 설명|
|Accessibility 3|P|popup.tree 목록 상태, selected 및 opt-held 선택·누름|
|Accessibility 4|P|bad.tree 필드명과 오류 설명 연결|
|Accessibility 5|P|입력 중·선택됨 문자와 체크|
|Accessibility 6|P|probe/maxfont·appfont36과 저동작 앱 범위|
|Accessibility 7|F|scroll/drag933.tree 화면 밖 focused 버튼에 Enter 동작|
|Accessibility 8|P|edge10·90 수치 입력과 목록·Enter 대체|
|Accessibility 11|P|probe/bad의 오류·입력 유지와 valid 수정 경로|

## 남은 검증

출고 호스트의 current=0과 인증 전후 미확인은 재현했다. 네트워크 응답 소실에 따른 quit_unconfirmed 및 response_unknown 문구는 Main.qml 분기만 확인했다. 실제 응답 소실과 이 경로의 재시도는 미검증이다. 물리 입력 장치·OS 전역 배율과 최대 글자·내레이터·최대화·나머지 영상 경계·4개 동시 실세션·QA-060 버튼 리셋·전체 기능 QA도 이 재심에서 통과 처리하지 않았다.
