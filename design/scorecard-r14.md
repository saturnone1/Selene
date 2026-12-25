# 151-r14 독립 디자인 재심

2026-12-16 KST · [고정 기준](rubric.md) · [독립 시험](captures/after/151-r14/) · [구현팀 제출](../handoff/ui/151-r14/README.md)

**디자인 기준 합격. QA-022 즉시 재승인 실패는 미해결이다.** UI 92/100, UX 91/100, impeccable 37/40, ui-ux-pro-max 30/32(93.75%), 시각 환산 36.8/40. 확인한 디자인 결함은 S0 0건, S1 0건, S2 2건이다. r13의 세 고정 장면에서는 안내와 식별이 개선됐다. 이 판정으로 기능 QA나 출고를 승인하지 않는다.

## 후보와 관측 범위

[실측 해시](captures/after/151-r14/integrity.log)에서 매니페스트 3,140개 경로의 불일치 0건을 확인했다. 대상은 builds/151-r14/Moonlight다. 별도 표시가 없는 증거 경로는 design/captures/after/151-r14 기준이며 M은 Default 또는 Direct다. 각 CMD를 전용 Windows 데스크톱에서 격리 프로필과 identity로 실행했다. 구현팀 도구 일부를 별도 시험 경로에 맞게 조정했다. 실제 런처 관측과 패키지 QML을 시험 브리지에서 읽은 Qt 관측을 구별했다. r13은 비교 장면에만 사용했다.

|파일|SHA-256|
|---|---|
|handoff/ui/151-r14/manifest.csv|10D3A9C18FC7F2022A48A5751675DAD639280AB3F3E9F08DA36C55D94F72116D|
|Main.qml|509A4B279934082E32333AB4660F406CE11F51308065DE5D74AFF49E0BDE9786|
|moon151.dll|BAB7BF10ED31822D40F7B93370DBE300281FBA1DDF1BE00D933D19FEFD7BFBA0|

## r13 S2-1 · 복구 안내 해소, 실제 즉시 승인 실패 유지

[대기 화면](captures/after/151-r14/recovery/Default-pending.png)에서 Esc는 뒤로 이동하고 취소는 이 PC의 대기를 끝내며 호스트에는 남을 수 있다고 설명한다. 대기 중 Esc로 PIN이 숨겨지고 호스트 대기 1건은 유지됐다. 돌아와 같은 PIN을 메모리에서 비교했다. 명시 취소 후에는 PIN이 사라졌다. 재시도 **확인창**에서 Esc는 요청을 보내지 않고 페어링 버튼으로 돌아갔다. 확인창의 기본 초점은 취소였다.

[실제 등록 거부 화면](captures/after/151-r14/clean/Direct-approval-result.png)은 미완료 사실을 밝히고 이미 정리한 경우 잠시 후 호스트를 확인하고 페어링과 새 요청 시작을 직접 선택하라고 안내한다. 대기 0을 승인 가능으로 해석하지 않으며, 클라이언트 종료 오류나 특정 거절 원인·남은 시간을 단정하지 않는다. r13에서 정리된 요청의 취소를 다시 권하던 문제는 해소됐다.

### 독립 호스트 시험

[시각·대기·신뢰 요약](captures/after/151-r14/recovery-summary.csv)과 각 폴더 M-pair.jsonl을 대조했다. 승인 입력은 해당 시험 호스트에만 보냈다. 신뢰는 격리 클라이언트의 인증서 수이고 등록 성공은 호스트 enrolled도 확인했다. PIN 원문과 요청 ID는 기록하지 않았다.

|각각 두 런처에서 재현한 조건|호스트·클라이언트 결과|
|---|---|
|control/ 정상 취소·호스트 정리 → 두 번째 대기 중 창 종료 → 호스트 정리 → 재시작 승인|대기 0에서 새 요청 승인 성공, 신뢰 1|
|recovery/ 최초 PIN 불일치 → 두 번째 대기 중 창 종료 → 기존 요청 유지 → 명시 진행|대기 2에서 새 승인 거부, 대기 1·신뢰 0. 만료 후 새 승인 성공|
|clean/ 불일치 후 두 번째 대기를 호스트에서 직접 취소|대기 0 확인 후에도 즉시 승인과 추가 재시도 거부, 신뢰 0. after-expiry는 대기 수만 확인한 단계이고 recovered도 결과가 아닌 단계 이름이다.|
|timeout/ 같은 정리 후 실패 → 호스트 expired 이벤트까지 기다림|불일치 관측 후 Default 6.269초·Direct 8.384초에 invalid registration. 만료 이벤트는 각각 29.005초·29.006초, 새 등록 성공은 30.623초·30.530초였다.|
|alias/ 로컬 취소 후 포트 38001 → 038001 → 동일 프로필 재시작|F5와 버튼 반복·Esc·취소 뒤 A 누적 1. 다른 PC에서 A의 PIN 노출과 최초 추가 요청 0. 두 호스트 만료 후 A 새 승인 1, 대기 0·신뢰 1. B 확인 기록 유지.|

**판정 경계.** [r11 엔진 분석](../handoff/engine/pair-r11/README-ko.md)과 [timeline.csv](../handoff/engine/pair-r11/timeline.csv)의 registration_refused 6건은 이전 빌드의 관측이다. 승인 대기열과 이전 인증 단계가 따로 남는 현상은 메모리 시험에서 확인됐다. r14 동일 DLL에서 새 요청 수신 후 등록 거부를 재현했으나 해당 바이너리의 내부 분기와 개별 원인은 미확정이다. 이 시험의 expired를 모두 XML 408로 분류하지 않았으며 일반적인 30초 대기 규칙도 도출하지 않았다. [r11 QA](../qa/phase2h-151-r11-report.md)의 실패 판정은 유지한다.

구현팀 guidance/는 연결을 받지 않는 포트의 실패 화면이며 승인 시험이 없었다. 독립 guidance/도 같은 방법으로 문구를 확인했고 별도 실호스트 시험의 한국어 오류 패널과 픽셀을 대조했다. 두 런처의 clean·recovery·timeout 6장 모두 (24,194)부터 (936,278) 직전까지 동일했다. 문구 일치는 실패 원인이 같다는 증거가 아니다.

## r13 S2-2 · 번역 회귀 해소

[언어별 문구](captures/after/151-r14/language.csv)에서 비영어 언어가 영어 본문과 일치한 사례는 r13의 16/24에서 r14 독립 0/24, 제출 0/24로 바뀌었다. [히브리어](captures/after/151-r14/access/Default-he-0.png)와 [소라니](captures/after/151-r14/access/Direct-ckb-1.png)는 제목·본문이 오른쪽에서 시작하고 주소·포트의 순서가 유지됐다. 일본어와 중국어 간체도 재요청 설명과 실패 후 행동이 현지어였다. 언어의 자연스러움은 별도 검수 대상이다.

- **실행본**에서 한국어·영어·히브리어·소라니·일본어·간체 × 어두운 16px·밝은 18px × 두 런처 × 확인·실패의 [48장](captures/after/151-r14/guidance/)을 확보했다. [본문 영역 대조](captures/after/151-r14/compared.csv)에서 양 모드 24쌍과 각각의 제출본이 일치했다. 주소와 주변 메뉴는 본문 픽셀 비교에서 제외했다.
- **Qt 검사**는 access/ 192행이다. 확인창 24개에서 제목·설명·버튼 노출, 취소 → Tab 새 요청 → Shift+Tab 취소 → Esc 원위치, 최소 48×44와 본문 하단 여유 44 이상을 확인했다. 나머지 168개 대기·취소 등 상태에서 잘림 0건이었다. [구현팀 언어표](../handoff/ui/151-r14/language.csv)의 접근 이름과 실제 외부 스크린리더 발화는 구별한다.

## r13 S2-3 · 두 기기 식별 해소

[960 주소](captures/after/151-r14/layout_long/Default-hosts-960-draft.png)와 [960 포트](captures/after/151-r14/long_tree/Direct-ports-960-draft.png)에서 같은 이름 ‘편집 작업실 Desktop’에 대해 같은 포트면 192.0.2.155와 198.51.100.155, 같은 호스트면 :47989와 :47999가 보인다. 하단 번호는 양쪽 한 번씩만 나온다. 01·04에만 출발과 도착을 표시했다.

- [실행 기록](captures/after/151-r14/compare.log)에서 960×640·1280×840 × 주소·포트 × 두 CMD의 8건 모두 지도 초안과 취소·목록 재선택까지 원본 바이트를 유지했다. 적용·복구는 DCBA → ACBD → DCBA이고 배정은 동일했다. 제출 자료는 README에서 지정한 최종 layout/을 사용했다. 초기 좌표 오류가 있었던 long/은 제외했다.
- [Qt 호버](captures/after/151-r14/long_tree/Default-hosts-960-hover.png)와 [Tab](captures/after/151-r14/long_tree/Default-hosts-960-tab.png)의 전체 주소 툴팁은 8쌍 모두 같은 픽셀이었다. 지도와 목록의 이동 버튼 4개에 두 주소가 모두 포함됐다. [긴 DNS 초안](captures/after/151-r14/extra/Default-dns-960-draft-focus.png)에서도 초점 시 양쪽 전체 주소를 볼 수 있었다. 실제 CMD의 포인터 메시지만으로 툴팁을 확정하지 않았다.
- layout/의 빈 칸·혼합·동명 6건과 layout_tree/의 접근 이름을 재검사했다. cancel.log에서 후속 기기·QHD·저동작을 보존한 채 배치만 되돌리고 다시 열었다.

## 잔여 디자인 결함

1. **S2 · 주변 관리 메뉴 미번역.** [일본어 실패](captures/after/151-r14/guidance/Default-ja-dark-failure.png)와 [간체 확인](captures/after/151-r14/guidance/Direct-zh_cn-light-confirm.png) 뒤에 Status, Apps, Pane 01 · Assign, Manage, Check host가 영어로 남는다. 특히 호스트 확인 안내와 연결된 Check host부터 같은 언어 키로 통일하고 18px에서 버튼 폭을 재검사한다.
2. **S2 · 같은 이름 세 대에서 최초 축약명 충돌.** 두 대 시험에 north.example.test를 추가하면 [실제 Direct 02와 04](captures/after/151-r14/three/Direct-three-960-tab10.png)가 모두 studio-fl…로 보인다. 첫 번째 동명 상대와만 비교해 나머지 두 주소의 차이가 빠진다. Tab으로 전체 주소를 확인할 수 있고 [둘을 교환할 때](captures/after/151-r14/three/Default-three-960-draft.png)는 eleven과 twelve가 구분된다. Main.qml의 peerAddress와 mappingLabel에서 같은 이름의 후보 전체에 대해 구분되는 최소 문자열을 고르고, 충돌 시 현재 전체 주소 툴팁을 유지한다.

## 새로 채점한 고정 지표

|UI|20점 만점|관측 근거|
|---|---:|---|
|시각 위계|19|B 계열 contain-1/Direct-960의 밝은 영상과 라임 입력 띠가 분리된다. 배치 경로가 행 맨 앞에 놓인다. 확인창은 기본 취소 초점보다 새 요청 채움이 강하다.|
|그리드·여백|18|24·32 거터와 C형 지도·오른쪽 목록 상단이 맞는다. 고정 폭 230에서 긴 DNS는 툴팁에 의존한다.|
|한글·아이콘·곡선|19|probe/devices의 검색·기기 아이콘과 대기 안내 두 줄이 명료하다. 960 교환 행의 현재 주소는 상대적으로 작다.|
|색·상태·일관성|18|두 테마에서 누름·초점과 입력 상태가 구분된다. 현지어 안내 바로 옆의 영어 관리 명령이 일관성을 낮춘다.|
|모션·화면전환|18|probe.log 140ms와 저동작 0ms, repeat 12쌍 일치. 초점 툴팁은 즉시, 호버는 지연 뒤 노출된다. 실제 GPU 프레임 간격은 미측정이다.|
|합계|92|시각 환산 36.8/40|

|UX|20점 만점|관측 근거|
|---|---:|---|
|탐색·학습|19|첫 주소 초점과 A 기기 검색, 대기 중 Esc·취소 설명이 보인다. 일부 관리 명령 번역이 남는다.|
|조작 효율|18|F5와 버튼 재진입, 지도와 목록 교환이 같은 결과다. 세 동명 기기에서는 추가 탐색이 필요하다.|
|입력 안전·상태 인지|19|다른 PC의 PIN 격리, 별칭·재시작 보호, 영상 경계 수신을 확인했다. 여러 호스트 동시 입력은 미검증이다.|
|오류 예방·복구|17|호스트 상태를 단정하지 않으며 실패 후 다음 행동이 보인다. 즉시 승인 실패와 사용자가 직접 호스트 상태를 확인해야 하는 부담이 남는다.|
|접근성·키보드|18|확인창 내 왕복, 접근 이름, 배치 목록 초점, 설정 스크롤 복귀가 작동한다. 외부 발화와 전역 최대 글자는 미검증이다.|
|합계|91|90 이상|

### impeccable critique

|휴리스틱|4점 만점|판단 근거|
|---|---:|---|
|상태 가시성|4|입력 띠, 연결 수, 로컬과 호스트의 대기 구별|
|현실 일치|4|호스트 조치와 이 PC의 취소를 구분하는 문장|
|사용자 통제|4|취소 기본 초점과 Esc 복귀, 교환 취소·되돌리기|
|일관성|3|일본어·간체 관리 명령 영어 혼용|
|오류 예방|4|재시작과 포트 별칭에서도 명시 진행 전 요청 미발생|
|기억 부담 완화|3|세 동명 호스트의 축약명 중복으로 추가 대조 필요|
|유연성·효율|4|키보드·포인터·목록·지도 대안|
|미니멀리즘|4|이동 행에만 경로 표시, 주소와 포트 중 구별되는 쪽으로 요약|
|오류 진단·복구|3|미확정 원인은 단정하지 않으나 재시도 가능한 시점은 알기 어려움|
|도움말|4|Esc·취소 의미, 정리 후 행동, 주소 툴팁이 해당 조작 위치에 표시|
|합계|37|36 이상|

### ui-ux-pro-max 고정 32항목

P 30, F 0, U 2. U도 분모에 포함했다. [측정 기록](captures/after/151-r14/measurements.txt)의 대기 관련 PNG 50장에 대해 숫자 영역이 단색임을 재확인했다. 크기는 논리 단위다.

|원순번|판정|관측 근거|
|---|---|---|
|Process 1|P|모달 초점 지침과 확인창 키보드 실험 대조|
|Process 2|P|quick-reference 1~3의 대비·조작·전환 확인|
|Process 4|U|저동작·앱 18px 검사, OS 최대 글자 미검증|
|Process 5|P|설정·누른 행을 밝고 어두운 두 조건에서 각각 측정|
|Process 6|P|probe 가시 조작부 44 미만 0. valid 높이 19는 StaticText|
|Visual Quality 1|P|probe/devices와 상단의 선형 도형|
|Visual Quality 2|P|상단 아이콘과 상세 뒤로 화살표 일관|
|Visual Quality 4|P|focus/opt-hover와 opt-press 차이가 296×46 내부로 한정|
|Visual Quality 5|P|Main.qml의 공통 panel·accent·buttonInk와 양 테마 대조|
|Interaction 1|P|행·옵션·타일의 눌림 표현 변화|
|Interaction 2|P|9면 지도 최소 44×118, 목록 230×62, 확인창 버튼 최소 48×44|
|Interaction 3|P|motion 140→0ms와 repeat 즉시·안정 프레임 12쌍 일치|
|Interaction 4|P|다른 PC 페어링 비활성 중 요청 0, 비율 편집 중 지도 차단|
|Interaction 5|U|Qt 초점·이름 확인, 외부 내레이터 발화 순서 미검증|
|Interaction 6|P|레일 인접 조작 및 영상 경계의 눌림·드래그 구분|
|Light/Dark Mode 1|P|설정 본문 어두운 13.873, 밝은 17.453 대 1|
|Light/Dark Mode 2|P|설정 보조 7.270·7.922, 눌린 행 보조 5.179·5.667 대 1|
|Light/Dark Mode 3|P|access/Default-ko-0·1에서 취소 테두리와 진행 채움 구별|
|Light/Dark Mode 4|P|감광 배경 RGB 29/30/31과 139/140/138, 제목은 본문과 같은 대비|
|Layout 1|P|960·1280 명령과 헤더 노출|
|Layout 2|P|scroll.log에서 끝으로 이동한 후 화면 맞춤과 HDR이 고정 바 안쪽에 표시|
|Layout 4|P|probe.log의 960·1280 거터 24·32|
|Layout 5|P|확인창 폭 552, 안쪽 24, 버튼 사이 12|
|Accessibility 1|P|probe/start.tree에서 주소·검색 장식 중복 없음|
|Accessibility 2|P|long_tree의 칸·화면과 전체 주소 대체 이름|
|Accessibility 3|P|selected 상태와 popup.tree의 expanded, 두 확인 버튼 접근 이름|
|Accessibility 4|P|bad.tree 주소와 오류 설명이 같은 입력에 연결|
|Accessibility 5|P|입력 중·보기·예정 문자, 출발·도착 번호 병기|
|Accessibility 6|P|18px 조건 포함 168개 상태 잘림 0, 저동작 반복 확인|
|Accessibility 7|P|drag933 → Enter → Esc 후 화면 맞춤 y183, Tab HDR y259. 모달 복귀 정상|
|Accessibility 8|P|edge10·90의 목록 Press 및 지도 선택, 실제 목록 교환|
|Accessibility 11|P|bad의 값·오류·초점 유지와 수정 후 valid 진입|

## r10 영상 입력 안전 회귀와 미검증

[48개 장면](captures/after/151-r14/observed.csv) · [픽셀별 수신 대조](captures/after/151-r14/pixel-audit.csv) · [원문 일치](captures/after/151-r14/events.csv) · [캡처 바인드](../handoff/design/capture-bindings.md)

두 CMD × 원본 비율·늘이기 × Qt 100·125·150·200% × 960×640·1280×840·최대화로 재심했다. 밝은 실시간 시험 영상 한 개를 4분할 두 번째 칸 B에 연결했다. 격리 창에 Windows 메시지를 보내고 표본마다 해제 후 160ms를 두었다. 각 실행의 M-edges.jsonl과 호스트 M-receiver.jsonl이 16회 모두 일치했다.

- 네 변과 모서리 안쪽 384회는 각각 down/up 한 쌍이다. 기대 좌표와 264회 일치하고 120회는 1픽셀 차이다. 바로 바깥 384회는 버튼 수신 0건이다. 원본 비율 960의 경계와 바깥 1·2픽셀을 8세트 추가 확인했다.
- 내부 시작 드래그 48회 모두 B 원 세대에서 1회만 해제됐다. 외부 시작 후 안으로 들어온 48회는 이동 512만 수신했다. 원본 inward FAIL은 이동까지 0건을 요구한 부가 검사다. 실제 버튼 513·514는 수신되지 않았다.
- 최소화 시 단일 해제, 복귀 후 늦은 해제 0건, Esc 후 정상 연결 해제와 재연결, 새 세대에서 이전 up 0건과 새 클릭 한 쌍을 각각 16회 확인했다. 전체 버튼 down/up 각각 488건이다.

**미검증**은 강제 단절, 여러 호스트의 동시 입력 수신, 물리 터치와 GPU 프레임 간격, Windows 전역 최대 글자·실제 내레이터, 원어민 검수, 다른 호스트의 만료 정책과 개별 거절 원인, 같은 프로필의 동시 쓰기다. 숫자 포트 외 DNS와 IP의 동일성이나 기록이 없는 과거 이력은 추론하지 않았다.
