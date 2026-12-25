# Moonlight 151-r10 독립 디자인 재심 · 2026-12-16

**검증한 디자인 범위에서 합격.** [고정 기준](rubric.md)으로 UI 92/100(시각 환산 36.8/40), UX 91/100, impeccable 36/40, ui-ux-pro-max 30/32(93.75%, P30 F0 U2)다. **S0 0건, S1 0건.** 이전 QA-058과 설정 초점·누름 대비 S2 두 건은 검사한 조건에서 재현되지 않았다. 전체 기능 출고 판단과 강제 단절 후 입력 상태는 별도다.

## 독립 증거와 환경

[심사 자료](captures/after/151-r10/)를 아래 파일의 기준 폴더로 삼는다. M은 Default 또는 Direct다. builds/151-r10/Moonlight의 두 CMD를 별도 Windows 데스크톱에서 실행했다. 매번 임시 프로필·identity와 시험 앱을 사용했다. 실행 전 지정된 매니페스트와 엔진을 확인했고 [3,140개 파일 전수 대조](captures/after/151-r10/integrity-review.txt)에서 불일치 0건이었다.

- handoff/ui/151-r10/manifest.csv SHA-256 3B247D431CA4E5D7F55A008FAE0C7D614BFDA7E8477921F23F765FEAE76FC4E4
- moon151.dll SHA-256 BAB7BF10ED31822D40F7B93370DBE300281FBA1DDF1BE00D933D19FEFD7BFBA0
- Main.qml SHA-256 95DDB5DBDFEB8669DC6E23E135CCA3D7B936BAEF8B855C56F7C53E7C5517504C
- 제어 127.0.0.1:37701, 송신 0.0.0.0 UDP 36720/36721·36724/36725. [캡처 소유 관계와 시각](../handoff/design/capture-bindings.md) 참조. r09-capture.exe는 심사 전용 송신 래퍼 이름이다. 점수와 화면은 r10에서 새로 얻었다.
- 실제 창 입력은 시험용 Windows 메시지, 실제 수신 확인은 E:/MoonParity1e36/sunshine-host.exe 아래 시험 앱의 창 메시지로 했다. 루프백, 640×360 영상, 절대 좌표, 왼쪽 버튼, Qt 소프트웨어 렌더링을 사용했다. UI팀의 시험 하네스를 별도로 복사해 제어·송신·출력 경로를 분리하고 회귀 좌표와 시점별 관측을 추가했다. 구현팀과 도구의 공통 오차 가능성이 있다. probe, focus, scroll, repeat, motion, edge10·90은 후보 QML 및 DLL과 심사용 브리지의 Qt 오프스크린 검사다.

## QA-058 경계 판정 방법

4분할 중 B만 연결하고 입력을 활성화했다. contain과 stretch, QT_SCALE_FACTOR 1·1.25·1.5·2, 두 CMD, 960×640·1280×840 요청 및 최대화로 나눴다. M-960.png, M-1280.png, M-max.png에서 각각 네 변과 네 모서리의 마지막 안쪽과 바로 바깥 픽셀을 대조했다. 캡처 크기와 실제 영상 경계는 [observed.csv](captures/after/151-r10/observed.csv)에 별도로 기록했다. 200%의 큰 창은 창 크기 제한 가능성이 있어 요청 크기 전부가 보인다고 가정하지 않았다.

|비율 유지 960 요청|y|마지막 내부 x|첫 외부 x|판정 기준|
|---|---:|---:|---:|---|
|100%|129|881|882|기존 배경 좌표에서 수신 0|
|125%|161|1102|1103|경계 유지|
|150%|194|1323|1324|이전 배경 x1323이 영상으로 바뀜|
|200%|258|1764|1765|이전 배경 x1764가 영상으로 바뀜|

기존 숫자만 비교하면 150·200%에서 오판한다. 위 두 지점은 새 영상의 마지막 유효 열이다. M-edges.jsonl의 960-regression과 이미지 RGB를 대조했다. 입력 위치는 512, 누름은 513, 해제는 514다. 수신 메시지에는 세대 ID가 없어 단일 연결 세션의 trace, M-bindings.jsonl의 송신 수명, M-receiver.jsonl의 시각과 순서를 맞췄다.

## 실제 호스트 수신 판정

[픽셀별 독립 검산](captures/after/151-r10/pixel-audit.csv)과 [실행별 원본 대조](captures/after/151-r10/events.csv)는 아래 표본을 분리해 집계했다. 호스트 SHA-256은 20회 모두 1E050DAFF1384DFF5BCE5C84FB132D8C27C07116CA546CA873514BD674F62CBA다.

|조작|독립 관측|판정|
|---|---|---|
|16회 × 3개 창 × 8개 변·모서리 지점|내부 384건 각각 513·514 1회씩, 원격 위치 최대 오차 1px. 외부 384건의 512·513·514 합계 0|통과|
|내부에서 밖으로 이동|48건 모두 B 세대 1에서 누름과 해제 각 1회|통과|
|외부에서 안으로 이동|48건 모두 버튼 수신 0, 놓은 위치의 이동 512는 각 1회 기록|외부 누름 차단 통과, 위치 기록은 아래 참조|
|누른 채 최소화 → 복원 후 늦은 해제|16회 모두 기존 세대에서 514 한 번, 활성 입력 해제. 복원 후 추가 수신 0|통과|
|누른 상태로 Esc → 정상 종료 → 같은 B 재연결|16회 모두 기존 세대에서만 514 한 번. B 세대 2의 늦은 해제 0, 새 클릭은 각각 한 쌍|통과|
|별도 phase/ 양 런처|B 세대 1 해제 후 키보드로 C 선택, 세대 2 활성화. 늦은 해제 0, C 새 클릭 한 쌍씩|통과|
|별도 무작위 지점|random-1.5/Default와 random-2/Direct에서 매 변 3점과 해당 외곽 1~2px, 안쪽 24쌍·바깥쪽 24건 무수신, 최대 오차 1px|해당 표본 통과|

**로그 예외 두 가지.** 최초 검사기는 외부에서 안으로 이동할 때 위치 메시지까지 전혀 없어야 한다고 설정해 inward 48건을 FAIL로 출력했다. phase/M-edges.jsonl에서 각 조작을 320ms씩 분리했다. 양쪽 모두 바깥 누름과 버튼을 누른 채 안으로 이동한 두 단계에서는 이벤트가 없었다. 안에서 놓자 512 하나가 도착했다. 원격 버튼 시작·해제는 없으며 커서 위치 변화는 관측됐다. 위치 변화까지 금지하는 시험으로 해석하면 이 48건은 무수신이 아니다.

stretch-2/Direct의 1280 내부 (1465,162) 한 건은 표본 종료 시점에 513만 있었다. [원본](captures/after/151-r10/stretch-2/Direct-receiver.jsonl)에서 514의 Unix µs는 1797390195970867이다. 표본 종료 1797390195966011보다 4.856ms 늦고 다음 바깥 입력 시작 1797390195994958보다 24.091ms 빠르다. 누락된 이동과 해제가 순서대로 한 번씩 확인돼 내부 쌍으로 집계했다. events.csv의 rawEqual=False는 이 최초 표본 차이를 보존한다. aggregate.py에서 이 구간을 원본과 맞춘 후 전체 이벤트 순서가 일치했다.

**구현 측과 대조.** [UI 보고](../handoff/ui/151-r10/README.md)의 scenes.csv, points.csv, receivers.csv, bindings.csv 및 next-slot/은 별도 실행 자료다. 두 팀의 기본 48장면 내부·외부 768개 좌표 키가 일치했다. 구현팀 기본 384쌍·외부 0건, 드래그 및 정상 해제 결과와 독립 집계가 일치한다. 구현팀의 추가 6장면은 독립 분모에 더하지 않았다. 독립 무작위 표본은 random_live.py에서 15110 + 배율×100을 시드로 골랐다. 호스트의 수신 원본과 전체 동선을 독립 실행했지만 다른 종류의 호스트까지 검증한 것은 아니다.

## 설정 초점과 기기 누름

- 설정에서 해상도 선택 후 레일 x894, x933을 y210에서 430으로 끌었다. scroll.log와 scroll/drag933.tree에서 화면 맞춤이 논리 y183(트리 y185)으로 보이고 Enter는 화면 맞춤 선택 대화상자를 열었다. Esc는 같은 행, Tab은 HDR 출력 y259로 이동했다. rail-native/M-{dark,light}-{drag933,enter,tab}.png와 native.log에서 두 런처·두 테마 모두 해상도 1280×720을 유지했다. 이전 숨은 해상도 조작 S2는 이 경로에서 해소됐다.
- rail-native/M-{dark,light}-held.png에서 기기 행 (356,210)을 누르고 표시 이름 없음 영역 x140~259, y218~242의 글자 내부색과 배경을 대조했다. 네 이미지 모두 해당 전경색 51픽셀과 배경 2,244픽셀이 있었다. 안티앨리어싱 중간색은 제외했다. probe/row-press 및 light-row-press에서도 같은 색을 확인했다. 어두운 테마 #afb5bc / #393f41은 **5.179:1**, 밝은 테마 #48544d / #cedfc9는 **5.667:1**로 양쪽 4.5 이상이다. 이전 누름 대비 S2는 해소됐다.
- [UI 제출 자료](../handoff/ui/151-r10/README.md)의 colors.csv와 대비가 일치한다. 구현팀의 다른 레일 이동에서는 HDR 출력, 휠에서는 비디오 디코더가 보이는 초점을 받았다. 구현팀의 115,200개 함수 표본은 실영상 수신 분모에서 제외했다.

## 시각과 경험의 독립 채점

|UI · 항목당 20|점수|근거|
|---|---:|---|
|시각 위계|19|probe/start의 사진·주소 구분, contain-1/Default-960의 밝은 B 영상과 입력 띠|
|그리드·여백|18|cancel-native/Direct-draft의 지도와 목록 정렬이 좋다. 좁은 창 하단 명령이 밀집한다|
|한글·아이콘·곡선|18|probe/light-popup의 한글과 체크가 선명하다. focus/tab11 확대 윤곽에는 계단이 보인다|
|색·상태·일관성|19|양 테마 눌림 대비와 선택·입력 문자 확인. 빈 행의 반복 강조는 줄일 여지가 있다|
|모션·화면전환|18|motion/early·middle·settled와 저동작 12회 확인. 실제 모니터의 프레임 간격은 미측정|

|UX · 항목당 20|점수|근거|
|---|---:|---|
|탐색·학습|18|probe/start의 LAN과 주소, motion/search의 필터 결과 및 칸 정보|
|조작 효율|18|edge10·90의 지도·목록·키 대안, 화면 ID를 다시 읽어야 하는 빈 배정 미리보기|
|입력 안전·상태 인지|19|밝은 영상의 B 입력 띠와 대상 명령, 외부 클릭 차단과 기존 세대 해제 시험|
|오류 예방과 복구|18|probe/bad → valid, cancel-native 양쪽 취소·적용·후속 등록·QHD·저동작·되돌리기·재시작 보존|
|접근성·키보드|18|rail-native의 Enter·Tab, focus/tab11, edge90의 Press와 같은 위치의 클릭. 실제 음성 읽기 미검증|

**개선 기회.** cancel-native/Direct-draft에서 01↔04 교환 시 그대로인 02와 03에도 ‘빈 화면 → 빈 화면’이 표시된다. 바뀌는 두 행에만 화살표와 이전·이후 칸 번호를 보이면 두 빈 칸도 구별하기 쉽다. 교환 대상은 지도 테두리와 하단 숫자로 식별할 수 있어 조작 차단으로 세지 않았다.

## impeccable critique · 36/40

|휴리스틱|점수|근거|
|---|---:|---|
|상태 가시성|4|현재 칸·입력 중·연결 수와 하단 대상 이름|
|현실 일치|4|칸 배치와 실제 활성 영상의 공간 대응|
|사용자 통제|4|교환 취소·복구, Esc와 포커스 해제|
|일관성|4|테마가 달라도 같은 조작 위치와 누름 피드백|
|오류 예방|4|외곽 클릭 배제와 편집 중 지도 조작 차단|
|기억 부담 완화|3|빈 화면 교환에 화면 ID 대조 필요|
|유연성·효율|4|지도·목록·직접 수치·키보드 병행|
|미니멀리즘|3|바뀌지 않는 행까지 교환 표기가 반복됨|
|오류 진단·복구|3|주소 오류와 후속 변경 보존 확인, 서버 오류 전체 범위 미검증|
|도움말|3|비율과 배치 설명이 있으나 빈 화면 매핑 설명은 제한적|

## ui-ux-pro-max · 고정 분모 32

|원순번|판정|r10 근거|
|---|---|---|
|Process 1|P|keyboard focus pointer error prevention drag motion UX 지침 검색|
|Process 2|P|quick-reference 접근성·터치·성능을 초점·경계·전환에 적용|
|Process 4|U|앱 최대와 저동작은 확인, OS 최대 글자 미검증|
|Process 5|P|probe/settings와 light-settings 각각 측정|
|Process 6|P|probe 가시 focusable 트리에서 44 미만 0, start·split 하단 노출|
|Visual Quality 1|P|probe/start·devices의 선형 아이콘|
|Visual Quality 2|P|layout·settings·검색 기호의 일관성|
|Visual Quality 4|P|focus/opt-hover와 opt-press의 RGB 차이가 296×46 내부에 한정|
|Visual Quality 5|P|Main.qml의 공통 panel·outline·accent와 행 배경|
|Interaction 1|P|probe/row-held·focus/opt-held의 pressed, tile-press 시각 피드백|
|Interaction 2|P|edge10·90 지도 44×118 및 53×185, 목록 230×62, 레일 44|
|Interaction 3|P|공통 140ms, 저동작 0ms에서 repeat 12회 초기·안정 RGB 동일|
|Interaction 4|P|빈 주소 등록 disabled, 편집 중 타일 Tab 0과 클릭 차단|
|Interaction 5|U|Qt 버튼명·순서 일부 확인, 실제 내레이터 미검증|
|Interaction 6|P|영상 외부 시작과 내부 드래그 분리, 레일·인접 옵션 조작 분리|
|Light/Dark Mode 1|P|settings 본문 어두움 13.87, 밝음 17.45대 1|
|Light/Dark Mode 2|P|설정 보조색 7.27·7.92, 기기 누름 5.179·5.667대 1|
|Light/Dark Mode 3|P|outline과 panel 대비 4.33·6.52대 1|
|Light/Dark Mode 4|P|popup·light-popup의 배경 감광과 전경 선택 체크|
|Layout 1|P|960 분할과 1280 설정 헤더·하단 명령 노출|
|Layout 2|P|motion/adjacent와 scroll/drag933에서 레일·메뉴 분리|
|Layout 4|P|probe.log 960·1280 거터 24·32|
|Layout 5|P|Main.qml 단위 4, 메뉴 간격 8과 칸 간격 12|
|Accessibility 1|P|probe/start.tree 가시 장식 아이콘 중복 없음|
|Accessibility 2|P|selected.tree 칸 번호·빈 화면 이름|
|Accessibility 3|P|popup.tree expanded, selected와 opt-held의 상태|
|Accessibility 4|P|bad.tree 입력 이름·오류 설명 연결|
|Accessibility 5|P|입력 중·선택됨 문자와 체크 병행|
|Accessibility 6|P|probe/maxfont·appfont36과 repeat의 앱 내 확대·저동작|
|Accessibility 7|P|rail-native 양쪽과 scroll/drag933에서 가시 초점, focus/tab11 확대 확인|
|Accessibility 8|P|edge10·90에서 수치 입력·Enter·목록·접근 Press 대체|
|Accessibility 11|P|bad 오류와 값 보존, valid에서 수정·진행|

## 미검증과 승인 한계

네트워크 강제 단절 후 상대 PC의 버튼 중립화, 동시 다중 호스트의 모든 입력 전환, 상대 마우스·여타 버튼·물리 터치, 별도 GPU와 물리 다중 모니터 이동, OS 전역 최대 글자와 실제 내레이터, 서버별 앱 교체 실패 전체 회귀는 미검증이다. 한 시험 호스트에서 B와 C를 순차 사용했으므로 다른 호스트 사이의 누수까지 단정할 수 없다. 32항목의 U 두 개는 분모에 남겼다.
