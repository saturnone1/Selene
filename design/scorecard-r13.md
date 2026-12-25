# 151-r13 디자인 재심 · 2026-12-16 KST

**최종 승인 보류.** UI 90/100, UX 89/100, impeccable 35/40, ui-ux-pro-max 30/32(93.75%). 시각 환산 36/40. 관측 S0 0건, S1 0건, S2 3건이다. [고정 기준](rubric.md)의 UX 90점과 휴리스틱 36점에 미달했다. r12의 교환 화살표 문제는 해소됐다. 이번 보류 사유는 오류 후 복구, 확인창 안내의 언어, 긴 동명 기기 식별이다.

[독립 자료](captures/after/151-r13/) 아래 M은 Default 또는 Direct다. [제출 자료](../handoff/ui/151-r13/README.md)와 별도로 같은 고정 빌드의 두 CMD를 격리 데스크톱에서 임시 프로필 및 identity로 실행했다. 구현팀 도구 일부를 시험용으로 조정했고, 캡처와 호스트 관측은 별도 포트에서 새로 얻었다. Qt 트리는 패키지 QML과 엔진을 시험 브리지로 로드했다. r12는 이전 화면과 문구 비교에만 사용했다.

|[후보 대조](captures/after/151-r13/integrity.log)|SHA-256 일치, 매니페스트 3,140개 불일치 0|
|---|---|
|manifest.csv|0C7404654EFA6D9F043F4A3801EE51009F6E51FB2A995A2B3CFE961724C632FA|
|Main.qml|3E3E7BA46ADB3F83F7CE724EA997D46E66F2143B96562341F017B952907D0D94|
|moon151.dll|BAB7BF10ED31822D40F7B93370DBE300281FBA1DDF1BE00D933D19FEFD7BFBA0|

## 교환 장면과 r12 S2 해소

두 런처에서 960×640 지도 01·04 클릭 → 취소 → 우측 목록으로 같은 두 칸 선택 → 적용 → 되돌리기 순으로 검사했다. [진행 로그](captures/after/151-r13/layout.log)와 layout/M-{empty,mixed,same}.jsonl에서 초안·취소·목록 선택까지 파일 바이트가 같았다. 복구 후 배정과 등록 기기를 확인했다. 별도 cancel.log에서는 후속 등록·QHD·저동작 변경을 보존한 채 배치만 복원됐고 재시작 뒤에도 유지됐다.

|장면|실제 저장 순서, 적용 전 → 적용 후 → 복구|화면 및 Qt 이름|
|---|---|---|
|[빈 칸](captures/after/151-r13/layout/Default-empty-draft.png)|ABCD → DBCA → ABCD|01행 04 → 01, 04행 01 → 04. 02·03에는 번호와 빈 화면만 표시|
|[혼합](captures/after/151-r13/layout/Direct-mixed-list.png)|ABCD → DBCA → ABCD|빈 칸과 Studio 도착 위치가 구분됨|
|[동명](captures/after/151-r13/layout/Direct-same-draft.png)|ACBD → DCBA → ACBD|칸과 화면 ID가 다른 초기 배치. 두 주소 끝자리와 경로가 보임|

[트리 6개](captures/after/151-r13/tree/)에서 지도와 목록의 접근 이름이 일치했다. 실제 이동한 두 행만 예정 경로가 있고 동명은 두 주소 모두 포함한다. 구현팀 layout/의 6건과 같은 판정이다. 독립 동명 시험은 초기 순서를 달리했다.

## 페어링과 재시작

[Default 실측](captures/after/151-r13/alias/Default-pair.jsonl) · [Direct 실측](captures/after/151-r13/alias/Direct-pair.jsonl) · [모든 대조군의 상대 시각과 상태](captures/after/151-r13/recovery-summary.csv)

1. 127.0.0.1의 A 포트 38001에서 F5와 버튼을 반복하면 같은 PIN, 요청 1건이다. B 포트 38061 방문 중 A의 PIN이 숨겨지고 B 요청은 0이었다. 복귀하면 A의 같은 PIN이 보였다.
2. 로컬 취소 후 A의 숫자 포트 별칭 038001을 선택했다. F5 5회와 클릭 6회, Esc, 다시 클릭 5회와 취소 뒤 A 누적 1·대기 1·신뢰 0이었다. B에 직접 요청하면 B의 새 대기 1건만 추가됐다.
3. B도 취소한 뒤 같은 프로필로 다시 실행해 [별칭](captures/after/151-r13/alias/Default-restart-alias.png)과 [원 주소](captures/after/151-r13/alias/Direct-restart-confirm-button.png)를 각각 시험했다. 두 진입 모두 확인창만 열렸고 최초 초점은 취소였다. [Esc 복귀](captures/after/151-r13/alias/Direct-restart-alias-esc.png)와 취소 후 추가 전송이 없었다. 확인창은 호스트에서 이전 요청 취소 또는 만료를 확인할 것을 사용자에게 안내했다.
4. 양쪽 자연 만료 뒤 새 요청 시작을 명시적으로 누르자 A 누적 2·대기 1·신뢰 0이었다. 승인 한 번 뒤 대기 0·신뢰 1, A 확인 기록만 제거됐다. B의 기록과 사용자 필드는 유지됐다. 제출 alias/M-pair.jsonl과 일치한다.
5. keys-Default.log와 keys-Direct.log에서 주소 정규화 9개와 동일 identity를 쓰는 두 프로필의 순차 전환을 확인했다. pairReviewHosts 값은 정규 주소만 담았다. r12에 남지 않은 이력, DNS와 IP의 동일성은 추정하지 않는다. 동시 쓰기는 미검증이다.

PIN은 메모리에서 비교했다. [측정 기록](captures/after/151-r13/measurements.txt)에 대기 관련 PNG 50장 단색 처리 결과를 남겼다. 아래 사건 기록은 숫자를 포함하지 않는다.

## QA-022 추가 대조와 잔여 결함

[r11 독립 QA](../qa/phase2h-151-r11-report.md)는 재현 절차의 출처다. 아래는 r13 두 런처의 별도 호스트 관측이다. 대기 중 Esc는 뒤로 이동하며 대기 1건이 유지됐다. 다시 기기를 열면 같은 PIN이다. 재요청 확인창의 Esc는 새 요청을 보내지 않고 닫는다.

|독립 장면, 양쪽 동일|즉시 승인|후속 관측|
|---|---|---|
|control/ 최초 정상 취소와 호스트 정리, 두 번째 대기 중 창 종료 후 호스트 정리|새 요청 승인 성공|신뢰 1, 대기 0|
|recovery/ 최초 PIN 불일치, 두 번째 대기 중 창 종료, 이전 대기 유지|재시작 확인창에서 명시 진행 시 대기 2. 새 요청 승인 거부|기존 대기가 사라지고 만료 이벤트 후 신규 승인 성공|
|clean/ 같은 불일치 후 두 번째 요청을 호스트에서 명시 취소|대기 0 확인 후에도 새 승인 거부|즉시 한 번 더 진행해도 신뢰 0. 로그의 after-expiry는 대기 수 0 검사만 뜻하며 recovered도 단계명이다. 만료나 성공으로 세지 않았다.|
|timeout/ 같은 명시 취소 후 즉시 실패하고 실제 expired 이벤트를 기다림|양쪽 invalid registration, 신뢰 0|불일치 관측 약 29초 뒤 만료 이벤트를 받은 후 신규 승인 성공, 신뢰 1|

- **S2-1 오류 복구.** [실패 안내](captures/after/151-r13/clean/Default-approval-result.png)는 실패를 미완료로 표현해 거절·만료를 단정하지 않는다. 하지만 기존 요청을 취소한 뒤에도 같은 조치를 반복하도록 안내한다. 대기 0만으로 재승인 가능성을 판단할 수 없다. 반복 실패 시 “이전 요청을 이미 취소했다면 잠시 기다린 뒤 호스트에서 상태를 확인하고 다시 시도하세요”를 추가하고 Esc와 로컬 취소를 구분하라. 신뢰가 생기지 않고 만료 후 회복 가능하므로 국소 복구 문제로 판정했다. 이 호스트의 시간은 보편적인 대기 규칙이 아니며 프로토콜 원인은 미확정이다.
- **S2-2 확인창 번역 회귀.** [언어 비교](captures/after/151-r13/language.csv)에서 히브리어·소라니·일본어·중국어 간체 본문이 영어와 완전히 같다. 독립과 제출 각각 16/24건이다. r12 같은 네 언어는 현지어였다. [소라니 확대](captures/after/151-r13/access/Direct-ckb-1.png)에서는 제목과 버튼만 현지어다. Main.qml의 새 explanation 번역 키를 언어별 사전에 반영하고 RTL과 줄바꿈을 다시 확인하라.
- **S2-3 긴 동명 기기.** [추가 시험](captures/after/151-r13/long/Default-same-draft.png)에서 두 목적지 모두 ‘편집 작업…47989’로 줄고 하단에 ‘01 04’와 ‘04 01’이 중복된다. 경로와 현재 행을 대조하면 복구 가능하다. mappedName에서 동일 포트를 먼저 생략하고 주소 차이를 보존하라. 하단은 칸 번호를 한 번만 표시하고 전체 주소를 초점·호버로 제공하라. 두 런처의 DCBA → ACBD → DCBA 저장은 정상이다.

## 고정 배점

|UI|20점 만점|이번 후보의 장면 근거|
|---|---:|---|
|시각 위계|19|B 계열 contain-1/Default-960에서 밝은 실영상 아래 입력 띠가 분명하고 C 배치에서 이동 행만 강조된다. 확인창은 취소 초점보다 진행 채움이 강하다.|
|그리드·여백|18|960·1280의 24·32 거터와 지도·목록 시작선이 맞는다. 고정 폭 230의 목록은 동명 상세에 좁다.|
|한글·아이콘·곡선|18|probe/devices의 선형 아이콘과 제목은 선명하다. long/Direct-same-draft에서 하단 번호와 생략된 이름이 이어져 읽기 어렵다.|
|색·상태·일관성|18|두 테마의 누름·초점과 본문 대비는 충분하다. 네 언어의 본문만 영어로 바뀌어 정보 위계가 끊긴다.|
|모션·화면전환|17|140ms·저동작 0ms, repeat 12쌍 일치. 재실행과 화면 복귀는 확인했으나 물리 GPU 전 프레임은 미측정이다.|
|합계|90|시각 환산 36/40|

|UX|20점 만점|이번 후보의 장면 근거|
|---|---:|---|
|탐색·학습|18|A 기기 행과 검색 범위, C 교환 경로는 명확하다. 대기 중 Esc가 취소와 다름을 배우려면 재진입이 필요하다.|
|조작 효율|18|F5·버튼 공통 경로와 목록 교환이 효율적이다. 호스트 정리와 긴 이름 확인은 왕복이 필요하다.|
|입력 안전·상태 인지|19|영상 경계 수신과 취소 기본 초점, 별칭·재시작 보호, 다른 PC PIN 비노출 확인. 다중 호스트 동시 입력은 제외했다.|
|오류 예방·복구|16|자동 중복은 막고 되돌리기는 배치만 복구한다. clean과 timeout에서 안내대로 취소한 후에도 즉시 실패가 반복됐다.|
|접근성·키보드|18|Qt에서 6개 언어의 초점 왕복과 지도·목록 이름 확인. 외부 발화와 OS 최대 글자는 검증하지 못했다.|
|합계|89|기준 90 미달|

### impeccable critique

|휴리스틱|4점 만점|근거|
|---|---:|---|
|상태 가시성|4|입력 띠·연결 수·호스트 대기 가능성 표시|
|현실 일치|4|클라이언트 취소와 호스트 정리 구분|
|사용자 통제|4|Esc 복귀와 명시 진행, 교환 취소·복구|
|일관성|3|현지어 제목 아래 영어 안전 안내|
|오류 예방|4|별칭과 재시작에도 추가 요청 전 확인|
|기억 부담 완화|3|긴 동명 주소를 상호 대조해야 함|
|유연성·효율|4|키·버튼 및 지도·목록 대안 모두 작동|
|미니멀리즘|3|이동한 행만 강조했으나 긴 하단 요약에 번호 중복|
|오류 진단·복구|3|호스트 정리 후 반복 거부를 구별하지 못함|
|도움말|3|Esc와 로컬 취소의 차이, 반복 실패 후 다음 행동 설명 부족|
|합계|35|기준 36 미달|

### ui-ux-pro-max 고정 32개

P 30, F 0, U 2. U를 분모에 포함했다. 크기는 논리 단위다. [접근성 표본](captures/after/151-r13/access/)은 2모드 × 6언어 × 2조건 × 8단계 총 192행이다. 제출 access의 24행은 그중 대화상자에 해당한다. 속성에 이름이 노출되는지와 번역이 적합한지는 별도 판정했다.

|원순번|판정|독립 근거|
|---|---|---|
|Process 1|P|대화상자 초점 이동·복귀 지침을 alias와 Qt에서 대조|
|Process 2|P|quick-reference 1~3의 대비·조작·동작 시간 확인|
|Process 4|U|저동작과 앱 18px 검사, OS 최대 글자 미검증|
|Process 5|P|measurements.txt에 두 테마 RGB 별도 기록|
|Process 6|P|probe 트리에서 44 미만 가시 조작부 0. valid의 높이 19는 StaticText|
|Visual Quality 1|P|probe/devices에서 검색·기기 도형 확인|
|Visual Quality 2|P|상단 선형 아이콘과 뒤로 화살표 일관|
|Visual Quality 4|P|focus/opt-hover와 opt-press의 변화가 296×46 내부에 한정|
|Visual Quality 5|P|Main.qml 공통 accent·buttonInk·panel과 두 테마 대조|
|Interaction 1|P|옵션·행·타일의 눌림 변화|
|Interaction 2|P|9면 지도 최소 44×118, 목록 230×62, 확인 버튼 최소 48×44|
|Interaction 3|P|probe.log 공통 motion 140→0ms. repeat/fast와 stable 12쌍 일치|
|Interaction 4|P|A 대기 중 B 버튼·F5 요청 0. 비율 편집 중 지도 비활성|
|Interaction 5|U|Qt 이름과 초점은 확인, 실제 내레이터 순서 미검증|
|Interaction 6|P|영상 외부 시작과 내부 드래그 구분, 레일·설정 조작 독립|
|Light/Dark Mode 1|P|설정 기본 글자 대비 어두움 13.873, 밝음 17.453 대 1|
|Light/Dark Mode 2|P|설정 보조 7.270·7.922, 누른 행 보조 5.179·5.667 대 1|
|Light/Dark Mode 3|P|access/Default-ko-0·1에서 취소 테두리와 진행 채움 구별|
|Light/Dark Mode 4|P|실배경 감광 RGB 29/30/31·139/140/138, 제목은 기본 글자와 같은 대비|
|Layout 1|P|960·1280의 헤더와 하단 조작부 노출|
|Layout 2|P|scroll.log에서 이동 후 화면 맞춤·HDR이 고정 바 안쪽에 표시|
|Layout 4|P|probe.log 거터 24→32|
|Layout 5|P|확인창 폭 552, 내부 24, 버튼 간격 12|
|Accessibility 1|P|probe/start.tree의 검색·주소 장식 중복 없음|
|Accessibility 2|P|tree/M-same의 칸·화면과 전체 두 주소 대체 이름|
|Accessibility 3|P|선택 상태와 popup.tree의 expanded, 확인창 제목·두 버튼 노출|
|Accessibility 4|P|bad.tree에서 주소와 오류 설명을 같은 입력에 연결|
|Accessibility 5|P|보기·입력 중·예정 및 경로 문자 병기|
|Accessibility 6|P|18px 밝은 조건을 포함해 168개 상태 잘림 0, 확인창 본문 하단 여유 최소 44|
|Accessibility 7|P|drag933 → Enter → Esc 화면 맞춤 y183 복귀, Tab HDR y259. 확인창 Tab·Shift+Tab·Esc 정상|
|Accessibility 8|P|edge10·90의 목록 Press와 지도 선택, layout의 목록 교환|
|Accessibility 11|P|bad에서 잘못된 값과 오류·초점 유지, 수정 후 valid 진입|

## 영상 입력 안전 회귀와 한계

[장면 48개](captures/after/151-r13/observed.csv) · [픽셀과 수신](captures/after/151-r13/pixel-audit.csv) · [수신 대조](captures/after/151-r13/events.csv) · [프로세스](captures/after/151-r13/processes.csv)

Default·Direct × 원본 비율·늘이기 × Qt 100·125·150·200% × 960×640·1280×840·최대화. 시험 호스트 한 대의 송신 영상을 4분할 B에 연결해 밝은 영상의 경계를 픽셀에서 구했다. 전용 데스크톱에서 Windows 메시지로 조작하고 각 동작 뒤 160ms를 두었다. 16개 실행의 M-edges.jsonl과 M-receiver.jsonl 원문이 전부 일치했다.

- 네 변·모서리의 안쪽 클릭 384회는 각각 down/up 1쌍이다. 264건은 기대 좌표와 일치하고 120건은 1픽셀 차이다. 바로 바깥 384회는 버튼 수신 0건이다. 원본 비율 960에서 경계와 바깥 1·2픽셀도 8세트 확인했다.
- 내부에서 외부로 끈 48회는 원 세대 B에서 각각 1회 해제됐다. 외부에서 내부로 진입한 48회는 이동 512만 수신했다. 기록의 inward FAIL은 이동까지 금지하는 부가 조건으로, 이동 자체는 차단되지 않았다. 버튼 513·514는 0건이다.
- 최소화 시 단일 해제, 복귀 후 늦은 해제 0, Esc 후 정상 재연결과 새 세대에서 이전 up 0, 새 클릭 1쌍을 각 16회 확인했다. 전체 버튼 down/up 각 488개다.

**미검증**은 강제 단절·여러 호스트의 동시 수신, 물리 터치와 GPU 프레임 간격, Windows 전역 최대 글자와 실제 내레이터, 다른 호스트의 만료 정책·원어민 검수, 동일 프로필 동시 쓰기다. 이번 동선의 디자인 판단에만 사용한다.
