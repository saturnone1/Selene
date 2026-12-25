# Moonlight 151 첫 디자인 심사

**참조 프로토타입 불합격** · UI 78/100 · UX 55/100 · impeccable 23/40 · ui-ux-pro-max 13/32 (40.625%) · S0 0건, S1 5건. 별도 시각 환산은 31.2/40이다.

**151 통합본은 판정 보류**. 2026-12-16 09:18 KST 점검 때 E:/Moonlight-QML-151에 Build.ps1과 ui/main.py, engine/bin/moon151.dll이 있었으나 builds, current.txt, ui/Main.qml 및 실행 가능한 패키지를 확인하지 못했다. 작업 중인 소스나 빌드 폴더를 변경하지 않았다. 두 점수와 모든 결함은 참조본에만 해당한다. 후보의 중대 결함 수는 미상이며 합격 증거가 없다.

## 평가 근거

PRODUCT.md, README.md, Main.qml, Concepts-142 A/B/C, 원본 previews와 verify-100/125/150/200.log, 격리 실행을 대조했다. 네 원본 로그와 재실행 네 로그 모두 PASS. 새 PNG는 captures/before/run/previews/에 있다. 기본 88장 중 SHA-256 일치 75장, 나머지 13장은 125~200%의 studio, address-demo, layout, layout-select, layout-small 일부에서 이미지당 209~1628픽셀 차이(captures/before/diff.txt). 차이 원인은 미확인이다. 추가 13장은 probe.log와 motion.log에 대응한다. 자동 PASS는 기존 단언의 범위로 한정했다.

QML 네이티브 앱이라 impeccable Assessment A를 적용했다. 웹 DOM 검사는 해당하지 않는다. 흑연 위 편집실 사진, A의 행 목록, C의 비대칭 지도는 제품 고유성이 높다. 가장 좋은 장면은 split-active.png다. B 하단의 채운 라임 띠와 C의 ‘선택됨’ 문구가 두 역할을 동시에 설명한다. 같은 사용자가 설정으로 옮기면 입력 대상을 기억해야 한다. 이 단절이 가장 큰 위험이다.

|UI|점수 /20|근거|
|---|---:|---|
|시각 위계|17|studio.png의 영상과 조작 막대, devices.png의 제목·검색 축이 명료하다. layout.png에서는 본문 열기와 하단 입력 시작이 같은 라임으로 경쟁한다.|
|그리드/여백|17|layout-small.png에서 지도와 우측 목록이 함께 들어온다. devices-search.png는 한 행에도 최근 PC와 정렬 문구가 넓게 분산되고 번호 머리글이 없다.|
|한글/아이콘/곡선 선명도|17|studio-small.png, 125/studio.png, 150/settings.png, 200/studio.png 및 로고 경계 검사에서 글자와 SVG의 윤곽이 유지된다. 작은 작업 미리보기의 세부와 물리 화면 곡선 품질은 보류했다.|
|색/상태/일관성|14|split-active.png에서 두 상태가 구분된다. live-settings.png에서 입력 표시가 끊기고 studio.png에는 밝기에 따라 약해지는 상단 그라데이션이 있다.|
|모션/화면전환|13|fade0/75/200.png 실제 2/79/202ms에서 본문 전체가 어두워졌다 돌아온다. swap-now.png는 중간 위치 안내 없이 즉시 바뀐다. 저동작·프레임 안정성 미입증.|

|UX|점수 /20|근거|
|---|---:|---|
|탐색/학습|15|first-run.png의 데모 안내와 고정 탭은 명료하다. swap-escape.png에서 첫 칸 취소가 스튜디오 이동으로 이어진다.|
|조작 효율|14|devices-search.png와 settings-search.png는 한국어 검색으로 범위를 좁힌다. menu-tab.png의 포커스 이탈과 교환 복구 재입력이 흐름을 끊는다.|
|입력 안전/상태 인지|11|split-matched/active/released.png는 선택과 입력을 분리한다. live-settings.png, live-add.png에서 live=1이 가려진다.|
|오류 예방과 복구|9|layout-select.png에 다음 동작 안내는 있으나 swap-now.png에서 바로 확정한다. bad-address.png는 ??? !!!도 수용한다. 시뮬레이션의 문법 피드백만 평가했다.|
|접근성/키보드|6|Tab·Enter 데모 진입이 가능하나 key-first.png, menu-return.png, key-scroll.png에서 주요 경로가 막힌다.|

## 중대 결함과 추가 관찰

|ID|등급|관찰과 영향|
|---|---|---|
|D1|S1|B 입력 중 C 선택 → 설정 또는 PC 추가. live-settings.png와 live-add.png에서 live=1 유지, 대상과 해제 버튼 소실. 실제 전송은 없는 모의 상태다.|
|D2|S1|menu-tab.png에서 해상도 메뉴를 열고 Tab하면 배경 스튜디오에 포커스. Enter 후 menu-return.png와 probe.log에서 page 4→0.|
|D3|S1|key-scroll.png에서 setting10의 장면 좌표 (312,977)가 높이 640 밖이다. 보이지 않는 제어에 키 입력 가능.|
|D4|S1|key-first.png와 probe.log에서 시작 화면 Tab 두 번 모두 데모 시작에 머문다. 전체 설정 순회에서도 검색이 빠진다. 키보드만으로 주소 진입이 막힌다.|
|D5|S1|layout-select → swap-now.png에서 두 번째 선택 즉시 D B C A 확정. Esc는 첫 칸 선택 중 스튜디오로 이탈하며 직전 사용자 배치 복구가 없다. 의도 확인과 복구 모두 취약하다.|
|D6|S2|search-D.png에서 현재 01칸인 D가 04로 표시된다. 기기 고정 순번일 수 있으나 라벨이 없어 칸 번호와 혼동된다. 색 보정 단일 결과의 B 02는 정상이다.|
|D7|S2|bad-address.png에서 주소로 쓰기 어려운 문자열에 안내가 없다.|
|D8|S2|studio-small.png에 영상 위 지표의 독립 배경이 없고 검색 테두리 대비가 낮다. 실영상 대비는 미검증이다.|
|D9|S2|fade0.png에서 영상까지 함께 어두워진다. Hit 전반의 누름·포커스 표현과 저동작 대응이 일정하지 않다.|

최초 사용자에게는 주소 진입, 숙련 운영자에게는 즉시 교환, 키보드 사용자에게는 보이지 않는 설정, 중단 후 복귀하는 운영자에게는 입력 대상 기억이 주요 부담이다.

## impeccable critique · Nielsen

|항목|/4|판단 근거|
|---|---:|---|
|시스템 상태 가시성|2|분할 상태 명시, D1|
|현실과 일치|3|편집실·작업명과 공간 지도, D6|
|통제와 자유|2|입력 해제와 기본 배치는 있으나 D5|
|일관성과 표준|3|공통 탐색·색상, D2의 메뉴 예외|
|오류 예방|2|빈 주소 비활성, D5·D7|
|기억보다 인식|3|썸네일·작업명 병기, D1에서 기억 요구|
|유연성과 효율|2|두 검색과 양쪽 교환 조작, D3·D4|
|미학과 절제|3|B 중심 화면과 A 목록, 두 라임 CTA 경쟁|
|오류 인지·진단·복구|1|D5·D7에서 원상복구와 진단 부족|
|도움말과 문서|2|첫 화면 고지, 배치 단계 안내, 취소·입력 해제 키 안내 부족|
|합계|23|36 미달|

## ui-ux-pro-max 원문 순서별 판정

P 통과, F 실패, U 미검증, – 제외. rubric.md에 범위와 분모를 고정했다.

|영역|원문 순번별 결과|통과/적용|근거|
|---|---|---:|---|
|Process|P P – U P F|3/5|keyboard focus modal 검색, quick-reference §1~3 검토, OS 확대·저동작 미검증, 색 계산, 42 높이 버튼|
|Visual Quality|P P – P F|3/4|SVG 계열, 고정 경계 안 누름 축소, Main.qml의 개별 색상 상수|
|Interaction|F F F P F P|2/6|행 누름 표현 부족, 지우기 폭 40, 110/135/155ms 개별 지정, 비활성 제어 구분, 접근 이름 누락, 휠과 행 클릭 동작 확인|
|Light/Dark|P U F U –|1/4|고정 패널 본문 통과, 영상 위 전체 문구·스크림 보류, 입력 경계 미흡|
|Layout|P P – F F –|2/4|두 크기의 상하단과 휠 끝 확인, 32 고정 거터, 365·13·21 등 간격 혼재. 키 포커스는 별도 실패|
|Accessibility|U F F F P F F P – – F|2/9|장식 트리 미검증, 대체 설명·상태·필드 오류 부족, 분할 상태 문구와 교환 버튼 대안 통과, D2~D4·D7·D9|
|합계||13/32|40.625%|

고정색 상대휘도 대비는 #f4f6f8 및 #afb5bc 대 #242729 각각 13.87, 7.27 대 1이다. #bcfa52 대 #111411은 14.96 대 1, 검색 경계 #393d40 대 #242729는 1.37 대 1이다. 흰 화면을 가정하면 Main.qml 125~133의 검정 불투명도는 높이 362, y=44에서 약 41%로 줄어 #969696 부근이 된다. 밝은 배경의 작은 지표는 약 2.7 대 1로 떨어질 위험이 있다. 이는 계산 예측이다.

**미검증** · 통합본 전체, 실제 밝은 스트림과 입력 라우팅, 실제 연결 오류, Windows 창·GPU·모니터 간 배율 전환, 한글 IME 조합 중 동작, 내레이터, 시스템 최대 글자·저동작, 연속 프레임 시간. 사진·Qt 입력 커밋·offscreen DPR로 대체 판정하지 않았다.

