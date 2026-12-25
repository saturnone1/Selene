# Moonlight 151-r04 독립 디자인 재심 · 2026-12-16

**불합격. UI 86/100, UX 83/100, impeccable 31/40, ui-ux-pro-max 25/32(78.125%).** 관측한 중대 결함 0건(S0 0, S1 0), S2 5건. 미검증 영역의 무결성을 보증하지 않는다. [고정 기준](rubric.md)의 합격선은 90, 90, 36, 29개 및 중대 0건이다. 별도 UI 환산은 34.4/40이다. 모든 점수는 이번 후보 관측으로 새로 산정했다.

## 범위와 출처

- builds/151-r04/Moonlight. [제출 폴더](../handoff/ui/151-r04/)를 H, [독립 관측](captures/after/151-r04/)을 I로 표기한다. 이미지 확장자는 png다. H/hashes.txt와 독립 Get-FileHash 결과가 일치했다. manifest.csv SHA256 398EE6C3E72F094425BD06B396C3E172812160420E498FA3BCF854B54FEEBA78, moon151.dll F490BF9405B2C78A7B6C98D282AA2F95B898595BFA8713C273960B1900DF4C72, Main.qml 65BC172120A5DD4D30C34433B20E9B4CB6599BE06147A2ECDA339CB7BF1DF034. 목록 3,179건도 직접 대조해 불일치 0건이다. 재빌드 바이트 동일성은 미검증이다.
- I/verified.py 151-r04로 사설 데스크톱에서 Default.cmd, Direct.cmd 각각 임시 --profile …/workspace.json 및 --identity-dir …/identity, 별도 앱 데이터로 실행했다. I/verified.log와 verified-native/에 전후 자료가 있다. I/probe.py, focus.py, search.py, ratio.py는 격리 QtTest로 패키지 Shell.qml·Main.qml·엔진과 ui/main.py 사본을 사용했다. 이쪽은 패키지 EXE 경유 시험과 구별한다. 960×640 기본, 1280×840 확대 창, QT_SCALE_FACTOR 1.25/1.5/2는 search.py로 960 창을 반복했다. 36px는 프로세스 글꼴만 변경했다.
- H/README.md 및 ui-coverage.csv 집계는 런처별 117행 중 부분 실행 40, 미검증 77이다. 전체 234행 중 80행은 일부 관측, 154행은 미검증이며 어느 쪽도 독립 기능 QA 합격으로 계산하지 않았다. 양 모드 runtime.txt와 cli-modules.txt에서 후보 루트의 libssl-3-x64.dll, libcrypto-3-x64.dll 경로를 확인했다. 이하 H의 모드 파일은 Default-와 Direct- 접두사를 쓴다.
- H의 두 live.mp4를 1초 간격으로 표본화했다(I/Default-m.jpg, Direct-m.jpg). split-active에서 라임 입력 띠는 B만, C에 테두리와 선택됨이 보인다. 하단 편집실 C 연결 해제·재연결, 라임 C 입력 전환, B 입력 해제가 분리된다. 양 trace.jsonl의 selected/active는 C/B → C/공백, releasing B → 공백이다. settings-release, esc-release와 일치한다. three에서 3대, four-return에서 4대가 되며 마지막 trace의 B는 세대 5로 준비됐다. 두 pointer.json은 B만 512·513·514를 기록했고 A/C/D는 비었다. 이는 구현팀 시험에서 수집한 포인터 자료다. r04 독립 QA 호스트별 키·클릭 수신, 해제 완료 시점과 송신 수는 미검증이다. r02 QA 결과는 쓰지 않았다.

## 항목별 점수

|UI|/20|근거|
|---|---:|---|
|시각 위계|18|H/split-active의 대상 구분은 승인 B에 가깝다. H/Default-layout-1280의 상단 도구가 지도와 경쟁한다.|
|그리드·여백|16|I/probe/light-layout, wide에서 외곽 24→32. I/focus/grips에서는 9면 목록 끝이 접히며 확대 설정 행은 좌우로 흔들린다.|
|한글·아이콘·곡선|18|I/s125·s150·s200/scroll의 글자와 윤곽이 선명하다. H/Default-av1-failed 영문 진단은 좁은 칸에서 단어 중간이 끊긴다.|
|색·상태·일관성|19|I/measured.txt의 양 테마 대비와 실제 밝은 영상의 불투명 상태 띠가 강점이다. 밝은 설정 위 팝업은 갑자기 어두워진다.|
|모션·전환|15|I/probe-run.log의 140→0ms, motion0/200 차이 0. 두 녹화의 전환 중 검은 구간과 확대 Tab 점프 때문에 연속성 입증이 부족하다.|
|UX|/20|근거|
|탐색·학습|17|I/probe/start에서 주소와 LAN을 함께 찾는다. H/Default-search-title은 Delta 검색에 Alpha가 나온 이유를 보여주지 않는다.|
|조작 효율|16|I/s150/immediate에서 저장 직후 다음 메뉴가 열린다. 확대 시 값 확인에 가로 이동이 필요하다.|
|입력 안전·상태 인지|19|H 양 모드 split-active·pointer·trace의 대상이 일치한다. 독립 호스트 검증 범위는 위와 같다.|
|오류 예방·복구|16|I/verified-native에서 되돌리기 전후 layout만 변경, 추가 등록·QHD·저동작과 재시작 일치. I/ratio/reject99에는 실패 원인이 없다.|
|접근성·키보드|15|I/s200/scroll의 11회 Tab 후 y=550, 높이 68. I/focus.log의 확대 행과 이름 없는 비율 대화상자가 방해한다.|

## impeccable critique

|휴리스틱|/4|장면 근거|
|---|---:|---|
|시스템 상태 가시성|4|split-active, three, four-return의 대상과 수|
|현실과의 대응|3|search-title의 앱과 호스트 관계 누락|
|사용자 통제와 자유|4|양 CMD undo·restart, popup Esc 복귀|
|일관성과 표준|3|해상도와 비율 팝업의 이름·입력 규칙 차이|
|오류 예방|3|빈 주소 비활성, 99에도 적용 활성|
|기억 부담 완화|3|하단 대상 명시, 확대 시 이름·값 분리|
|유연성과 효율|3|비율 직접 입력, 확대 Tab 좌우 도약|
|미학과 간결성|3|B의 상태 띠 유지, 배치 도구 밀집|
|오류 인지·진단·복구|2|주소 오류는 보존되나 비율 무응답, AV1 원문 노출|
|도움말과 문서|3|설정 설명과 범위 표시, 비율 범위는 입력 즉시 사라짐|

## ui-ux-pro-max 고정 32항목

[제출 원문과 순번](../handoff/ui/151-r04/review-32.csv) 32행의 manifest가 위 해시와 일치한다. P 25, F 5, U 2. U도 분모에 포함한다. P는 아래 시험 범위 안에서만 유효하다.

|영역·원순번|판정|독립 대조 근거|
|---|---|---|
|Process 1|P|UX 검색 keyboard focus modal로 초점 검사 한정|
|Process 2|P|quick-reference §1–3 대비·입력·전환 재검토|
|Process 4|U|I/probe/reduced와 앱 18px 확인, OS 최대 글자 미검증|
|Process 5|P|I/measured.txt 어두운 패널 별도 계산|
|Process 6|F|I/s125.log의 interactive 스크롤바 폭 10|
|Visual Quality 1|P|start·settings의 SVG 아이콘, 이모지 없음|
|Visual Quality 2|P|상단과 기기 아이콘 선형 스타일 일치|
|Visual Quality 4|P|I/focus/menu와 opt-held의 목록 위치 고정|
|Visual Quality 5|P|Main.qml의 panel·accent·menuSurface·pressedFill 공통 사용|
|Interaction 1|P|I/focus/opt-held.tree pressed, hover 대비 밝기 변경 13,512픽셀. 행과 타일은 I/probe/*-press|
|Interaction 2|F|I/focus/grips의 조절점 8개는 44². I/s200.log의 조작 가능한 스크롤바는 10×464|
|Interaction 3|P|Main.qml 색·헤더 공통 motion, 저동작 0|
|Interaction 4|P|I/probe/start.tree의 주소 등록 disabled|
|Interaction 5|U|Qt 순서만 확인, 실제 내레이터 순서 미검증|
|Interaction 6|P|I/focus/grips 편집 중 타일 Hit 비활성, I/ratio/value45 조절 성공|
|Light/Dark Mode 1|P|I/measured.txt의 #161b17/흰색과 #f4f6f8/#242729 모두 4.5 이상|
|Light/Dark Mode 2|P|보조 글자 밝음 7.92, 어두움 7.27, 밝은 설정값 7.58 대 1|
|Light/Dark Mode 3|P|윤곽 밝음 6.52, 어두움 4.33, 메뉴 3.62 대 1|
|Light/Dark Mode 4|P|I/probe/light-popup·popup 패널 배경 흰색→#939394, #242729→#262729. 전경 메뉴 #303436 유지|
|Layout 1|P|양 split-active 일반 배율에서 하단 조작 영역 노출|
|Layout 2|P|I/s150/scroll에서 끝 행과 알림 분리|
|Layout 4|P|I/probe-run.log 960/1280 거터 24/32|
|Layout 5|P|Main.qml unit 4, 메뉴 4, 목록 8, 관리 12, 외곽 24/32|
|Accessibility 1|P|I/probe/start.tree의 장식 아이콘 별도 노출 없음|
|Accessibility 2|P|I/probe/selected.tree의 칸·화면·상태와 I/focus/grips.tree의 손잡이 이름|
|Accessibility 3|P|I/probe/popup.tree 해상도 expanded 및 Dialog 이름, 선택 타일 selected, opt-held pressed 확인. 실제 발화는 별도 U|
|Accessibility 4|F|I/ratio/reject99.tree에서 Dialog 무명, 필드 이름은 10 ~ 90뿐|
|Accessibility 5|P|H 양 split-active의 선택됨·입력 중 문자 병기|
|Accessibility 6|F|I/focus/tab0·tab5, 36px 격리 확대 시 이름·값 동시 확인 불가|
|Accessibility 7|P|I/s125~200/scroll의 포커스는 고정 바와 겹치지 않음. 확대 가로 이동은 6에 반영|
|Accessibility 8|P|I/ratio/value45 직접 입력, Main.qml의 조절점 Return 대안|
|Accessibility 11|F|I/probe/bad.tree 주소 오류는 연계됨. 비율 99 적용 후 인라인 오류 없음|

H의 466개 표본과 별도로 I/probe·focus 트리의 invisible 제외 버튼·필드·목록 항목 645건(반복 포함)에서 44 미만은 0건이었다. 이 필터 밖의 ScrollBar는 세 배율에서 모두 interactive=true다. 실물 터치는 미검증이다.

## 고정 동선과 결함

01·05는 start→bad→valid, 02·03·09·11은 settings→popup→returned, s125~200/immediate→scroll, 04는 H 양 모드 영상, 06은 I/s150/search와 H/search-title, 07·10은 verified-native의 layout-before→draft→applied→undo→restart, 08은 light-split·light-layout과 H의 1280 장면, 12·13은 motion0/200과 두 live 영상으로 대조했다. 데모 전용 동선, 실연결 중 교환 취소 후 D 검색, 1280의 모든 배율 조합, 흰색 고정 5초, 전환 프레임별 지연, Win·Alt+Tab, OS 전역 확대, 실제 내레이터·터치는 미검증이다.

[개선안](improvements-r04.md)의 S2는 확대 초점 이동, 비율 오류·이름 누락, 스크롤바 폭, 검색 일치 근거 누락, AV1 오류 가독성이다. FFmpeg blackdetect(d=0.05, pix_th=0.05)에서 Default 5.2~5.6초, Direct 5.0~5.4초가 검게 기록됐다. 녹화 경로와 실제 출력 중 어디서 발생했는지 미검증이므로 제품 결함 수에 포함하지 않았다.
