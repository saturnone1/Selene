# Moonlight 151-r08 최종 후보 독립 디자인 재심 · 2026-12-16

**고정 디자인 기준으로 승인 가능. UI 93/100, UX 92/100, impeccable 37/40, ui-ux-pro-max 30/32(93.75%).** 검증한 디자인 동선에서 S0 0건, S1 0건, S2 2건이다. [기준](rubric.md)은 UI 90, UX 90, 휴리스틱 36, 체크리스트 29개 이상과 중대 결함 0건이다. 별도 UI 환산은 37.2/40이다. r08에서 새로 채점했다.

**전체 출고 승인은 보류한다.** r07의 승인 전 앱 교체 S1은 출고 호스트와 양 CMD에서 해소됐고 Direct F4 안내도 일치했다. 한편 최초 미디어 연결이 준비되기 전 10054로 끊긴 사례가 있다. 원인과 재발 범위가 불명확해 출고 안정성 및 전체 기능 QA는 별도 확인이 필요하다. 실패한 실행은 성공 횟수에 넣지 않았다.

## 후보와 증거

[구현팀 H](../handoff/ui/151-r08/)의 [README](../handoff/ui/151-r08/README.md), [postcheck.json](../handoff/ui/151-r08/postcheck.json), [checkpoints.csv](../handoff/ui/151-r08/checkpoints.csv)를 [독립 실행 I](captures/after/151-r08/)와 대조했다. builds/151-r08/Moonlight 내 목록 3,139파일은 독립 실행 전후 모두 불일치 0건이다. I/postcheck.txt 참조.

|고정 대상|직접 확인한 SHA256|
|---|---|
|manifest.csv|933B555631532BBA9C7EC05F1CF689DEBD57683467009F5A0E5A2C21F816A5B7|
|Main.qml|278FDB00C5CD8F2053FC98C923E655B1DA42285A7738899668DB62683CCC2979|
|moon151.dll|E5762D5D2284905255278BEB713D6B7103C6AAD0CAA8F5E20754C2FC48C15D6B|
|출고 sunshine-host.exe|1E050DAFF1384DFF5BCE5C84FB132D8C27C07116CA546CA873514BD674F62CBA|

- Default.cmd와 Direct.cmd를 사설 데스크톱에서 매회 임시 --profile …/workspace.json, --identity-dir …/identity로 실행했다. 개인 프로필과 OS 설정은 변경하지 않았다. 앱 교체와 4세션은 구현팀 public_live.py·desktop.py를 별도 경로와 포트에 맞춰 복사해 독립 실행했다. 같은 시험 도구 계열이라는 한계가 있다.
- N은 [키·배치 독립 캡처](captures/after/151-r08/verified-native/), L은 [독립 4세션 기록](captures/after/151-r08/live/151-r08/)이다. 파일명에서 런처 접두사와 png를 일부 생략했다. I/probe.py, focus.py, motion.py, search.py, edge.py, cached.py, isolated-rail.py는 패키지 QML·DLL과 ui/main.py·workspace.py 사본의 격리 QtTest다. CMD와 QtTest의 증거를 구분했다.

## 승인 전 상태·취소·실패·최종 승인

**독립 확인.** [Default 실행](captures/after/151-r08/retest-43601/151-r08/Default-app-state.jsonl)과 [Direct 실행](captures/after/151-r08/confirm-run/151-r08/Direct-app-state.jsonl)이 최종 근거다. 각 링크와 같은 폴더에 apps, confirm, cancel-app, cancel-button, failure-250ms, pending-final, replaced 캡처 및 trace가 있다. 960×640에서 F8로 A의 Desktop을 연결하고 기기 → 대상 PC → 앱 목록 → Second 연결을 한 번 눌렀다. 출고 호스트는 상태를 조회할 수 있을 때마다 current=0을 보고했다.

|단계|Default · 127.0.0.1:43601|Direct · 127.0.0.1:44251|
|---|---|---|
|최초 상태|Desktop PID 19416, 세대 1 준비|Desktop PID 28288, 세대 1 준비|
|확인 창과 추가 1.2초 대기|PID·세대·배정·프로필 유지|동일|
|Esc 후 재요청, 화면 취소 버튼|두 번 모두 목록 복귀, 원 상태 유지|동일|
|시험용 인증 경로를 일시 분리한 후 계속|오류 표시, 원 프로세스 생존·세대 1 준비|동일|
|인증 복구 후 재요청, 최종 승인 직전|Desktop, 프로필 SHA 5218f150…|Desktop, 프로필 SHA 688b4707…|
|명시적으로 계속 클릭 후|Second PID 50072, 세대 2 준비, 앱 2, SHA d4773161…|Second PID 27348, 세대 2 준비, 앱 2, SHA 2e2f2c33…|

두 실행의 before부터 pending-final까지 각각 8개 관측값에서 원 PID가 생존했고 세션·저장 배정·SHA가 유지됐다. failed 시점에는 인증 경로가 없어 원격 current를 읽지 않았다. 성공 후에만 원 PID 종료와 새 PID 생존을 확인했다. 새 세션에서 Default 60프레임, Direct 58프레임을 디코딩했다. [r07의 승인 전 변경](scorecard-r07-switch.md)은 이 범위에서 재현되지 않았다.

**제출 근거에 한정.** H/same-path, shipped-repeat의 두 모드, status-repeat Default 및 status-recheck Direct에서 구현팀은 최초 실행, 동일 앱 재사용, 배정 취소, 승인 실패와 성공을 관측했다. H/race의 주소·세대 변경 후 오래된 요청 거부도 확인했다. 이 추가 분기와 계측 호스트를 독립 재실행한 것으로 계산하지 않았다. 인증 성공 뒤 서버가 종료를 거부하는 경로는 미검증이다.

**제외한 시험과 위험.** I/151-r08의 첫 시도는 취소 좌표 x=610이 버튼 밖이라 해당 클릭을 인정하지 않았다. 최종 근거는 x=636에서 목록 복귀와 상태 보존을 모두 확인했다. I/confirm-run/Default.log 및 I/retest/Default.log에서 첫 스트림이 10054로 종료돼 교체 전 원 PID가 이미 없었다. I/final-run은 포트 충돌 10048로 시작하지 못했다. 새 포트에서 유효한 연결로 다시 시험했다. 구현팀도 별도 실행 세 건에서 첫 영상 전 10054를 보고하고 재시험했다. 같은 증상으로 보이지만 공통 원인은 미확정이다. 앱 교체 S1과 초기 연결 실패를 구분한다.

## 키 안내와 동작 대조

I/route.py로 한국어·he·ckb와 두 모드를 실행했다. N/*-homeF4, *-listF4, *-home-filter, *-list-filter, *-help, *-F10과 H/*-route-* 장면을 대조했다.

|항목|Default|Direct|
|---|---|---|
|첫 화면 F4|관리 열림|기기 검색 포커스, Alph 입력 확인|
|기기 목록 F4|관리 열림|검색 포커스, a 입력 확인|
|F1 안내|F4 관리, F10 설정|F4 PC 검색, F10 명령 검색|
|F10|설정 열림|명령 창, PC 검색 F4 표시|
|판정|일치|일치|

Direct 첫 화면에서 관리 버튼, F12+M, F10에서 관리 검색 후 Enter가 각각 관리 화면을 열었다. N/Direct-button-end, Direct-hostkey-end, Direct-ko-command-result를 확인했다. Direct-F10-search-end에서는 Alpha가 검색란에 입력됐다. r07 Main.qml 267행은 기기 목록에서만 Direct 검색을 호출해 첫 화면 F4가 관리로 갔다. r08은 Direct에서 먼저 기기 목록으로 이동한 뒤 검색에 초점을 준다. 출고 모드 기준과 이번 독립 관측이 일치하며 r07 S2는 해소됐다. [r05 QA-065](../qa/phase2d-151-r05-report.md)는 당시 빌드의 판정이다.

## B·A·C와 고정 동선

- **B 스튜디오와 분할.** 양 L/studio-1280, split-active, settings-release, esc-release, three, four-return에서 밝은 영상 위 B만 라임 입력 띠와 통계가 있고 C는 선택 테두리와 문구가 남는다. 하단 C 연결 해제·재연결·입력 전환과 B 입력 해제가 구분된다. 실제 루프백 네 세션에서 양쪽 pointer.json 모두 B만 512·513·514를 받았다. 설정과 Esc에서 입력이 풀렸고 trace 세션 수는 4→3→4였다. 별도 QA 봇의 모든 키·호스트 이벤트 검사를 대체하지 않는다.
- **A 기기와 C 배치.** L/hosts-1280에서 실시간 썸네일, 현재 칸·주소·연결 상태가 행 단위로 읽힌다. L/layout-1280은 지도와 우측 선택이 일치한다. N/양 layout-before → draft → applied → later-host → QHD → reduce → undo → restart에서 layout만 복원됐고 등록과 설정이 유지됐다. [승인 QML](captures/before/run/previews/)의 같은 장면과 비교했다.
- **먼저 연결하기와 오류.** I/probe/start → bad → valid와 s150/search에서 주소 오류 보존·교정과 등록 기기 검색을 확인했다. s150/reject99.tree는 01↔02와 10~90 설명을 필드에 연결한다. 45로 수정해 적용했다. 실제 LAN 발견 범위는 미검증이다.
- **9면과 RTL.** I/edge10·90과 cache10·90에서 편집 중 지도·목록은 Tab 대상에서 제외되고 보관된 Press가 상태를 바꾸지 않았다. 종료 후 960·1280, 10·90%, 양 모드의 클릭 5점·Enter·Space·Press가 128/128 일치했다. he·ckb의 관리 도움말은 52~74×44로 측정됐다. I/{default,direct}-{he,ckb}-{960,1280}.log의 중심선과 바깥 경계 888개 검사에 불일치가 없었다. Direct는 관리 버튼으로 진입했다.
- **전환과 확대.** I/check.log에서 양 L/live.mp4를 96×64 회색조로 디코딩했다. 평균 밝기 3/255 미만은 Default 78장 중 63~66번, Direct 79장 중 64~67번이며 모두 최소화 중이다. 일반 창의 검은 표본은 0개였다. I/probe/motion0과 motion200의 저동작 픽셀 차이는 0이다. I/focus/tab11의 36px 프로세스 글꼴과 H/tree-focus의 960·1280 초점 50표본에서 창 밖 버튼은 없었다. I/s125·s150·s200/scroll은 960 창의 Qt 배율 시험이다.

## 잔존 S2 및 권고

1. **앱 교체 결과를 더 명시한다.** confirm은 ‘연결된 칸 01 · Desktop’, ‘호스트 상태 미확인’, ‘시작할 앱 Second’를 표시하지만 확정 버튼은 ‘계속’이다. 원 PID가 종료되는 실제 동작에 맞춰 ‘Desktop을 종료하고 Second로 교체’처럼 결과를 밝히고 미저장 작업을 확인하도록 안내한다. 현재는 명시적 클릭과 두 취소 경로가 보장돼 S2로 판정했다.
2. **인증 실패 후 복구 안내를 보강한다.** failure-250ms에 ‘지정된 경로를 찾을 수 없습니다 (os error 3)’가 나온다. 기존 앱 유지 여부, 인증 확인과 재시도 방법을 먼저 보여주고 기술 상세는 분리한다. 시험용 경로 분리로 유도한 오류에 한정한다.

## 점수표

|UI|/20|근거|
|---|---:|---|
|시각 위계|19|밝은 B 영상에서도 선택·입력이 명확하다. 교체 창의 결과 강조는 개선 가능|
|그리드·여백|19|관리 레일과 콘텐츠 간격 8, 960·1280 지도와 목록 정렬|
|한글·아이콘·곡선|18|배율별 윤곽 선명. 통계와 극단 폭 칸 번호는 작은 활자 의존|
|색·상태·일관성|19|양 테마 체크·포커스 및 B/C 상태 분리|
|모션·화면전환|18|안정된 세션에서 일반 전환 공백 없음. 최초 연결 중단과 캡처 사이 지연은 한계|

|UX|/20|근거|
|---|---:|---|
|탐색·학습|19|두 모드의 F4·F10 안내와 실제 경로 일치|
|조작 효율|19|검색 즉시 입력, 관리 대안 3개, 지도·목록 일치|
|입력 안전·상태 인지|19|승인 전 원 PID·배정·세대 보존, B 단독 포인터. 계속 문구 보완 필요|
|오류 예방·복구|17|Esc·버튼 취소와 인증 실패 모두 원 상태 유지. 경로 오류의 다음 행동이 불명확|
|접근성·키보드|18|확대·키보드·Press·레일 확인. 실보조기술은 미검증|

|impeccable 휴리스틱|/4|근거|
|---|---:|---|
|시스템 상태 가시성|4|로컬 앱과 호스트 보고 분리, 4→3→4|
|현실과 대응|4|대상 PC·칸·기존 앱과 요청 앱 명시|
|통제와 자유|4|두 취소 및 되돌리기·재시작|
|일관성과 표준|4|모드별 F4·F10 일치|
|오류 예방|3|승인 전 보존 확인, 종료 영향 문구 미흡|
|기억 부담 완화|4|현재 매핑 및 하단 명령 대상 표시|
|유연성과 효율|4|검색·관리 다중 경로, 숫자 입력 대안|
|간결성과 미학|4|B·A·C의 영상과 조작부 위계 유지|
|오류 진단과 복구|3|인증 실패 보존, 원시 오류 노출|
|도움말과 문서|3|키 안내 개선, 실패 복구 설명 부족|

## ui-ux-pro-max 고정 32항목

[고정 분모](rubric.md)의 원문 순번을 사용했다. **P 30, F 0, U 2**이며 미검증도 분모에 포함한다. 데스크톱 논리 단위와 실제 포인터 범위의 판정이다.

|영역·순번|판정|이번 후보의 근거|
|---|---|---|
|Process 1|P|confirm destructive action 관련 UX 검색|
|Process 2|P|quick-reference §1~3 접근·입력·전환 검토|
|Process 4|U|앱 18px·프로세스 36px·저동작 확인, OS 최대 글자 미검증|
|Process 5|P|I/check.log 어두운 패널 별도 측정|
|Process 6|P|H 트리 2,185개 표본에서 44 미만 0건. RTL 실효 경계 확인|
|Visual Quality 1|P|시작·설정의 SVG 아이콘|
|Visual Quality 2|P|탐색과 검색의 공통 선형 스타일|
|Visual Quality 4|P|I/check.log 누름 차이는 296×46 선택지 내부|
|Visual Quality 5|P|두 테마 공통 panel·accent·outline|
|Interaction 1|P|I/focus/opt-held.tree 눌림과 probe/row-press·tile-press|
|Interaction 2|P|지도 44×118 이상, 도움말 52×44 이상, 레일 폭 44|
|Interaction 3|P|I/probe.log 공통 140→0ms|
|Interaction 4|P|편집 중 보관된 접근 액션 무효, 빈 주소 등록 비활성|
|Interaction 5|U|Qt 이름 누락 0건. 실제 내레이터 순서 미검증|
|Interaction 6|P|관리 레일·도움말 분리와 지도 편집 차단|
|Light/Dark Mode 1|P|#161b17/흰색과 #f4f6f8/#242729 모두 4.5 이상|
|Light/Dark Mode 2|P|#48544d/흰색 7.92, #afb5bc/#242729 7.27 대 1|
|Light/Dark Mode 3|P|#536159/흰색 6.52, #828b91/#242729 4.33 대 1|
|Light/Dark Mode 4|P|메뉴 뒤 패널 #939394·#262729, 전경 흰색·#303436|
|Layout 1|P|960·1280 Studio와 split-active 상하단 노출|
|Layout 2|P|레일과 F4 내용 간격 8, 저장 알림과 다음 행 분리|
|Layout 4|P|960·1280 거터 24·32|
|Layout 5|P|도구 4·8, 관리 행 12, 레일 간격 8|
|Accessibility 1|P|I/probe/start.tree 장식 아이콘 별도 노출 없음|
|Accessibility 2|P|칸·조절점·입력 지우기 이름|
|Accessibility 3|P|해상도 expanded, 타일 selected, 선택지 pressed|
|Accessibility 4|P|I/s150/reject99.tree 필드명과 유효 범위 연결|
|Accessibility 5|P|선택됨·입력 중 문자와 메뉴 체크|
|Accessibility 6|P|앱 저동작 및 격리 확대 설정 50표본. OS는 별도 U|
|Accessibility 7|P|I/s200/scroll과 focus/tab11 초점 가림 없음|
|Accessibility 8|P|조절점 외 수치 직접 입력 및 Enter|
|Accessibility 11|P|I/probe/bad와 s150/reject99에서 오류 연계·값 유지·수정|

## 최종 승인 범위와 미검증

디자인 심사 범위에서 승인 가능하다. r07의 추가 S1과 Direct F4 불일치는 검사한 두 경로에서 해소됐다. 초기 10054의 원인과 재발 범위, 인증 성공 후 서버 종료 거부, 모든 동시 변경 조합과 호스트별 실제 키·버튼 전체, 물리 터치·모니터 출력, OS 전역 최대 글자·내레이터, 원어민 번역 품질, 전체 출고 기능 QA는 미검증이다. 이 항목은 통과로 처리하지 않았다.
