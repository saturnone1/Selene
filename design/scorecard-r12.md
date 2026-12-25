# 151-r12 독립 디자인 재심

2026-12-16 KST · [고정 기준](rubric.md) · [독립 원자료](captures/after/151-r12/) · [구현팀 제출](../handoff/ui/151-r12/README.md)

## 판정

**UI 92/100 · UX 93/100 · impeccable 37/40 · ui-ux-pro-max 30/32 (93.75%) · 관측 S0 0건, S1 0건.** 시각 환산 36.8/40. 검증한 디자인 범위에서 합격이다. 전체 출고나 환경별 접근성 인증은 별도다. r11 기록은 보존하고 이 후보에서 새로 채점했다.

기준 경로는 builds/151-r12/Moonlight와 design/captures/after/151-r12다. M은 Default 또는 Direct다. 두 CMD를 사설 데스크톱에서 임시 프로필과 identity로 실행했다. [integrity.log](captures/after/151-r12/integrity.log)에서 3,140개 불일치 0개다.

|SHA-256 대조|실측 일치|
|---|---|
|handoff/ui/151-r12/manifest.csv|18EF56A8F2BC16D7B311CE17BD56B2B1E0CBB98A1C1FF49F05C648EDA7E45B66|
|Main.qml|3599BF0623258B011C3DE40F5C52E134C66FB18A39C604AD6F7FDB3AC8DD1C84|
|moon151.dll|BAB7BF10ED31822D40F7B93370DBE300281FBA1DDF1BE00D933D19FEFD7BFBA0|

## r11 S2 재현과 판정

**같은 실행·같은 주소의 무확인 재요청은 해소됐다.** [Default](captures/after/151-r12/pair/Default-pair.jsonl)와 [Direct](captures/after/151-r12/pair/Direct-pair.jsonl)에서 각각 실제 sunshine-host 두 개를 새로 띄웠다. 호스트의 요청 발생과 대기 조회, 클라이언트의 인증서 수, 승인 결과를 대조했다. PIN 비교는 메모리에서만 수행하고 대기 화면 22장의 숫자 영역을 저장 전에 단색 처리했다. [측정표](captures/after/151-r12/measurements.txt)에서 마스크를 재확인했다.

|양쪽 실조작|누적 요청 / 대상 대기 / 로컬 신뢰|독립 관측|
|---|---|---|
|최초 요청 → F5 반복 → 버튼 6회|1 / 1 / 0|같은 PIN과 페어링 초점 유지|
|다른 PC 상세에서 F5·버튼 → 돌아가기|1 / 1 / 0|다른 PC에 요청 0, 기존 PIN 숨김. 원래 PC에서만 다시 보임|
|로컬 취소 직후 F5·자동 반복·추가 4회|1 / 1 / 0|[대상 주소와 확인창](captures/after/151-r12/pair/Default-retry.png)이 열리고 취소에 테두리. 호스트에 남아 있을 가능성과 정리 방법을 안내|
|Esc → 버튼 연타 6회 → 취소 → Enter 연타 → 뒤로 → 다른 PC 왕복|1 / 1 / 0|이전 PIN 숨김. M-after-escape, M-retry-clicks, M-after-dismiss와 M-other-after-cancel에서 확인. 복귀 후에도 확인 필요|
|호스트에서 기존 건 취소 → 새 요청 시작 클릭|1 / 0 / 0 → 2 / 1 / 0|새 요청 식별자 확인. 재차 F5와 클릭을 해도 추가 전송 없음|
|신규 요청만 승인|2 / 0 / 1|호스트 등록 1회, 다른 PC 요청 0, PIN 숨김|

**독립 추가 대조.** [keycheck/Default](captures/after/151-r12/keycheck/Default-pair.jsonl)와 [Direct](captures/after/151-r12/keycheck/Direct-pair.jsonl)에서 확인창 직후 Enter는 취소로 작동했고 [페어링에 초점이 복귀했다](captures/after/151-r12/keycheck/Direct-after-enter.png). 다시 열고 Tab으로 새 요청 시작을 고른 뒤 Enter를 연타했다. 호스트 정리를 생략하자 두 모드 모두 누적 2·대기 2·신뢰 0이었다. 시험 종료 시 두 건 모두 정리해 대기 0을 확인했다. 사용자가 명시적으로 진행한 경우이며 자동 중복이나 자동 승인은 관측되지 않았다. 별도 other/M-pair.jsonl에서는 취소 후 다른 PC에 직접 요청하면 양쪽 대기 각 1, 원 PC 복귀 후 기존 확인 조건 유지다.

**구현 측과 범위.** handoff/ui/151-r12/pair/{Default,Direct}-pair.jsonl의 취소 후 1/1/0, 정리 후 승인 2/0/1과 일치한다. 구현팀과 같은 방식의 시험 도구를 활용해 별도 포트에서 재실행했다. 구현팀 설명상 취소 기록은 실행 중인 주소별 메모리다. 별칭과 재시작 후 동일성은 보장되지 않는다. 호스트 정리 여부는 사용자가 확인한다. 대기 시간이 지났다고 임의로 만료나 거절을 단정하지 않았다.

[Qt 접근 검사](captures/after/151-r12/access/)는 2모드 × 6언어(한국어·영어·히브리어·소라니·일본어·중국어 간체) × 2조건(기본 어둡게, 18px 밝게) × 8단계다. 독립 192행과 제출 access/ 192행을 별도 대조했다. 대화상자 24개에서 제목·설명·두 버튼이 노출되고 기본 취소 → Tab 새 요청 → Shift+Tab 취소 → Esc 페어링으로 복귀했다. 버튼 최소 48×44, 본문 아래 간격 최소 44, 나머지 168개 상태에 잘림 0이었다. 주입한 Qt 상태 검사이며 외부 스크린리더의 발화 검사는 아니다.

## 고정 장면별 점수

|UI|20점 만점|장면 근거|
|---|---:|---|
|시각 위계|19|B 계열 contain-1/Direct-960의 밝은 영상과 입력 띠가 분리된다. A 계열 probe/devices에서 주소·미배정·관리는 잘 구분되지만 상세에서는 화면 배정이 페어링보다 강하다.|
|그리드·여백|18|probe/layout의 지도와 우측 목록 시작선, 960·1280의 24·32 거터가 맞는다. M-retry 한국어 본문과 버튼 사이 73.4는 짧은 문구에서 넓다.|
|한글·아이콘·곡선|19|probe/start·devices와 access/Default-he-1의 제목 및 윤곽이 선명하다. 확대 RTL 주소는 LTR로 읽힌다. 960 하단 선택·입력 대상 글자가 상대적으로 작다.|
|색·상태·일관성|19|양 테마 대비 측정 통과. 포커스 선과 채움으로 선택을 구별한다. 취소에 초점이 있어도 라임색 진행 버튼이 먼저 보인다.|
|모션·전환|17|probe.log의 140ms와 저동작 0ms, repeat 12회 즉시·안정 프레임 일치. 대화상자·재접속의 전 프레임 간격과 물리 GPU 전환은 확인하지 못했다.|
|합계|92|시각 환산 36.8/40|

|UX|20점 만점|장면 근거|
|---|---:|---|
|탐색·학습|18|첫 화면 주소 초점 및 LAN 검색, 기기 검색 범위와 칸 번호가 보인다. 상세의 관리·배정과 페어링이 같은 줄에 밀집했다.|
|조작 효율|19|F5와 버튼이 같은 확인 절차로 모이고 Esc 이후 재탐색이 없다. 호스트 정리 확인은 직접 해야 한다.|
|입력 안전·상태 인지|19|수신 대조와 취소 기본 초점, 다른 PC 비노출 확인. 동시 다중 입력 대상까지 확대 해석하지 않는다.|
|오류 예방·복구|19|취소 직후 재시도 차단, 잘못된 주소 복구, cancel.log에서 양 모드 교환 취소·적용·되돌리기·재시작 후 별도 설정과 후속 기기 보존. 정리를 생략한 명시 진행은 대기 2건 가능.|
|접근성·키보드|18|Tab 왕복과 Esc, 설정 레일 후 Enter, 9면 목록 대안 확인. 실제 내레이터·OS 최대 확대 미검증.|
|합계|93|입력과 오류 예방의 근거는 같은 빌드에서 수집했다.|

### impeccable critique

|휴리스틱|4점 만점|판단|
|---|---:|---|
|상태 가시성|4|입력 띠, 연결 수와 취소 상태를 문자로 병기|
|현실 일치|4|이 PC와 호스트의 행위를 분리하고 대상 주소 제시|
|사용자 통제|4|Esc·취소·초점 복귀, 배치 복구|
|일관성|4|두 런처와 키·버튼 진입 결과 일치|
|오류 예방|4|기본 Enter가 취소이며 새 요청에는 명시적 선택 필요|
|기억 부담 완화|3|외부에서 어느 대기를 정리했는지 직접 기억해야 함|
|유연성·효율|4|F5, 포인터, 목록과 키보드 대안 제공|
|미니멀리즘|3|빈 칸 교환에서 바뀌지 않는 행까지 같은 화살표 반복|
|오류 진단·복구|4|미확정 서버 상태를 단정하지 않고 취소와 만료 확인 안내|
|도움말|3|호스트 종류별로 기존 대기를 확인할 위치는 제시하지 않음|
|합계|37|40점 만점|

### ui-ux-pro-max 고정 32항목

원순번과 제외 조건은 rubric.md로 고정했다. 관측한 장면에서 P 30, F 0, U 2다. U를 분모에 포함했다. 크기는 논리 단위다.

|원순번|판정|r12 근거|
|---|---|---|
|Process 1|P|confirmation focus modal feedback 검색 후 기본 초점과 복귀 실조작|
|Process 2|P|quick-reference 1~3의 접근·조작·성능 기준 대조|
|Process 4|U|앱 18px와 저동작 확인, OS 최대 글자 미검증|
|Process 5|P|measurements.txt 두 테마 별도 RGB 표본|
|Process 6|P|probe 트리에서 가시 조작부 44 미만 0, valid의 높이 19는 StaticText|
|Visual Quality 1|P|probe/devices의 기기·검색 선형 도형|
|Visual Quality 2|P|상단 아이콘 선 두께와 뒤로 화살표 일관|
|Visual Quality 4|P|focus/opt-hover 대비 opt-press 변화가 296×46 내부에 한정|
|Visual Quality 5|P|Main.qml의 accent·buttonInk·panel을 밝기별로 대조|
|Interaction 1|P|행·타일·옵션의 hover와 press 차이|
|Interaction 2|P|edge10·90 지도 44×118 이상, 목록 230×62, 확인창 최소 48×44|
|Interaction 3|P|공통 motion 140→0, repeat/fast와 stable 12쌍 일치|
|Interaction 4|P|다른 PC에서 기존 대기 중 버튼·F5 비활성, 요청 0|
|Interaction 5|U|Qt 이름·초점 검사, 실제 음성 출력 순서는 미검증|
|Interaction 6|P|영상 가장자리의 클릭·드래그 분리, 레일과 이웃 설정 독립|
|Light/Dark Mode 1|P|설정 기본 글자 대비 어두움 13.873, 밝음 17.453 대 1|
|Light/Dark Mode 2|P|설정 보조 7.270·7.922, 누른 행 보조 5.179·5.667 대 1|
|Light/Dark Mode 3|P|access/Default-ko-0·1에서 취소 테두리와 진행 채움 구분|
|Light/Dark Mode 4|P|같은 두 장의 감광 배경 RGB 29/30/31·139/140/138. 제목은 본문과 같은 13.873·17.453 대 1|
|Layout 1|P|960·1280의 헤더와 하단 명령 노출|
|Layout 2|P|scroll.log에서 레일 이동 후 화면 맞춤과 HDR이 고정 바 안쪽에 표시|
|Layout 4|P|probe.log 960과 1280 거터 24·32|
|Layout 5|P|확인창 폭 552, 안쪽 24, 버튼 간격 12|
|Accessibility 1|P|probe/start.tree 주소·검색 옆 장식 중복 노출 없음|
|Accessibility 2|P|selected.tree에 현재 칸 번호와 화면 이름|
|Accessibility 3|P|선택 상태 selected, popup.tree에 해상도 expanded, 대화상자 두 버튼 이름|
|Accessibility 4|P|bad.tree 주소 입력과 오류 설명이 같은 EditableText에 연결|
|Accessibility 5|P|입력 중·보기·선택됨 텍스트와 PIN 숨김 안내|
|Accessibility 6|P|18px 6언어 대화상자와 저동작 12회 검사|
|Accessibility 7|P|drag933 → Enter → Esc로 화면 맞춤 y183 복귀, Tab HDR y259|
|Accessibility 8|P|edge10·90에서 편집 중 조작 차단, 이후 지도와 목록 Press 가능|
|Accessibility 11|P|probe/bad에 오류와 초점 유지, 수정 후 valid 등록 관리 진입|

## r10 영상 입력 안전 회귀

[48장면](captures/after/151-r12/observed.csv) · [좌표별 픽셀과 수신](captures/after/151-r12/pixel-audit.csv) · [전체 실행](captures/after/151-r12/events.csv) · [캡처 점유](../handoff/design/capture-bindings.md)

두 CMD × 원본 비율·늘이기 × Qt 100·125·150·200% × 960×640·1280×840·최대화로 시험했다. 실제 송신기 한 개를 4분할 두 번째 칸 B에 연결하고 밝은 시험 영상의 실픽셀 경계를 찾았다. 각 실행 폴더의 M-edges.jsonl에 동작 시각과 세대, M-receiver.jsonl에 호스트 원문 이벤트가 있다. 공개 런처에 Windows 메시지로 입력했고 호스트는 시험용 수신 기록을 사용했다.

* 네 변과 모서리 내부 384회 모두 down/up 각 1회다. 송신 좌표와 기대치 오차는 264회 0, 120회 1픽셀이다. 한 픽셀 밖 384회에서 버튼 수신 0건이다. 960 원본 비율에서 추가로 경계와 바깥 1·2픽셀을 8세트 대조했다.
* 안에서 시작해 밖에서 끝낸 48회 모두 B 원 세대에서 해제 1회다. 밖에서 안으로 들어온 48회는 안쪽 이동 이벤트 512만 있고 버튼 513·514는 없었다. 원본 run.txt의 inward FAIL은 이동까지 0개로 요구한 부가 검사다. 이동 자체가 차단됐다고 해석하지 않는다.
* 16회씩 최소화 시 해제, 복귀 후 늦은 해제 무수신, Esc 후 정상 연결 해제, 재연결한 B 2세대에서 이전 up 무수신과 새 클릭 1쌍을 확인했다.
* **시간 분리 주의.** 최초 65ms 수집창에서 contain-1.25 Default 최대화의 up은 표본 마감 뒤 다음 동작 전 도착했다. 같은 배율 Direct 최대화와 contain-1.5 Default 1280은 내부 수신이 다음 외부 표본과 겹쳐 최초 귀속 불명이다. 세 실행은 원문을 보존하고 245ms로 간격을 늘려 전체를 다시 실행했다. summary.py는 이 세 조건에 slow-contain-1.25 및 slow-contain-1.5 결과만 채택했다. 채점한 16회는 모두 원문과 표본 열이 일치했다. events.csv의 전체 19회 중 rawEqual=False 한 건은 첫 Default 125%다. 따라서 0건은 분리 측정에서의 결과이며 최초 두 모호한 표본은 미검증이다.

## 잔여 위험과 개선

관측 S0·S1은 각각 0건이다. **S2 1건**은 [빈 칸 교환 미리보기](captures/after/151-r12/cancel-native/Direct-draft.png)에서 그대로인 02·03까지 ‘빈 화면 → 빈 화면’을 표시하는 문제다. 변경 전후 화면 ID가 다른 행만 화살표를 붙이고 01·04에는 이동 전후 번호를 함께 적으면 오른쪽 목록에서 비교가 쉬워진다. 하단 요약과 취소·복구는 유효하다.

재요청 안내는 취소 초점을 유지하고 ‘새 요청 시작’을 ‘이전 요청 정리 후 시작’처럼 바꾸면 사용자가 확인할 조건을 버튼에서도 볼 수 있다. host 정리를 생략할 수 있는 한계와 실행 중 주소별 기록 범위를 안내에 함께 적는 편이 좋다. 별칭·재시작, 다른 호스트의 만료 정책, 강제 단절, 여러 호스트의 동시 입력·수신, 물리 터치와 실제 OS 최대 글자·내레이터, 원어민 감수, GPU 프레임 일관성은 미검증이다. 이 결과로 해당 항목을 승인하지 않는다.
