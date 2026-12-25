# 151-r18 약식 디자인 심사

**부분 통과. 일본어 r17 S2 해소. 신규 관측 S0 0건, S1 0건, S2 2건.** 숨긴 칸의 복원 위치 안내와 일괄 삭제 복구성에 문제가 있다. 전체 화면의 선택·입력 표시는 구분됐다. 실제 포인터 이동에 따른 선택 변경은 보류한다.

[매니페스트](../handoff/ui/151-r18/manifest.csv) SHA256 C04261021DF1792C311B0951B7C92B97B6B62718821D69ADCC5418BF5DDCD7E6 일치. builds/151-r18/Moonlight의 Default.cmd, Direct.cmd, Moonlight.exe, Main.qml, assets/legacy_locales.json, moon151.dll을 해당 목록에 대조했다. [독립 시험 자료](captures/after/151-r18-lite/)의 M은 두 런처를 가리킨다. 매회 전용 데스크톱·임시 프로필·identity를 사용했다. 창 조작은 960×640, 전체 화면은 2560×1440에서 수행했다.

## 1. 일본어 전경 거부 안내와 초점 · 양쪽 통과

[Default 안내](captures/after/151-r18-lite/ja/Default-f9.png)와 [Direct 안내](captures/after/151-r18-lite/ja/Direct-f9.png)에서 창 클릭 후 「入力開始」를 다시 누르라는 문구와 실제 버튼이 일치한다. 入力待機中·詳細·技術詳細·閉じる 모두 일본어다. [영문 기술 원문](captures/after/151-r18-lite/ja/Direct-enter.png)은 상세를 열어야 보인다.

- Tab으로 상세에 도달한 뒤 Enter → Esc → Enter → Tab → Enter를 실행했다. ja/M-esc.png와 M-close.png의 상세 초점선 영역이 최초 Tab 화면과 양쪽 모두 픽셀 단위로 같았다. 재개방한 대화창도 첫 화면과 같았다.
- ja/M-observed.jsonl에서 활성 대상 공란, rawMouse=false. 시도 수는 F9 후 1, 상세 왕복 후 1, 명시적 재시도 후 2였다. 사용자의 전경 복귀 성공을 뜻하지 않는다.

## 2. 숨긴 칸 · 양쪽 복원과 취소 통과, 삭제 후 복구 불가

[Default 기록](captures/after/151-r18-lite/storage/Default-check.jsonl) · [Direct 기록](captures/after/151-r18-lite/storage/Direct-check.jsonl). A만 보이고 B·C·D는 숨긴 동일 프로필로 시작했다.

|조작|양쪽 관측|
|---|---|
|숨긴 화면 열기 → Enter|취소에 기본 초점. A 단독 배치와 네 항목 보존|
|C 복원 → 되돌리기|A 옆에 C가 붙고 되돌리면 A 단독으로 복귀. 네 항목 보존|
|C 재복원 → 모두 삭제 요청|삭제·저장 확인창에 2개 표시. 확정 전 네 항목 유지|
|기본 Enter와 별도 Esc|각각 취소. A·C 배치와 B·D 포함 네 항목 보존|
|다시 열어 계속 클릭 → 되돌리기 시도|A·C만 저장. 되돌리기 비활성, B·D 복구 안 됨|

- **S2 복원 위치 안내 불일치.** [목록](captures/after/151-r18-lite/storage/Default-picker.png) 제목은 ‘복원 → 01’이지만 [결과](captures/after/151-r18-lite/storage/Default-restored.png)는 A가 01에 남고 C가 02에 추가된다. ‘01 옆에 복원’으로 바꾸고 추가 위치를 표시한다.
- **S2 삭제 후 되돌리기 불가 안내 누락.** [확인창](captures/after/151-r18-lite/storage/Direct-confirm.png)의 ‘계속’으로 즉시 저장되고 [되돌리기도 비활성](captures/after/151-r18-lite/storage/Default-deleted.png)이다. 명시적 승인 전에 삭제되지는 않았다. ‘숨긴 화면 2개 삭제’로 버튼을 구체화하고 복구 불가와 대상 이름을 표시한다. 가능하면 삭제 직전 숨긴 항목만 복원하는 실행 취소를 제공한다.

## 3. 전체 화면 · 클릭 선택과 입력 구분 통과, 호버 단독 판정 보류

- **실제 CMD와 출고 호스트**에서 F11, 포인터 추적 켬, 절대 입력 모드로 B에만 연결했다. F9 후 빈 C 클릭 시 [Default](captures/after/151-r18-lite/full/Default-select-c.png)와 [Direct](captures/after/151-r18-lite/full/Direct-select-c.png) 모두 selected=C, active=B였다. B만 라임 입력 띠와 ‘입력 중’, C는 가는 테두리와 ‘선택됨’이다. 하단에 ‘선택 빈 화면’과 ‘입력 편집실 A’가 구분된다. 편집실 A는 B에 배정한 기기명이다. Esc 후 C 선택 유지, active 공란. full 및 motion의 M-observed.jsonl에서 두 번씩 확인했다.
- **이동만 보낸 시험**에서 양 CMD 모두 입력 시작 전 B가 유지됐다. 게시 메시지와 [동기 Windows 메시지](captures/after/151-r18-lite/send.txt) 모두 같다. 활성 B에서 빈 C로 이동만 해도 선택이 바뀌지 않았다. 클릭 결과를 호버 성공으로 계산하지 않았다.
- **별도 Qt 오프스크린**에서 소스 브리지와 후보 QML·DLL을 사용해 직접 MouseMove를 보냈다. 창 모드 B 유지, 전체 화면 B→A→B→A→B, 매회 active 공란이었다. [Default](captures/after/151-r18-lite/hover-default.txt) · [Direct](captures/after/151-r18-lite/hover-direct.txt). 선택이 입력 활성화를 유발한 징후는 없다. 연결 없는 표본이므로 실영상 두 개 사이에서 호버로 선택이 이동할 때 기존 B 입력이 유지되는지는 미검증이다.

## 제출 자료와 이월 범위

[구현팀 README](../handoff/ui/151-r18/README.md)의 [ja18](../handoff/ui/151-r18/ja18/)과 [storage](../handoff/ui/151-r18/storage/)에서 보고한 번역·초점 복귀, 복원·삭제 취소 및 확정 결과는 독립 관측과 일치한다. 구현팀도 Windows 메시지에서 B 유지, Qt 직접 전달에서만 선택 변화를 보고했다.

[r17](scorecard-r17-lite.md)은 일본어 변경 전 비교용이다. [r16 독립 QA](../qa/phase2m-151-r16-report.md)의 125% 경계 내부 8쌍·외부 무수신은 이전 근거로만 둔다. 실제 전경 복귀, 물리 WM_INPUT, 실물 키를 누른 상태의 호버 전환, 다른 언어·배율·변경 없는 장면은 이번 판정에 포함하지 않았다. 최종 전수 심사는 별도다.
