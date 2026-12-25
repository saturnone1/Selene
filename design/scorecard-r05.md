# Moonlight 151-r05 독립 디자인 재심 · 2026-12-16

**불합격. UI 91/100, UX 88/100, impeccable 34/40, ui-ux-pro-max 26/32(81.25%).** 관측된 S0 0건, S1 0건, S2 3건이다. [고정 기준](rubric.md)의 UI 90과 중대 결함 0은 충족했다. UX 90, 휴리스틱 36, 체크리스트 29개에 미달했다. 별도 UI 환산은 36.4/40이다. 이전 점수를 이월하지 않았다.

## 후보와 시험 구분

[제출 자료 H](../handoff/ui/151-r05/)의 hashes.txt, manifest.csv와 builds/151-r05/Moonlight를 직접 대조했다. 목록 3,139파일 불일치 0건, review-32.csv 32행의 후보 해시도 일치했다. 재빌드 동일성은 미검증이다.

|대상|SHA256|
|---|---|
|manifest.csv|093662C1ACA98F61A441AD8D051BCD2870848D2818FBE2B3B27DA4420F67D8DF|
|moon151.dll|E5762D5D2284905255278BEB713D6B7103C6AAD0CAA8F5E20754C2FC48C15D6B|
|Main.qml|FD58E741BE4A43FD7CF1BD21F6E427A6865CC0ED0F218208319471E31ABF612D|

- [독립 시험 I](captures/after/151-r05/)의 verified.py 및 rtl.py에 151-r05를 전달해 Default.cmd와 Direct.cmd를 사설 데스크톱에서 실행했다. 매번 임시 --profile …/workspace.json, --identity-dir …/identity, 별도 APPDATA를 사용했다. verified-native/의 사진·JSON과 verified.log에서 01↔04 교환 후 기기 추가, QHD·동작 줄이기 변경, 되돌리기, 재시작을 확인했다. 양쪽 모두 layout만 복원했고 후속 변경은 유지됐다.
- I/probe.py, focus.py, edge.py, search.py, motion.py는 후보 Shell.qml·Main.qml·DLL과 ui/main.py 및 workspace.py 사본을 쓴 별도 QtTest 시험이다. 격리 프로필과 소프트웨어 렌더링을 사용했다. 960×640 및 1280×840, 960 창의 125/150/200% 배율과 프로세스 글꼴 36px 확대를 구별했다. 운영체제 설정은 그대로 유지했다.
- H의 두 런처 녹화·trace·pointer는 구현팀 수집 자료다. I/check.py와 check.log는 그 자료를 독립적으로 디코딩·대조한 기록이다. ui-coverage.csv 열람 시점 234행 중 90행은 부분 관측, 144행은 런처 미검증이다. r05 독립 기능 QA 합격 수로 사용하지 않았다. 파일명에서 png 및 H의 Default-/Direct- 접두사는 문맥에 따라 생략했다.

## r04 S2 다섯 장면의 새 관측

|장면|판정과 근거|
|---|---|
|확대 시 좌우 이동|검사 범위 해소. I/focus.log의 960 창, 36px, Tab 12회에서 행 x=18, 폭 825, 높이 234, 아래 끝 최대 622다. I/focus/tab0·tab5·tab11에서 이름과 값이 함께 보인다. I/probe/appfont36은 밝은 1280 창이다. H/tree-focus-960 및 1280 각 25개(초기+정·역 12회)의 초점 버튼 중 창 밖 0개를 재집계했다.|
|비율 오류와 접근 이름|해소. I/s125·s150·s200/reject99.tree에서 ‘앞 화면 비율 (%) · 01 ↔ 02’ 대화상자와 ‘10에서 90 사이의 숫자를 입력하세요.’가 필드에 연결된다. 99 선택 보존 후 45 Enter로 닫힌다. H/tree-ratio-valid-10·45·90에서 첫 두 타일 폭은 33/395, 191/237, 395/33이다.|
|설정 스크롤바 10|해소. I/s150/scroll.tree에서 44×464. I/motion/drag894와 drag933에서 모두 목록이 이동하고 팝업은 열리지 않았다. x=886 클릭은 adjacent.tree에서 화면 맞춤 선택을 열었다. 다른 타일의 44 미달은 아래 별도 결함이다.|
|검색 근거 미표시|제출 장면 해소. 양 H/search-title은 Delta 검색 시 Alpha 한 건과 ‘앱 일치 · Delta App’을 함께 표시한다. I/s150/search는 주소 일부 studio 일치 한 건이다. r03 QA-018의 StudioTool 데이터 자체는 재현하지 않았다.|
|AV1 오류 가독성|제출 장면 해소. 양 H/av1-failed에서 C에 한글 한 문장, 03 자동 코덱 재시도와 상세가 분리된다. av1-recovered는 구현팀 복구 증거다. r03 QA-052/075와 같은 독립 엔진 시험은 미검증이다.|

## 잔존 S2와 수정 순서

1. **9면 극단 비율에서 폭 33인 교환 버튼.** H의 버튼·필드·목록 1,995건을 재집계했다. 이름 누락은 0, 44 미만은 3이다. tree-grip-45는 45를 적용하기 직전의 10% 상태이므로 서로 다른 배치는 두 가지다. I/edge10.log와 edge90.log에서 편집 종료 후 33×118 타일을 마우스로 누르면 sourceId가 각각 A, pane1로 바뀐다. 일반 배치에서 실제 조작 가능한 목표다. I/edge90/split에서는 49×154로 넓어져도 상태 글자가 잘린다. 지도 셀 폭에 44와 간격을 확보하고 공간이 모자라면 전체 지도에 스크롤을 둔다. 좁은 칸은 번호만 표시하고 전체 이름을 목록과 접근 이름에 유지한다.
2. **비율 편집 중 선택과 교환이 섞인다.** I/edge90/edit-mouse의 마우스 클릭은 무시됐다. 같은 상태에서 Qt 접근 트리는 disabled=0 및 Press를 노출했다. actionInterface().doAction('Press')로 chosen이 A→pane1, sourceId가 공백→pane1로 바뀌었다. I/edge10/list에서는 우측 02 클릭으로 원본 A와 대상 pane1의 교환 미리보기가 생겼다. 편집 종료 시 초안은 지워졌으며 원격 입력 또는 실제 교환 확정은 관측되지 않았다. 편집 중 타일과 매핑 행의 clicked·키·Accessible.onPressAction에 동일한 가드를 두고 접근 상태를 동기화한다. 44×44 조절점은 비율 전용이고 편집 종료 시 사라진다. 우측 목록은 230×62이며 960 창에서 09행 y=748로 스크롤이 필요하고 분할 화면에 없다. 두 요소 모두 같은 선택·입력 동작의 상시 대안이 아니다.
3. **RTL 설정의 읽기 방향과 번역 혼용.** I/verified-native/Default-he-settings와 Direct-ckb-settings에서 내비게이션과 카테고리는 오른쪽, 값은 왼쪽으로 이동한다. 현지어 제목 아래 영어 설명은 반대쪽에서 시작하고 Search settings, Common, Pane 01이 남는다. Default-he와 Direct-ckb 하단에는 긴 이름이 가운데 생략된다. rtl.log에서 프로필은 양쪽 모두 불변이다. 설명을 제목과 같은 시작선에 맞추고 대체 문자열을 번역하며 숫자·주소의 방향만 고정한다. H/양 locale-en-settings 및 locale-en에는 영문 UI가 보인다. Alpha 이름은 시험 데이터다. [r03 독립 QA](../qa/phase2c-151-r03-report.md)의 언어 반복 시험은 r05에서 별도로 확인해야 한다.

## 전환·통계와 입력 대상

I/check.py로 H와 [r04 비교 재실행](../handoff/ui/151-r05-compare-r04/)의 live.mp4 네 개를 96×64 회색조로 프레임마다 디코딩했다. 평균 밝기 3/255 미만을 검은 프레임으로 세고 recorder.csv의 minimized와 대조했다. 인덱스는 0부터다.

|자료|전체|검은 프레임|최소화|직전→직후 평균 밝기|
|---|---:|---|---|---|
|r04 비교 Default|77|63~65|62~65|154.8→152.8|
|r04 비교 Direct|77|63~65|62~65|153.8→152.5|
|r05 Default|79|64~67|64~67|153.8→153.1|
|r05 Direct|78|63~66|63~66|153.1→152.5|

일반 창에서 검은 표본은 0개다. I/supplement.log에서 검은 구간의 trace.jsonl.render 시각을 집계해 Qt 교체 23회·25회를 확인했다. transitions.csv와 일치한다. 최소화 구간을 일반 전환 결함으로 감점하지 않았다. 최초 r04 영상의 원인, 물리 모니터 출력, 캡처 사이 프레임은 확정할 수 없다.

- 양 H/switch-A → switch-0-B → switch-1-A → switch-2-B에서 제목·영상 문자·선택 썸네일이 일치한다. 통계는 B에서 보이고 A에서 사라진다. switch-cleared에서 B는 연결 대기와 빈 썸네일로 바뀌며 통계가 사라진다. switch-restored에서 B와 통계가 복귀한다. switch.log 양쪽 종료값은 0이다.
- 양 H/split-active의 B 좌상단 어두운 배경에 640×360, 목표 30 FPS, 디코딩 FPS, 프레임·복구 요청·세대가 두 줄로 분리된다. 13px로 읽을 수 있으나 밝은 영상 일부를 덮는다. 9면·긴 수치에서의 통계 잘림과 수치 정확도는 미검증이다. 좁은 칸에서는 목표와 디코딩만 우선 표시하고 나머지는 펼치도록 권한다.
- H/split-active에서 입력 띠는 B만, 선택 테두리와 문구는 C에 있다. 하단 C 연결 해제·재연결·입력 전환과 B 입력 해제가 구분된다. 양 trace.jsonl에서 C/B → C/공백, releasing B → 공백, 세션 4→3→4를 확인했다. settings-release·esc-release와 대조했다. 양 pointer.json에는 B만 512·513·514가 있다. r05 독립 호스트별 키·버튼 수신과 해제 지연은 미검증이다.

## 점수 근거

[승인 QML](captures/before/run/previews/)의 split-active, devices, layout, settings와 위 장면을 비교했다.

|UI|/20|관측|
|---|---:|---|
|시각 위계|19|B의 입력 띠와 C 선택을 유지하고 배치 도구를 접었다. 통계가 영상과 일부 경쟁한다.|
|그리드·여백|17|I/probe/light-layout의 우측 선택 강조, 거터 24→32는 안정적이다. 극단 비율과 하단 이름 밀도에 마찰이 있다.|
|한글·아이콘·곡선|18|I/s125~200의 윤곽과 한글은 선명하다. RTL 설명 정렬과 작은 칸 상태가 약하다.|
|색·상태·일관성|19|I/probe/light-popup과 popup이 각 테마를 따르고 선택 체크가 남는다. 극단 폭에서 상태 문구가 일부 사라진다.|
|모션·전환|18|일반 전환 검은 표본 0, I/motion/early·middle·settled와 저동작 안정. 연속 표시 지연은 미검증이다.|

|UX|/20|관측|
|---|---:|---|
|탐색·학습|18|첫 주소·LAN 병렬과 앱 일치 사유가 분명하다. RTL 범위 명칭 혼용이 남는다.|
|조작 효율|17|저장 직후 다음 선택과 비율 직접 입력은 빠르다. 작은 칸에서 목록 이동이 추가된다.|
|입력 안전·상태 인지|19|양 모드 입력·선택 및 연결 수 일치. 비율 편집 중 초안이 생길 수 있다.|
|오류 예방·복구|18|양 CMD 되돌리기 보존, 99 오류 보존과 교정, AV1 복구 단서 확인. 편집 중 잘못 생성된 초안은 종료 시 사라진다.|
|접근성·키보드|16|확대와 키 복귀가 개선됐으나 접근 액션이 편집 상태를 우회하고 타일 폭이 작다.|

|impeccable 휴리스틱|/4|근거|
|---|---:|---|
|시스템 상태 가시성|4|B/C, 연결 수, 세대 통계|
|현실과 대응|3|앱 일치 사유, RTL 영어 혼용|
|통제와 자유|4|양 CMD 되돌리기·재시작 및 팝업 복귀|
|일관성과 표준|3|타일 마우스와 접근 액션 차이|
|오류 예방|3|비율 검증, 편집 중 교환 초안|
|기억 부담 완화|4|번호·검색 일치·하단 대상 표시|
|유연성과 효율|3|입력 대안과 작은 타일|
|간결성과 미학|3|배치 도구 축약, 극단 비율 잘림|
|오류 인지와 복구|4|비율 인라인 오류와 AV1 재시도|
|도움말과 문서|3|설정 설명과 범위, 번역 누락|

## ui-ux-pro-max 고정 분모

[원문 순번](../handoff/ui/151-r05/review-32.csv)을 유지했다. P 26, F 4, U 2다. U는 분모에 포함한다.

|영역·순번|판정|관측|
|---|---|---|
|Process 1|P|focus disabled touch target 관련 UX 검색|
|Process 2|P|quick-reference §1~3 접근·조작·전환 검토|
|Process 4|U|앱 18px·36px 프로세스 확인, 실제 OS 최대 글자 미검증|
|Process 5|P|I/check.log 어두운 패널 별도 샘플|
|Process 6|F|I/edge10·90의 33×118 조작 영역|
|Visual Quality 1|P|start·settings SVG, 이모지 없음|
|Visual Quality 2|P|내비게이션과 설정 아이콘 계열 일치|
|Visual Quality 4|P|I/check.log의 누름 변화가 선택지 사각형 내부|
|Visual Quality 5|P|양 설정과 메뉴의 panel·outline·accent 공통 색|
|Interaction 1|P|I/focus/opt-held.tree pressed, probe/row-press·tile-press|
|Interaction 2|F|레일·손잡이는 44, 일반 편집 타일은 33|
|Interaction 3|P|I/probe.log 140→0ms, motion0과 motion200 동일|
|Interaction 4|F|편집 중 마우스 비활성 타일의 Press 성공|
|Interaction 5|U|Qt 표본 이름 누락 0, 실제 내레이터 순서 미검증|
|Interaction 6|F|비율 편집 중 우측 행 클릭으로 교환 대상 변경, I/edge10/list|
|Light/Dark Mode 1|P|I/check.log 주 글자 #161b17/흰색 및 #f4f6f8/#242729 모두 4.5 이상|
|Light/Dark Mode 2|P|#48544d/흰색 7.92, #afb5bc/#242729 7.27 대 1|
|Light/Dark Mode 3|P|#536159/흰색 6.52, #828b91/#242729 4.33 대 1|
|Light/Dark Mode 4|P|팝업 뒤 패널 #939394 및 #262729, 전경 흰색·#303436|
|Layout 1|P|양 split-active 960 하단과 1280 상단 노출|
|Layout 2|P|I/s150/scroll의 하단 행과 알림 분리|
|Layout 4|P|I/probe.log 거터 24·32|
|Layout 5|P|일반 설정 목록 8, 도구 4·8, 외곽 24·32|
|Accessibility 1|P|I/probe/start.tree 장식 아이콘 별도 노출 없음|
|Accessibility 2|P|I/focus/grips.tree 칸·화면·조절점 이름|
|Accessibility 3|P|I/probe/popup.tree expanded, selected.tree 선택, opt-held 눌림|
|Accessibility 4|P|I/s150/reject99.tree 필드명·범위·두 칸 번호|
|Accessibility 5|P|양 split-active 선택됨·입력 중, 양 테마 체크|
|Accessibility 6|P|앱 저동작 및 프로세스 36px 설정 50표본 경계 확인. OS는 Process 4에 보류|
|Accessibility 7|P|Tab 후 I/focus/tab11 및 s200/scroll의 포커스 노출|
|Accessibility 8|P|조절점 외 직접 수치 입력 10·45·90|
|Accessibility 11|P|I/probe/bad와 s125/reject99 입력 보존, 오류 연결, 수정 성공|

실물 터치, 내레이터, Win·Alt+Tab, OS 전역 확대, 실제 호스트별 독립 QA, 모든 화면·배율 조합, 장시간 화면 전환은 미검증이다. 동일 기능의 r03 실패 또는 r04 통과를 r05 판정에 전용하지 않았다.
