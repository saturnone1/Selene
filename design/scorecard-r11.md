# Moonlight 151-r11 독립 디자인 재심 · 2026-12-16

**검증 범위에서 디자인 합격.** UI 92/100(시각 환산 36.8/40), UX 91/100, impeccable 37/40, ui-ux-pro-max 30/32(93.75%, P30 F0 U2). **S0 0건, S1 0건, S2 1건.** 로컬 취소 직후 이전 요청을 정리하지 않고 다시 시작하면 호스트에 대기 요청이 두 개 남을 수 있다. 전체 출고 기능 QA는 별도다.

## 후보와 증거 범위

[고정 기준](rubric.md)으로 두 CMD를 새로 실행했다. 아래 상대 경로의 기준은 [독립 실행 폴더](captures/after/151-r11/)이며 M은 Default 또는 Direct다. builds/151-r11/Moonlight의 SHA-256을 시작 전 확인했고 [매니페스트 3,140개 파일](captures/after/151-r11/integrity.log)의 불일치는 0건이었다.

- handoff/ui/151-r11/manifest.csv FFABC694E5ECA394F549D4D7943578E7AF22A8AC4BAD4C13D7C1DE5BEF0321BC
- Main.qml 617D43D00D57D296954003E0629A3F3270F6C0388CF38B4EB73214FA972E29ED
- moon151.dll BAB7BF10ED31822D40F7B93370DBE300281FBA1DDF1BE00D933D19FEFD7BFBA0

실제 CMD는 별도 Windows 데스크톱과 임시 프로필·identity에서 실행했다. UI팀의 시험 도구를 심사 폴더에 복사해 출력과 포트를 분리하고 추가 동선을 검사했다. 실행과 측정은 독립적이나 공통 하네스의 한계가 있다. Qt 오프스크린 시험은 패키지 QML·DLL과 검사 브리지의 관측이다. 대기 중 PIN은 메모리에서만 비교하고 화면 저장 전에 가렸다. 전체 대기 캡처 26장의 가림 영역을 단색으로 확인했다. 보고 자료에는 PIN이나 그 해시를 넣지 않았다.

## 페어링 · 두 진입점 독립 실측

[Default](captures/after/151-r11/pair/Default-pair.jsonl)와 [Direct](captures/after/151-r11/pair/Direct-pair.jsonl)에서 각각 원래 호스트의 누적 요청 5개, 다른 호스트 0개였다. 아래 단계는 동일한 960×640 장면이다. 신뢰 수는 시험 identity에 생성된 인증서 파일 수다.

|단계|두 런처 관측|화면·로그|
|---|---|---|
|대기 중 재진입|첫 F5 후 자동 반복을 포함한 5묶음과 연속 클릭 6회 뒤 동일 PIN, 누적 1·대기 1. 페어링 버튼 초점 유지|pair/M-pending, pending-f5, pending-button. [초점 테두리 측정](captures/after/151-r11/measurements.txt) 102픽셀씩|
|다른 PC 상세 → F5·버튼 → 복귀|이전 PIN과 취소 버튼 숨김, 다른 PC에 요청 0. 대기 중인 PC 버튼으로 돌아가면 같은 PIN과 초점|M-other, pending-return|
|로컬 취소|호스트 대기 1·신뢰 0. 로컬 취소와 서버 잔류 가능성을 나눠 알리고 이전 요청 취소 또는 만료 대기 후 새 요청을 안내|M-cancelled|
|호스트에서 명시적 거절|두 번째 요청 후 대기 0·신뢰 0. PIN이 사라지고 미완료와 복구 안내 표시|M-not-completed, host-event declined|
|창 닫기와 자연 만료|세 번째 요청을 둔 채 닫자 대기 1·신뢰 0, 호스트 만료 뒤 대기 0. 재실행 후 네 번째 요청은 창을 연 채 만료, PIN 숨김과 신뢰 0|close, host-expiration, expired-open, M-expired|
|새 명시 승인|다섯 번째는 별도 요청. 반복 클릭은 같은 요청을 유지했다. 승인 뒤 호스트 enrolled·대기 0·신뢰 1|new-explicit-approval, paired. 완료 문구는 별도 cleanup/M-complete.png에서 확인|

두 모드에서 각각 거절과 만료 캡처의 RGB 차이가 없었다. 실제 사유는 호스트 이벤트로만 판별했다. 화면은 ‘페어링을 완료하지 못했습니다’라고 알리며 만료 시간을 정하거나 거절·PIN 오류로 단정하지 않았다. pair/M-approved는 보수적인 가림 처리로 성공 문구도 덮였으므로 문구 판정에 사용하지 않았다.

**S2 · 취소 후 즉시 재요청.** [Default](captures/after/151-r11/immediate/Default-pair.jsonl)와 [Direct](captures/after/151-r11/immediate/Direct-pair.jsonl)에서 로컬 취소 후 이전 호스트 요청을 정리하기 전 F5를 누르자 서로 다른 대기가 2개였다. 다시 F5를 눌러도 2개를 유지했다. 두 번째 로컬 취소 뒤에도 호스트 대기 2·신뢰 0이며 시험 호스트에서 둘 다 정리했다. 새 명시 요청에서 발생해 대기 중 중복 전송과 구분했다. 무단 신뢰 생성이나 다른 기기 전송은 없었다. 별도 cleanup/M-pair.jsonl에서 이전 요청 정리 → F5 → 새 승인으로 대기 0·신뢰 1을 확인했다. 취소 직후 첫 재시도에만 이전 요청 정리 여부를 확인하도록 권고한다. 확인할 수 없는 호스트 상태를 자동으로 완료 처리하거나 고정 시간으로 잠그지 않는다.

**접근성.** access-M.log와 large-M.log에서 기본 테마 및 밝은 테마 18px, 모드 2개, 한국어·영어·히브리어·소라니어·일본어·중국어 간체, 각 5단계로 총 120표본을 확인했다. 대기·재진입·복귀에서 접근 이름은 하나, 다른 기기·취소 후에는 0개였다. 반복 후 pair 호출 1회, 취소 후 페어링 초점 복귀, 안내 잘림 0건, 확대 상태 버튼 최소 폭 52·높이 44였다. 외부 스크린리더 검증은 별도다.

**구현 측 근거.** [UI 보고](../handoff/ui/151-r11/README.md)와 [두 런처 기록](../handoff/ui/151-r11/pair/)의 요청 수·노출·신뢰 변화가 독립 기본 동선과 일치했다. 구현 측 6개 언어 30표본은 독립 분모에 더하지 않았다. 취소 직후 바로 재시작하는 추가 시험과 이전 요청을 먼저 정리하는 대조 시험은 이번 심사의 별도 실행이다.

## 영상 입력 안전 회귀

별도 영상 시험에서 실제 루프백 호스트 1대, B 칸, 640×360 영상, 절대 마우스와 왼쪽 버튼으로 검사했다. 두 CMD × 비율 유지·채우기 × QT_SCALE_FACTOR 100·125·150·200% × 960×640·1280×840 요청 및 최대화 = [48장면](captures/after/151-r11/observed.csv)이다. 각 실영상의 네 변과 네 모서리에서 관측한 마지막 안쪽과 바로 바깥쪽을 시험했다.

- [픽셀 대조 768개](captures/after/151-r11/pixel-audit.csv)에서 안쪽 384건은 각 누름·해제 1회, 원격 위치 오차 최대 1px였다. 바깥 384건은 이동·누름·해제 모두 0건이다. 예를 들어 contain-1/M-edges.jsonl의 960-regression에서 (882,129)는 두 모드 모두 무수신이었다.
- 안에서 밖으로 끈 48회는 기존 B 세대에서 해제 각 1회였다. 반대 방향 48회는 버튼 수신 0건이며 내부 위치 이동만 있었다. M-run.txt의 inward FAIL은 위치 이동까지 0을 요구한 검사기 표시다. 시작점이 외부인 원격 버튼 누름은 없었다.
- 최소화와 Esc 16회씩에서 기존 세대 해제 각 1회, 복원 및 정상 재연결 뒤 지연 해제 수신 0건이다. 새 클릭은 정상 수신했다. [16개 원본 수신 대조](captures/after/151-r11/events.csv)에서 M-edges.jsonl 표본을 순서대로 합친 결과가 M-receiver.jsonl과 전부 같았다. 세대는 단일 활성 세션의 trace와 대조했다.
- [포트 및 자식 프로세스](../handoff/design/capture-bindings.md)는 제어 37701, UDP 36720/36721과 36724/36725로 분리했다. r09-capture.exe는 검사 래퍼의 이름이다. 페어링 시험에서는 영상 캡처를 사용하지 않았다.

## UI 및 UX · 각 20점

|UI|점수|장면 근거|
|---|---:|---|
|시각 위계|18|pair/M-pending의 대기 줄과 취소가 분리된다. 상단의 배정 버튼이 대기 중에도 가장 강하게 보인다|
|그리드·여백|18|probe/start의 2열과 cancel-native/Direct-draft 지도·목록은 정렬된다. 좁은 창의 동작 버튼은 밀집한다|
|한글·아이콘·곡선|19|rail-native의 한글 보조색과 선형 아이콘, 밝은 테마 확대 안내 6개 언어가 영역 안에 표시된다|
|색·상태·일관성|19|두 테마 누름과 흰 초점선, 영상 밖 입력 띠가 구별된다|
|모션·화면전환|18|motion/early·middle·settled, repeat 저동작 12회 초기·안정 RGB 동일. 물리 패널 지연 미측정|

|UX|점수|장면 근거|
|---|---:|---|
|탐색·학습|19|다른 기기에서 원래 대기로 돌아가는 경로와 취소 후 다음 행동이 보인다|
|조작 효율|18|F5와 버튼이 기존 요청을 유지한다. 호스트 대기를 직접 정리하는 번거로움이 있다|
|입력 안전·상태 인지|19|다른 기기 노출 차단, 명시 승인과 영상 경계 확인|
|오류 예방과 복구|17|미완료 안내와 복구 성공, 즉시 재시작의 잔여 요청 S2|
|접근성·키보드|18|모드별 초점 복귀, 설정 Enter와 Tab, 접근 트리 확인. 실제 내레이터 미검증|

## impeccable critique · 37/40

|항목|점수|근거|
|---|---:|---|
|상태 가시성|4|대기·로컬 취소·미완료·완료 구분|
|현실 일치|4|이 PC와 호스트에서 해야 할 일을 분리|
|사용자 통제|4|취소와 원래 대상 복귀, 교환 취소·복구|
|일관성|4|F5와 클릭이 두 런처에서 같은 요청 유지|
|오류 예방|3|다른 대상은 차단하나 취소 직후 대기가 겹칠 수 있음|
|기억 부담 완화|3|다른 PC 안내에 원래 요청 대상 이름이 없어 복귀 후 확인 필요|
|유연성·효율|4|키·버튼·목록·수치 입력 대안|
|미니멀리즘|3|대기 중 배정과 앱 목록이 함께 강조됨|
|오류 진단·복구|4|근거 없는 실패 사유를 피하고 실제 복구 절차를 제공|
|도움말|4|대기 중 닫기 영향과 미완료 다음 단계가 해당 위치에 보임|

## ui-ux-pro-max · 고정 32개

|원순번|판정|이번 실행의 근거|
|---|---|---|
|Process 1|P|form submission status feedback focus error 지침 검색 및 실화면 대조|
|Process 2|P|접근·터치·성능 기준을 초점·사이즈·전환에 적용|
|Process 4|U|앱 18px·저동작 검사, OS 최대 글자 미검증|
|Process 5|P|두 테마 settings·row-press 픽셀 별도 측정|
|Process 6|P|probe 가시 조작 대상 44 미만 0. valid.tree 높이 19 한 개는 조작 없는 StaticText|
|Visual Quality 1|P|probe/start와 기기 행의 선형 아이콘|
|Visual Quality 2|P|공통 상단 탐색과 이전 화살표|
|Visual Quality 4|P|focus/opt-hover와 opt-press 차이 296×46 내부|
|Visual Quality 5|P|Main.qml panel·buttonInk·accent와 테마별 상태 줄|
|Interaction 1|P|row-held·opt-held의 pressed, tile-press 색 변화|
|Interaction 2|P|edge10·90 지도 최소 44×118, 목록 230×62, 확대 페어링 버튼 52×44 이상|
|Interaction 3|P|probe.log 140→0ms와 저동작 12회|
|Interaction 4|P|pair/M-other에서 비활성 페어링 버튼과 F5의 요청 0|
|Interaction 5|U|Qt 접근 상태만 확인, 실제 내레이터 순서 미검증|
|Interaction 6|P|영상 밖 클릭과 내부 드래그, 레일·인접 버튼 분리|
|Light/Dark Mode 1|P|설정 본문 13.873·17.453대 1|
|Light/Dark Mode 2|P|설정 보조 7.270·7.922, 행 누름 5.179·5.667대 1|
|Light/Dark Mode 3|P|테마별 윤곽과 패널 구분, 대기·복귀 초점선|
|Light/Dark Mode 4|P|probe/popup과 light-popup의 감광 및 선택 체크|
|Layout 1|P|960 대기·분할과 1280 wide의 헤더·명령 노출|
|Layout 2|P|pair/M-other의 복귀 버튼과 안내 분리|
|Layout 4|P|probe.log 960·1280 거터 24·32|
|Layout 5|P|공통 간격 4의 배수, 상태 줄 내부 여백 16|
|Accessibility 1|P|probe/start.tree 가시 장식 아이콘 중복 없음|
|Accessibility 2|P|selected.tree의 칸 번호와 상태 이름|
|Accessibility 3|P|접근 PIN 이름 개수 및 popup.tree expanded, selected 상태|
|Accessibility 4|P|bad.tree 주소 입력명·오류 설명|
|Accessibility 5|P|대기와 입력 상태를 문자로 병기|
|Accessibility 6|P|large-M의 앱 글자 18px와 저동작 repeat|
|Accessibility 7|P|scroll/drag933 화면 맞춤 y183, Enter 후 Esc 복귀·Tab HDR y259|
|Accessibility 8|P|edge10·90 수치 입력·Enter·목록·Press|
|Accessibility 11|P|probe/bad에서 값과 안내 유지, valid에서 수정 진행|

## 미검증

외부 스크린리더·OS 전역 최대 글자, 다른 호스트의 만료 정책과 언어별 원어민 검수, 강제 통신 단절 후 상대 입력 상태, 물리 터치·별도 GPU·여러 실제 PC의 동시 전환, 전체 출고 기능 QA는 이번 합격 범위에 넣지 않았다. 이전 빌드 점수는 이월하지 않았다.
