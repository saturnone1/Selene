# Moonlight 151 독립 심사 기준 · 2026-12-16

한국어 Windows 편집실 운영자가 네 화면을 비교하고 입력 대상을 안전하게 바꾸는 과제다. Concepts-142의 B.png는 스튜디오와 색, A.png는 기기 행 구조, C.png는 배치 지도와 목록 기준이다. 사진과 실제 입력의 차이를 분리한다. 참조본의 결함을 통합본에 전가하지 않는다.

## 고정 판정

|구분|동일 배점|통과|
|---|---|---|
|UI|시각 위계, 그리드/여백, 한글/아이콘/곡선 선명도, 색/상태/일관성, 모션/화면전환 완성도 각 20|90/100|
|UX|탐색/학습, 조작 효율, 입력 안전/상태 인지, 오류 예방과 복구, 접근성/키보드 각 20|90/100|
|impeccable critique|Nielsen 10항목 각 0~4. 0 부재, 1 심각한 장벽, 2 부분 충족, 3 국소 결함, 4 충분히 입증됨|36/40|
|ui-ux-pro-max|pro-rules.md 원순서 39개 중 아래 7개 제외. 통과만 분자, 미검증도 분모에 포함|90% 이상, 최소 29/32|
|추가 시각 비교|UI 합계 × 0.4, 반올림 전 판정. 요청된 40점 시각 환산이며 impeccable 공식 휴리스틱과 별도 표기|36/40|

모두 충족하고 중대 결함이 없어야 합격. S0은 의도하지 않은 실제 입력·데이터 손실 등 즉시 중단, S1은 주요 동선 차단·대상 오인·조작 불능, S2는 우회 가능한 국소 결함. S0/S1을 중대로 센다. 20점 중 18~20은 재현 근거가 있는 완성 상태, 15~17은 국소 마찰, 10~14는 주요 흐름의 공백, 0~9는 반복 차단 수준이다. 기능 개수는 반영하지 않는다. 실행 후보 자체가 없으면 전 항목 보류한다.

체크리스트의 모바일 기기 전용 Process 3과 Layout 3, 외부 브랜드 Visual 3, 두 테마 비교 Dark 5, 장문 Layout 6, 인증·자동 회전 Accessibility 9~10은 제외한다. 어두운 단일 테마, 논리 픽셀, 44 단위 터치 목표를 보수적으로 적용한다. OS 배율과 글자 확대를 구별한다.

## 재현 절차

1. 참조본 main.py, Main.qml, assets를 격리된 작업 디렉터리에 복사한다. Python 3.13 TEMP venv에 requirements.txt 설치. 원본 경로에서 실행 금지. QML_DISABLE_DISK_CACHE=1, PYTHONUTF8=1, QT_SCALE_FACTOR를 1, 1.25, 1.5, 2 순으로 설정하고 매번 새 프로세스에서 python -B main.py --verify 실행. offscreen/software, 첫 실행 임시 상태, 안정 후 300ms 대기. 이미 보존된 결과를 덮어쓰지 않는다.
2. 기준 경로는 captures/before/run/previews/이며 100%는 바로 아래, 나머지는 125, 150, 200 하위다. 1280×840과 960×640 논리 창의 실픽셀은 각각 1280×840/960×640, 1600×1050/1200×800, 1920×1260/1440×960, 2560×1680/1920×1280이다. test-*.log에서 DPR, 크기, PASS와 상태를 대조한다.
3. 추가 100% 키·모션 검사는 captures/before의 probe.py와 motion.py를 각각 run에서 실행한다. python -B -X utf8 -c "exec(compile(open('../probe.py',encoding='utf-8-sig').read(),'main.py','exec'),{'__file__':'main.py'})" 에서 두 번째는 파일명만 motion.py로 교체한다. 두 스크립트는 참조본 전용 QtTest 조작 기록이다.
4. 후보는 build-id와 실행 파일을 기록하고 별도 테스트 상태에서 아래 동선을 그대로 수행한다. captures/after/<build-id>/에 같은 배율·파일명으로 저장한다. 실제 입력은 승인된 시험 세션에서만 확인한다. 동일 장면을 좌우로 비교하고 선택 ID, 입력 ID, 칸 순서, 포커스 대상, 버튼 상태를 캡처와 함께 남긴다. 미지원 동선은 미검증으로 남긴다.

## 고정 장면표

|ID|동선과 파일명(.png)|확인점|
|---|---|---|
|01|first-run → 데모 시작 → studio|첫 CTA, B 사진 위 제목·지표, 하단 상태|
|02|settings → setting0 → settings-list → QHD → 해상도 검색 → FHD → settings-search|선택 표시, 값 반영|
|03|전체 설정, 960×640, 끝까지 휠 → scroll → 자동 재연결 끔, 단축키 열기 → settings-small → 이 PC → 1280 복귀·복원|하단 접근과 팝업|
|04|스튜디오 → split → B 선택 후 시작 → split-matched → C 선택 → split-active → 해제 → split-released|live는 없음/B/B/없음, C 선택 독립|
|05|devices → PC 추가 → 192.0.2.14 → add-pc → 주소로 시작 → address-demo → PC 추가 → studio.local → 데모 시작|주소 유지 범위, 시뮬레이션 고지|
|06|기기 → 색 보정 → devices-search → B 클릭|한 행, B 식별 및 상세 이동|
|07|layout → 지도 01 → layout-select → 목록 04 → 4분할 → split-swapped → 기본 배치|D B C A 순서와 복원|
|08|C 썸네일 → 우 → 좌, 960×640에서 studio-small, split-small, devices-small, layout-small|하단 잘림·검색 잔존·도형|
|09|첫 Tab 두 번 key-first, 04의 B 입력·C 선택 후 설정 live-settings → 해상도 → Tab menu-tab → Enter menu-return → Esc|포커스 격리, 입력 상태|
|10|배치 01 → Esc swap-escape → 배치 01·04 swap-now → 기기 편집실 D 검색 search-D|화면 유지, 취소·직전 복구, D의 현재 칸 01|
|11|PC 추가 → ??? !!! → 주소로 시작 bad-address → 전체 설정 960×640 → Tab으로 setting10 key-scroll|오류 보존과 포커스 가시성|
|12|새 실행 Tab·Enter 후 4분할 클릭 기준 fade0, fade75, fade200 → B 입력 → 기기 → PC 추가 live-add|밝기 전환, 입력 표시|
|13|후보 추가 검증 bright-video, swap-preview, undo, reduced-motion|흰색·고휘도 실영상 각 5초, 교환 전 취소·확정 후 1회 복구, 저동작 켜고 12 반복. 참조본에서 지원되지 않는 장면은 정적 대체로 통과시키지 않는다.|
