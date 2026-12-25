# 151-r17 약식 심사 · 상대 입력 전경 거부

**한국어 양 런처 통과. r16 S2 해소. 일본어 표본은 부분 통과.** 이번 범위에서 신규 관측 S0 0건, S1 0건, S2 1건이다. 전체 점수와 출고 승인은 판정하지 않았다.

[매니페스트](../handoff/ui/151-r17/manifest.csv) SHA256 CADA4CF6618EF842FED12F28D8348F1879FBD78C49899BBA113F47C42AC0F5B3 일치. builds/151-r17/Moonlight의 두 CMD, Moonlight.exe, Main.qml, moon151.dll을 목록과 대조했다.

## 독립 조작 결과

[시험 자료](captures/after/151-r17-lite/)에서 ko는 한국어 Default·Direct 분할, ja는 일본어 Default 스튜디오다. 전용 비대화형 데스크톱에서 매회 임시 프로필과 identity를 분리하고 960×640, 100%로 실행했다. 출고 호스트 B 1세대에 연결해 창 메시지로 조작했다. 사용자 데스크톱은 전환하지 않았다.

|검사|Default 한국어|Direct 한국어|Default 일본어|
|---|---|---|---|
|F9 직후 입력 대기, 기술 상세 접힘|통과|통과|통과|
|현지어로 실패와 창 클릭 후 명시적 재시도 안내|통과|통과|본문 통과, 버튼 불일치 S2|
|Tab으로 상세 도달, Enter로 열기|10회 후 열림|1회 후 열림|1회 후 열림|
|Esc 후 상세 초점 복귀, Enter로 재열기|통과|통과|통과|
|대화창에서 Tab → Enter로 닫고 상세 초점 복귀|통과|통과|통과|
|버튼 재시도 후 다른 칸 선택|2회 유지, C|2회 유지, C|2회 유지, A|

- [Default](captures/after/151-r17-lite/ko/Default-f9.png)와 [Direct](captures/after/151-r17-lite/ko/Direct-f9.png)에서 ‘상대 입력을 시작하지 못했습니다. Moonlight 창을 클릭해 앞으로 가져온 뒤 입력 시작을 다시 누르세요.’가 하단에 보인다. 전경 복귀 방법을 구체적으로 제시하고 원인을 스레드 오류로 단정하지 않는다. ‘입력 대기’와 활성화된 ‘입력 시작’이 보이고 입력 띠가 없다. 영문 기술 오류는 상세 안에만 있다.
- [Esc 복귀](captures/after/151-r17-lite/ko/Default-esc.png)와 [닫기 복귀](captures/after/151-r17-lite/ko/Direct-close.png) 모두 상세 버튼에 흰 초점선이 돌아왔다. Tab 횟수는 해당 시작 초점의 표본이다. 각 언어 폴더의 런처별 tab*, enter, esc, reenter, modal-tab, close 화면으로 재확인할 수 있다.
- 각 런처의 *-observed.jsonl에서 F9 직후 Qt focused=true, foregroundMatch=false, lastForegroundRejected=true였다. activationAttempts는 0→F9 1→상세 왕복 1→입력 시작 클릭 2→다른 칸 선택 2였다. active 공란, rawMouse=false, 관측 중 포인터 수신 0건이다. 창 클릭으로 전경을 실제 복구하지 못하는 환경이라 두 번째 요청도 거부됐다.

### 신규 관측 S2 한 건 · 일본어 안내와 조작 명칭 불일치

[일본어 안내](captures/after/151-r17-lite/ja/Default-f9.png)는 ‘もう一度入力を開始してください’라고 안내하지만 재시도 버튼은 ‘Capture’, 대기 상태는 ‘Input idle’, 상세 버튼은 ‘Details’다. [상세 창](captures/after/151-r17-lite/ja/Default-enter.png)의 제목과 닫기도 영어다. 실제 재시도 버튼을 ‘入力開始’로 맞춰 본문에도 같은 명칭을 쓰고 대기·상세·닫기 레이블을 함께 번역한다. 기술 원문은 상세 안에 유지한다. 최초 발생 버전은 확인하지 않았다.

## 제출 근거와 미검증

- [구현팀 README](../handoff/ui/151-r17/README.md), [Default](../handoff/ui/151-r17/raw/Default-observed.jsonl), [Direct](../handoff/ui/151-r17/raw/Direct-observed.jsonl)도 시도 수 1→1→2 및 활성 대상 없음, 일반 이동 무수신을 보고했다. B 종료 후 C 2세대로 재연결해도 2회 유지한 결과는 구현팀 관측이다. 디자인팀은 칸 선택까지만 확인했다.
- [r16 독립 QA](../qa/phase2m-151-r16-report.md)의 Default 125% contain 최대화 내부 8곳 각 1쌍, 바깥 8곳 무수신은 이전 후보 참고 자료다. r17에서 재시험하지 않았다.
- 실제 전경 복귀 후 성공, 물리 WM_INPUT 등록·델타·활성 후 해제, 일본어 Direct와 기타 언어는 미검증이다. 변경 없는 장면은 생략했다.
