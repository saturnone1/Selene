# Moonlight 151-r06 독립 디자인 재심 · 2026-12-16

**불합격. UI 91/100, UX 90/100, impeccable 35/40, ui-ux-pro-max 26/32(81.25%).** 관측된 S0 0건, S1 0건, S2 2건이다. [고정 기준](rubric.md)의 UI 90, UX 90과 중대 0은 충족했다. 휴리스틱 36과 체크리스트 29개에 미달했다. 별도 시각 환산 36.4/40이다. r06 장면만으로 산정했다.

가장 먼저 고칠 곳은 **히브리어·소라니 F4 관리 화면의 스크롤바**다. 접근 트리상 Help 버튼은 54×44이지만 960 창에서 실제로 누를 수 있는 폭은 10이다. 9면 10%·90% 배치와 설정 화면에서는 이전에 보고된 문제가 이번 재현 범위에서 해소됐다.

## 후보와 근거 구분

|고정 대상|직접 확인한 SHA256|
|---|---|
|manifest.csv|2E31483813C22592E9DDF20AAC70D9EB0D2C40BF8F4239A9141FC4DCCFFE24D9|
|moon151.dll|E5762D5D2284905255278BEB713D6B7103C6AAD0CAA8F5E20754C2FC48C15D6B|
|Main.qml|9EAC16D1B6EF588B8C3A578C07E8B3F4C3DFF1FB84970C6F142B4C8637D0A668|

- [제출 자료 H](../handoff/ui/151-r06/)의 manifest와 builds/151-r06/Moonlight 목록 3,139개를 대조해 불일치 0개를 확인했다. review-32.csv 전 행의 해시가 동일하다. H/README.md, edges.jsonl, cached-actions.jsonl, tree-edge-*, ui-edge-*, 두 모드 화면과 녹화는 구현팀 수집 자료다. ui-coverage.csv의 94행은 부분 관측이고 140행은 런처 미검증이다. 독립 기능 QA로 계산하지 않았다.
- [독립 증거 I](captures/after/151-r06/)에서 verified.py·rtl.py·rtl2.py·rtl3.py·rtl4.py·help.py에 151-r06을 전달해 사설 데스크톱의 Default.cmd와 Direct.cmd를 임시 --profile …/workspace.json 및 --identity-dir …/identity, 별도 앱 데이터로 실행했다. 사진은 verified-native/ 아래에 있다. 언어 프로필은 종료 전 원래 바이트와 일치했다.
- I/edge.py·cached.py·rail.py·probe.py·focus.py·search.py·motion.py는 패키지 Shell.qml, Main.qml, 엔진과 ui/main.py·workspace.py 사본을 사용한 격리 QtTest다. 실제 CMD 시험과 구분한다. I/check.py는 H 영상과 트리를 재집계한다. 아래 파일명은 png와 런처 접두사를 일부 생략했다.

## 9면 극단 비율 재현

I/edge10.log·edge90.log는 Direct 방식, cache10.log·cache90.log는 Default 방식이다. 960에서 주소 등록 → 배치 → 9면 → 비율 조절 → 첫 손잡이 → 10 또는 90 → Enter를 실행하고, 동일 상태에서 1280으로도 시험했다. 10% 대상은 01(A), 90% 대상은 02(pane1)다.

|창과 비율|편집 종료 후 지도|같은 칸의 우측 행|조작 결과|
|---|---|---|---|
|960×640, 10%|44×118|230×62|01 선택과 교환 원본 A|
|960×640, 90%|44×118|230×62|02 선택과 교환 원본 pane1|
|1280×840, 10%|53×185|230×62|01 선택과 교환 원본 A|
|1280×840, 90%|53×185|230×62|02 선택과 교환 원본 pane1|

- **편집 중** 타일과 목록의 현재 칸 버튼은 Qt 접근 트리에서 0개였다. I/edge10·90의 30회 Tab에서 해당 대상 정지 0회, 양쪽 포인터 클릭 후 상태 변화 0회였다. I/cache10·90은 편집 진입 전 보관한 두 접근 참조를 편집 중 호출했다. 8회 Press와 강제 포커스 후 Enter·Space 16회 모두 chosen, sourceId, destId, active가 유지됐다. 44×44 조절점은 별개로 노출된다. H/cached-actions.jsonl 및 tree-edge-*-editing과 일치한다.
- **편집 후** 지도와 우측 목록 각각 네 모서리 안쪽과 중앙 클릭, Enter, Space, Qt Press를 수행했다. 2개 방식 × 2개 크기 × 2개 비율 × 2개 위치 × 8개 조작의 128/128이 동일한 선택과 교환 원본을 만들었다. 원격 입력은 없는 격리 시험이다. H/edges.jsonl, tree-edge-*-finished와 일치한다. I/edge90/960normal 및 edge10/960edit에서 좁은 칸은 번호로 식별한다. 아래쪽 행은 목록 스크롤이 필요하다.
- H/tree-*.json에서 버튼·필드·목록 2,185건을 다시 세어 이름 누락과 44 미만이 모두 0건이었다. 반복 표본이며 실제 포인터가 닿는 크기는 별도 검사했다.

## RTL 대조와 남은 S2

**설정 및 주소**. I/verified-native/Default-he-header-settings와 Direct-ckb-header-settings, 각각의 header-wide를 H/Default-locale-he-settings 및 Direct-locale-ckb-settings와 대조했다. 설정 제목·설명이 같은 오른쪽 시작선에 정렬되고 검색·공통·화면과 영상 항목이 현지어로 보인다. 값은 반대편에 배치되며 1280×720과 4000의 숫자 순서가 유지된다. Direct의 F10은 명령 창을 열어 설정은 두 모드 모두 헤더 클릭으로 비교했다. I/*-devices와 *-entry에서 주소 192.0.2.45:47989가 왼쪽부터 같은 순서로 표시됐다. 주소를 저장하거나 연결하지 않았다.

### S2-1. 관리 화면의 레일이 Help와 입력란을 덮음

두 모드에서 RTL 프로필로 F4 → Help 중앙 부근 (45,100) 클릭 시 열리지 않고 우측 (72,100) 클릭 시 열린다. I/verified-native/*-manage, *-help-click, *-right-help 참조. I/rail.py로 he·ckb 양쪽의 실제 경계를 확인했다. [he.log](captures/after/151-r06/he.log), [ckb.log](captures/after/151-r06/ckb.log)에서 다음과 같다.

|창|Help x 범위|레일 x 범위|y=100 클릭 경계|남은 폭|
|---|---|---|---|---:|
|960|24~77|24~67|67 무반응, 68 열림|10|
|1280|32~97|32~75|75 무반응, 76 열림|22|

스크롤 손잡이가 Files and text와 입력 아이콘 위에도 보인다. 우측 끝으로 열 수 있어 S2다. Main.qml의 page 7 Flickable에서 management가 body.width-18을 쓰고 RTL 레일은 콘텐츠와 같은 왼쪽에서 시작한다. 레일 전용 44와 여백 8을 확보하고 RTL에서는 콘텐츠 원점을 그만큼 오른쪽으로 이동한다. 폭 계산도 같은 값으로 줄인다. 양 창에서 Help의 양 끝과 중앙 클릭, 왼쪽 레일 드래그를 분리해 재검사한다.

### S2-2. 설정 밖의 영어 혼용

I/*-devices의 Add PC, Find PCs, Manage, I/*-entry의 Alias와 영어 주소 안내가 현지어 제목·취소와 섞인다. I/Direct-ckb-settings는 F10 명령 창이며 Zoom selected pane 등 영어가 남는다. H/README.md의 언어 키 매핑은 he·ckb 각각 135/336이다. 이 수를 화면의 번역률로 사용하지 않았다. 기기 추가와 관리, 명령 창의 작업명부터 번역하고 주소·포트는 LTR로 유지한다. 원어민 문장 품질은 미검증이다.

## 고정 장면과 전환

- 01·05·06·11. I/probe/start에서 사진과 주소·LAN 작업이 분리된다. bad.tree는 잘못된 주소와 오류 설명을 보존하고 valid로 이동한다. I/s150/search에서 studio 검색 한 건, 양 H/search-title에서 Alpha와 ‘앱 일치 · Delta App’을 확인했다.
- 02·03·08·09. I/probe/popup → returned에서 선택 후 해상도로 초점이 복귀한다. I/motion/drag894·drag933은 설정 레일만 움직이고 x=886의 adjacent에서 화면 맞춤 선택이 열린다. I/s125·s150·s200/scroll에서 11회 Tab 후 통계 행이 보인다. I/focus/tab0·5·11은 프로세스 글꼴 36px에서 x=18, 폭 825, 아래 끝 최대 622다. H/tree-focus-960·1280 각 25건의 초점 버튼 중 창 밖 0건이다.
- 07·10·13. 양 I/verified-native/layout-before → draft → applied → later-host → QHD → reduce → undo → restart에서 변경된 필드는 layout뿐이었다. 재시작 후 추가 등록·해상도·저동작이 보존됐다. I/s150/reject99.tree에는 비율 필드와 01↔02 대화상자, 10~90 오류 설명이 연결되고 45로 교정됐다. H/av1-failed의 C에는 짧은 한국어 안내와 대상 03 자동 코덱 재시도가 보인다.
- 04·12·13. 양 H/split-active에서 B에만 입력 띠와 통계가 있고 C에 선택 테두리와 문구가 보인다. 하단은 C 연결 해제·재연결·입력 전환, B 입력 해제로 나뉜다. 양 trace에서 C 선택/B 입력 → 입력 공백, 세션 4→3→4가 확인된다. settings-release, esc-release, three, four-return과 대조했다. 양 pointer.json에서 512·513·514는 B에만 있다. 구현팀 수신 관측이다.
- I/check.log에서 양 live.mp4 각 80프레임을 회색조 96×64로 디코딩했다. 평균 밝기 3/255 미만은 모두 65~68번이다. Direct는 네 프레임 모두 최소화 중이다. Default는 65~67번이 최소화 중이고 68번은 캡처 1797385414596~4608ms 안에 포커스가 4606ms에 복귀했다. 69번은 정상이다. 검은 구간의 Qt 교체는 각 Default 27, Direct 29회다. 일반 창 전환의 별도 검은 표본은 없다. 복원 경계의 실제 모니터 출력은 미검증이다. I/motion/early·middle·settled와 저동작 I/probe/motion0·motion200을 비교해 후자 두 장의 픽셀 차이 0을 확인했다.

## 점수 근거

[승인 QML](captures/before/run/previews/) B 스튜디오의 상태 띠, A 기기 행, C 지도와 우측 목록을 비교 기준으로 삼았다.

|UI|/20|근거|
|---|---:|---|
|시각 위계|19|밝은 영상 위 B/C 구분 명확. 통계가 영상 일부를 덮음|
|그리드·여백|17|거터 24→32와 배치 도구 축약은 안정적. RTL 관리 레일 겹침|
|한글·아이콘·곡선|18|I/s125~200 한글과 아이콘 선명. 좁은 칸과 통계는 작은 활자 의존|
|색·상태·일관성|19|양 테마 메뉴 체크와 라임 역할 명확. 관리 화면 레일이 문자와 중첩|
|모션·화면전환|18|일반 전환과 저동작 확인. 실제 복원 지연은 미검증|

|UX|/20|근거|
|---|---:|---|
|탐색·학습|18|앱 일치 사유와 현지어 설정, 등록 화면 영어 혼용|
|조작 효율|18|지도·목록 결과 일치, RTL 도움말 클릭 범위 제한|
|입력 안전·상태 인지|19|편집 중 보관된 액션 무효, 양 모드 C/B 구분. 독립 호스트 검증 보류|
|오류 예방·복구|19|99 교정, AV1 조치 안내, 양 CMD 되돌리기 보존|
|접근성·키보드|16|확대·키·Press 일치. RTL 레일 충돌과 실제 보조기술 검증 공백|

|impeccable 휴리스틱|/4|장면|
|---|---:|---|
|시스템 상태 가시성|4|split-active와 three·four-return|
|현실과 대응|3|RTL 설정과 등록 화면 용어 혼용|
|통제와 자유|4|undo·restart와 메뉴 복귀|
|일관성과 표준|3|설정과 관리의 레일 배치 차이|
|오류 예방|4|비율 편집 중 교환 차단과 수치 오류 보존|
|기억 부담 완화|4|앱 일치, 번호, 하단 대상|
|유연성과 효율|3|지도·목록 128회 일치, Help 유효 폭|
|간결성과 미학|3|접힌 도구, 관리 화면 중첩|
|오류 진단과 복구|4|주소·비율 교정, 대상별 재시도|
|도움말과 문서|3|설정 설명과 Help 접근 제한|

## ui-ux-pro-max 고정 32개

[제출 원문과 순번](../handoff/ui/151-r06/review-32.csv). P 26, F 4, U 2. U도 분모에 포함한다. S2-1 한 건이 크기·조작 충돌·가림에 걸쳐 영향을 준다.

|영역·순번|판정|근거|
|---|---|---|
|Process 1|P|RTL scroll touch targets 관련 UX 검색|
|Process 2|P|quick-reference §1~3 접근·입력·전환 검토|
|Process 4|U|앱 18px·프로세스 36px 시험, 실제 OS 최대 글자 미검증|
|Process 5|P|I/check.log 어두운 패널 별도 측정|
|Process 6|F|RTL 관리 Help 유효 폭 10·22|
|Visual Quality 1|P|시작·설정의 SVG 아이콘|
|Visual Quality 2|P|내비게이션·검색의 동일 선형 스타일|
|Visual Quality 4|P|I/check.log 눌림 변화가 296×46 선택지 안에 한정|
|Visual Quality 5|P|두 테마 panel·accent·outline 공통 역할|
|Interaction 1|P|I/focus/opt-held와 probe/row-press·tile-press|
|Interaction 2|F|9면 목표는 44 이상. he·ckb Help 실제 클릭 폭 미달|
|Interaction 3|P|I/probe.log 공통 140→0ms|
|Interaction 4|P|편집 중 저장된 Press와 Enter·Space 무효, 트리에서 제외|
|Interaction 5|U|Qt 이름 표본 누락 0, 실제 내레이터 순서 미검증|
|Interaction 6|F|F4 화면에서 스크롤 레일이 Help 클릭을 가로챔|
|Light/Dark Mode 1|P|#161b17/흰색 및 #f4f6f8/#242729 모두 4.5 이상|
|Light/Dark Mode 2|P|#48544d/흰색 7.92, #afb5bc/#242729 7.27 대 1|
|Light/Dark Mode 3|P|#536159/흰색 6.52, #828b91/#242729 4.33 대 1|
|Light/Dark Mode 4|P|메뉴 뒤 패널 #939394와 #262729, 메뉴 흰색·#303436|
|Layout 1|P|split-active 960 하단 및 1280 헤더 노출|
|Layout 2|F|RTL 고정 레일이 스크롤 콘텐츠 Help와 Files and text를 덮음|
|Layout 4|P|I/probe.log 960·1280 외곽 24·32|
|Layout 5|P|설정 목록 8, 배치 도구 4·8, 관리 행 12|
|Accessibility 1|P|I/probe/start.tree 장식 아이콘 별도 노출 없음|
|Accessibility 2|P|I/edge10의 타일 번호·화면, 조절점 이름|
|Accessibility 3|P|I/probe/popup.tree expanded, selected.tree 선택, opt-held 눌림|
|Accessibility 4|P|I/s150/reject99.tree 이름과 범위 연결|
|Accessibility 5|P|선택됨·입력 중 및 메뉴 체크|
|Accessibility 6|P|앱 동작 줄이기와 격리 확대 설정 50표본, OS는 Process 4 보류|
|Accessibility 7|P|I/s200/scroll 및 focus/tab11의 키 초점과 고정 바 분리|
|Accessibility 8|P|손잡이 드래그 외 직접 수치 입력과 Enter|
|Accessibility 11|P|I/probe/bad와 s150/reject99 오류·값 보존|

실물 터치, 실제 내레이터와 OS 최대 글자·전역 키, 원어민 검수, r06 독립 호스트 수신과 통계 정확도, 물리 모니터의 복원 경계, 모든 장면의 모든 배율 조합은 미검증이다. 제출 자료의 부분 실행과 Qt 시험을 이 범위의 합격 증거로 사용하지 않았다.
