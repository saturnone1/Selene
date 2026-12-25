# Moonlight 151-r07 독립 디자인 재심 · 2026-12-16

> **후속 출고 보류**. [앱 교체 추가 시험](scorecard-r07-switch.md)에서 S1 1건이 확인됐다. 아래는 추가 시험 전의 점수와 관측 범위다.

**고정 디자인 기준 합격. UI 94/100, UX 91/100, impeccable 37/40, ui-ux-pro-max 30/32(93.75%).** 관측된 S0 0건, S1 0건, S2 1건이다. [고정 기준](rubric.md)은 각각 90, 90, 36, 29개 이상과 중대 결함 0건이다. 별도 시각 환산은 37.6/40이다. r07의 증거로 각 지표를 새로 산정했다. 실제 OS 최대 글자와 내레이터 순서는 U로 두고 분모에 포함했다. 이 판정으로 제품 출고나 기능 QA를 승인하지 않는다.

**핵심 결과**. 히브리어와 소라니에서 F4 도움말을 가리던 스크롤 레일이 분리됐다. 두 CMD의 RTL 8개 조합에서 도움말 좌단·중앙·우단 24회가 모두 열렸다. 입력란 3개에 서로 다른 값을 넣고 레일을 왕복해도 값이 유지됐다. 남은 S2는 Direct F4의 위치별 동작을 도움말과 명령 검색이 다르게 안내하는 문제다.

## 후보 및 증거 구분

대상은 builds/151-r07/Moonlight의 Default.cmd와 Direct.cmd다. [제출 자료 H](../handoff/ui/151-r07/)의 manifest.csv에서 3,139개 파일을 직접 대조해 불일치 0건을 확인했다. [review-32.csv](../handoff/ui/151-r07/review-32.csv) 32행의 manifest도 모두 일치했다.

|파일|SHA256|
|---|---|
|manifest.csv|4AD873640E2971AD834BDCEEB841F54877BA04319D82FCF87CCC60ADC014E354|
|Main.qml|5C0A7C75FDCF4EC78F9830E86B211C4DE8C7F2071D9CFC09F48DDC37925D1AC4|
|moon151.dll|E5762D5D2284905255278BEB713D6B7103C6AAD0CAA8F5E20754C2FC48C15D6B|

- [독립 관측 I](captures/after/151-r07/)의 native.py, fields.py, alias.py, route.py, verified.py에 151-r07을 전달했다. 사설 데스크톱에서 각 CMD에 임시 --profile …/workspace.json과 --identity-dir …/identity를 지정하고 앱 데이터도 분리했다. N은 [실행 캡처](captures/after/151-r07/verified-native/)를 가리킨다. N의 표기는 런처-언어-너비-장면.png이며 일부 파일은 너비를 생략한다.
- I/isolated-rail.py와 edge.py, cached.py, probe.py, motion.py, search.py, focus.py는 후보 Shell.qml·Main.qml·엔진과 ui/main.py 및 workspace.py 사본을 사용한 격리 QtTest다. 처음 오프스크린 환경에서 RTL 대체 글꼴로 폭이 달라졌고 연속 크기 변경 시 스크롤 위치가 남았다. 최종 경계 측정에는 프로세스에 Arial을 등록하고 각 크기별로 새로 실행한 I/{default,direct}-{he,ckb}-{960,1280}.log만 사용했다. 초기 rail.py와 너비 없는 탐색 로그는 채점에서 제외했다.
- H/[README](../handoff/ui/151-r07/README.md), [rail-comparison.csv](../handoff/ui/151-r07/rail-comparison.csv), 두 live.mp4와 pointer·trace는 구현팀 수집 자료다. I/check.py와 [check.log](captures/after/151-r07/check.log)는 제출 사진·영상·트리와 독립 조작 결과를 재집계한 기록이다.

## F4 관리 화면 실측

첫 화면에서 F4 → 도움말 좌단·중앙·우단 클릭 → 매회 Esc → 별도 실행에서 원격 파일명·로컬 경로·텍스트에 abc0·abc1·abc2 입력 → 레일 y=110→230→80. 각 셀은 두 런처에서 동일했다. 좌표는 클라이언트의 논리 픽셀이다.

|언어·크기|도움말 유효 영역|y=100 실제 클릭 x|레일 x|두 런처 합계|
|---|---|---|---|---:|
|he 960×640|52×44|76, 102, 127|24~67|6/6|
|he 1280×840|64×44|84, 116, 147|32~75|6/6|
|ckb 960×640|62×44|76, 107, 137|24~67|6/6|
|ckb 1280×840|74×44|84, 121, 157|32~75|6/6|

- N/*-manage, *-help0/1/2에서 팝업을 확인했다. QtTest에서 수평·수직 중심선의 모든 정수 좌표와 양쪽 바깥 1픽셀까지 888회 검사했다. 예상과 다른 마우스 수신 객체는 0건이다. 버튼 높이는 y=78~121이고 레일과 간격은 8이다. 제출 측 36회는 영어 12회를 포함한다. 독립 CMD 확인은 RTL 24회에 한정한다.
- 양쪽 레일 끝에서 드래그하면 관리 콘텐츠만 이동했다. 960 창에서 최대 이동량은 Default 265, Direct 205이고 1280에서는 각각 65, 5다. Direct 1280의 짧은 이동은 콘텐츠 높이 745와 가시 높이 740의 차이다. N/*-text0/1/2 → *-down → *-back에서 도움말이 열리지 않았다. [fields-check.log](captures/after/151-r07/fields-check.log)에서 레일은 8건 모두 이동하고 복귀 후 세 입력란을 포함한 영역은 8건 모두 RGB 차이가 없었다. native.log와 fields.log의 프로필 바이트도 모든 조합에서 유지됐다.

## 언어와 단축키

- N/*-devices, *-add, *-manage, *-help0, *-f10에서 기기 검색, PC 등록, 파일 전송, 관리, 도움말과 F10 안내를 확인했다. he·ckb의 이전 영어 작업 설명이 해당 장면에서 현지어로 보인다. N/*-add와 *-devices에서 192.0.2.45:47989 순서는 그대로다. H/locales.csv에서 두 언어 모두 337개 키가 매핑됐다. 동적 응답과 원어민 번역 품질은 미검증이다.
- F2에서 히브리어·소라니·숫자 73·한국어를 섞은 별칭을 저장했다. I/alias.log와 N/*-alias-edit·restart에서 두 언어 × 두 CMD 모두 저장 직후와 재시작 후 원문과 주소가 일치했다. 구현팀의 숫자 82 시험과 분리해 확인했다.
- [독립 기능 QA 보고서](../qa/phase2d-151-r05-report.md)의 QA-065 실패는 **r05**에 해당한다. r07의 N/Direct-*-homeF10 및 *-f10은 명령 검색, Default는 설정을 열었다. Direct의 N/*-listF4에서 기기 검색으로 초점이 이동하고 *-filter에서 Alph가 입력돼 한 건이 남았다. 첫 화면 F4는 두 런처 모두 관리 화면으로 진입했다. 따라서 r05의 Direct F10 실패는 이 장면에서 재현되지 않았고 F4 검색은 기기 목록에 한정됐다. 나머지 r05 기능 QA 결과는 r07 점수에 쓰지 않았다.
- 아랍어 코드 ar를 지정한 별도 격리 프로필은 양쪽 모두 영어 LTR로 표시됐다. N/*-ar-home, *-ar-homeF10, *-ar-listF4와 I/route.log를 확인했다. ar는 H/locales.csv에 없으며 Main.qml의 resolveLocale은 미지원 언어를 en으로 돌린다. 아랍어 지원 또는 OS 자동 언어 선택의 검증 근거로 쓰지 않았다.

### S2 한 건 · Direct F4 안내 불일치

N/Direct-he-960-help0에는 F4 관리, N/Direct-he-960-f10에는 F4 PC 검색이 표시된다. ckb도 같다. 첫 화면에서 F4로 검색하려는 사용자는 관리 화면으로 이동한다. 기기 목록에서 F4 또는 F10의 PC 검색을 이용할 수 있어 S2로 분류했다. Main.qml에서 도움말과 명령 항목에 같은 조건을 적용해 ‘기기 목록에서 F4 검색, 다른 화면에서 F4 관리’를 표시한다. 기존 Direct와의 단축키 호환 여부는 기능 QA에서 별도로 판정한다.

## 고정 장면 재심

|장면|r07 근거와 관측|
|---|---|
|01·05·06·11|I/probe/start의 사진·주소·LAN 동선, bad.tree의 잘못된 값과 오류 설명, valid 전환을 확인했다. I/s150/search에서 studio 한 건, H/Direct-search-title에서 Delta App 일치 사유를 확인했다.|
|02·03·08·09|I/probe/popup에서 expanded와 대화상자 이름을 확인했다. returned는 해상도 행으로 복귀한다. I/motion/drag894·933에서는 설정만 스크롤되고 x=886은 adjacent에서 화면 맞춤 선택을 연다. I/s125·150·200/scroll에서 11회 Tab 후 통계 행이 보인다.|
|07·10·13|N/양 layout-before → draft → applied → later-host → QHD → reduce → undo → restart. verified.log와 before/after/restart JSON에서 layout만 복원되고 추가 등록, 2560×1440 및 동작 줄이기는 재시작 뒤에도 유지됐다. I/s150/reject99.tree에서 두 칸 이름과 오류가 필드에 연결되고 45로 교정됐다.|
|9면 극단값|I/edge10·90, cache10·90에서 편집 중 타일·목록은 Tab에서 제외되고 보관된 Press가 상태를 바꾸지 않았다. 종료 후 창 2개·비율 2개·모드 2개에서 지도와 목록의 클릭 5점·Enter·Space·Press 128/128이 같은 대상을 골랐다. 좁은 타일은 44×118 또는 53×185다.|
|04·12·13|양 H/split-active에서 B의 라임 입력 띠와 C의 선택 표시, 하단 C 연결 해제·재연결·전환 및 B 입력 해제가 구분된다. H/three와 four-return에서 4→3→4가 보인다. 양 trace에서도 C 선택/B 입력 → 입력 공백과 세션 수가 일치했다. pointer.json의 512·513·514는 B에만 있다. 네 Sunshine 실세션은 제출 자료 관측이며 독립 호스트 수신은 미검증이다.|
|전환과 확대|H/Default-live.mp4 및 Direct-live.mp4를 각각 80프레임씩 96×64 회색조로 디코딩했다. 평균 밝기 3/255 미만은 Default 65~67, Direct 65~68번으로 모두 최소화 중이었다. Qt 교체는 해당 구간 각각 21·27회였다. 일반 창의 검은 표본은 없었다. I/probe/motion0과 motion200의 저동작 픽셀 차이는 0이다. I/focus/tab11과 H/tree-focus 두 크기 50건에서 프로세스 36px 확대 시 초점 버튼이 창 안에 남았다.|

## 항목별 점수

[승인 QML](captures/before/run/previews/)의 B 스튜디오, A 기기 행, C 배치 지도와 목록을 기준으로 비교했다.

|UI|/20|근거|
|---|---:|---|
|시각 위계|19|밝은 영상에서도 B 입력과 C 선택이 즉시 분리된다. 통계가 영상 일부를 차지한다.|
|그리드·여백|19|F4 레일 44와 간격 8이 실제로 확보됐다. 9면의 긴 목록은 스크롤이 필요하다.|
|한글·아이콘·곡선|18|125~200%에서 윤곽이 선명하다. 통계와 좁은 칸 번호는 작은 활자에 의존한다.|
|색·상태·일관성|19|밝은 메뉴와 어두운 메뉴의 체크·강조 대비가 충분하다. 밝은 화면에서도 영상 영역은 짙게 유지된다.|
|모션·전환|19|입력 해제·복귀 및 저동작 표본이 안정적이다. 캡처 사이 프레임의 지연은 미검증이다.|

|UX|/20|근거|
|---|---:|---|
|탐색·학습|18|현지어 검색과 등록, 일치 사유는 명확하다. Direct F4의 문맥 설명이 빠졌다.|
|조작 효율|18|관리 버튼과 레일이 분리되고 목록과 지도 조작이 같다. 첫 화면에서 검색하려면 동선 선택이 필요하다.|
|입력 안전·상태 인지|19|편집 중 접근 동작 차단 및 C/B 분리. 실호스트 재검증 범위는 제한적이다.|
|오류 예방·복구|18|주소·비율 입력 교정과 후속 변경 보존 확인. 실제 연결 오류 유형 전체는 미검증이다.|
|접근성·키보드|18|확대, Tab, 접근 Press 및 실제 포인터 경계를 확인했다. OS·보조기술 한계가 남는다.|

|impeccable 휴리스틱|/4|근거|
|---|---:|---|
|시스템 상태 가시성|4|두 모드 연결 수와 선택·입력 대상|
|현실과 대응|4|현지어 관리·기기 작업, 주소와 별칭 원문 보존|
|통제와 자유|4|팝업 복귀와 양 CMD 되돌리기|
|일관성과 표준|3|Direct F4의 상충하는 표시|
|오류 예방|4|비율 편집 중 교환 차단, 입력 검증|
|기억 부담 완화|4|일치 앱과 칸 번호, 하단 대상 명시|
|유연성과 효율|3|포인터·키 동등성, F4 검색 범위 제한|
|간결성과 미학|4|F4 겹침 제거와 배치 도구 정리|
|오류 진단과 복구|4|주소·비율 오류 유지와 수정, 저장 후 복원|
|도움말과 문서|3|도움말 접근과 현지화 확인, F4 조건 누락|

## ui-ux-pro-max 고정 32항목

P 30, F 0, U 2. 미검증 두 건을 분모에 포함했다. 논리 크기와 포인터 시험은 데스크톱 기준이며 물리 터치 결과로 간주하지 않았다.

|영역·원문 순번|판정|근거|
|---|---|---|
|Process 1|P|RTL scrolling target spacing 관련 UX 검색|
|Process 2|P|quick-reference §1~3 접근·조작·전환 검토|
|Process 4|U|앱 18px, 프로세스 36px 및 동작 줄이기 확인. OS 최대 글자 미검증|
|Process 5|P|I/check.log 어두운 패널 별도 측정|
|Process 6|P|H 트리 표본 2,554건 중 44 미만 0건. 독립 F4 실효 폭 및 안전 영역 확인|
|Visual Quality 1|P|시작과 설정의 SVG 아이콘|
|Visual Quality 2|P|내비게이션과 검색 아이콘의 선형 스타일|
|Visual Quality 4|P|I/check.log 누름 변화는 선택지 296×46 안에 한정|
|Visual Quality 5|P|두 테마의 공통 panel·accent·outline 역할|
|Interaction 1|P|I/focus/opt-held.tree pressed 및 probe/row-press·tile-press|
|Interaction 2|P|F4 최소 52×44, 지도 최소 44×118, 레일 폭 44|
|Interaction 3|P|I/probe.log의 공통 140→0ms|
|Interaction 4|P|편집 중 접근 참조 무효와 빈 주소 등록 disabled|
|Interaction 5|U|Qt 표본 이름 누락 0건. 실제 내레이터 순서 미검증|
|Interaction 6|P|F4의 레일 왕복과 3개 입력란, 도움말이 독립 동작|
|Light/Dark Mode 1|P|#161b17/흰색과 #f4f6f8/#242729 모두 4.5 이상|
|Light/Dark Mode 2|P|#48544d/흰색 7.92, #afb5bc/#242729 7.27 대 1|
|Light/Dark Mode 3|P|#536159/흰색 6.52, #828b91/#242729 4.33 대 1|
|Light/Dark Mode 4|P|팝업 뒤 패널 #939394 및 #262729, 전경 흰색·#303436|
|Layout 1|P|960·1280 관리 화면과 split-active의 상하단 노출|
|Layout 2|P|F4 내용 시작 x=76·84, 레일과 간격 8 확보|
|Layout 4|P|외곽 여백 24→32|
|Layout 5|P|도구 4·8, 관리 행 12, 레일 간격 8|
|Accessibility 1|P|I/probe/start.tree 장식 아이콘 별도 노출 없음|
|Accessibility 2|P|타일·조절점·입력 지우기 이름 존재|
|Accessibility 3|P|해상도 expanded, 타일 selected, 선택지 pressed 및 편집 중 제외|
|Accessibility 4|P|I/s150/reject99.tree 필드명과 유효 범위 연결|
|Accessibility 5|P|선택됨·입력 중 문자와 메뉴 체크 병기|
|Accessibility 6|P|앱 저동작 및 프로세스 확대에서 설정 50표본 경계 확인|
|Accessibility 7|P|I/s200/scroll과 focus/tab11의 키 초점이 고정 바 아래 가려지지 않음|
|Accessibility 8|P|비율 조절점 외에 숫자 직접 입력·Enter|
|Accessibility 11|P|I/probe/bad와 s150/reject99에서 입력 및 오류 유지 후 수정|

**미검증**. 실제 OS 전역 최대 글자와 자동 언어 선택, 내레이터 발화, 물리 터치, 원어민 교정, 모든 동적 번역, r07 독립 호스트별 수신 및 통계 정확도, 물리 모니터 출력과 전 기능 QA는 보류한다. 기존 실행 파일, 후보, 원본 및 사용자 프로필에는 변경을 가하지 않았다.

