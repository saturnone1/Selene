# 151-r20 최종 디자인 심사

**검증한 범위에서 디자인 승인 가능. UI 95/100, UX 95/100, impeccable 38/40, ui-ux-pro-max 29/32(90.625%). S0 0건, S1 0건, S2 2건.** 두 주 점수와 체크리스트 모두 최소 통과점에 있어 다음 변경에는 재검사가 필요하다. [고정 기준](rubric.md)의 5×20과 분모를 유지하고 이번 UI·UX 합격선은 각각 95로 적용했다. 별도 시각 환산은 38/40이다.

## 후보와 증거 구분

[매니페스트](../handoff/ui/151-r20/manifest.csv) SHA256 `7578DFD51D31893A42D9495C67DDF275E87408D67784C33F14D29BE606A4AF37`을 시작 전 대조했다. [독립 재해시](captures/after/151-r20-final/hash.log)에서 배포 파일 3,140개가 일치했다. Main.qml `81D6D0ACC42BE6C29FB09F366AE1AF831D9A48629D3F0481CD5B50D3D12C8C48`, moon151.dll `A7921B9485C464155C2A2B04CDCD7478FB7EC607112D5BD2B75F10650890C52E`.

아래 상대 파일명은 [독립 실측 폴더](captures/after/151-r20-final/) 기준이다. Default.cmd와 Direct.cmd를 전용 비대화형 Windows 데스크톱에서 임시 profile·identity로 실행했다. 소프트웨어 렌더링과 창 메시지를 사용했다. 실제 송수신은 별도 Sunshine 시험 호스트와 합성 시험 창에서 관측했다. [점유표](captures/after/151-r20-final/capture.csv)와 [인계 기록](../handoff/design/capture-bindings.md)에 프로세스·제어·UDP·UTC를 기록했다. probe와 scroll만 패키지 QML과 DLL을 로드한 Qt 오프스크린 보조 검사다. 초기 계측 도구 의존성 오류와 확장 키 플래그 없는 Home 시험은 판정에서 제외했다. 정상 재실행 기록은 keycheck와 probe다.

## 점수와 95점 개선안 대조

[이전 개선안](improvements-95.md)의 항목별 차이를 보기 위해 r19 점수를 병기했다. r20은 아래 현행 관측으로 별도 채점했다.

|UI 각 20|r19→r20|현행 근거와 감점 사유|
|---|---:|---|
|시각 위계|19→19|four/Default-split-active에서 밝은 영상 위 B만 라임, C는 선택선과 상태어. 작은 통계가 한 줄로 줄었지만 영상 일부를 덮는다.|
|그리드·여백|18→19|960×640에서 목록 9행과 이동 양쪽이 동시에 보인다. 44 높이와 4 간격으로 428을 사용한다. 지도 자체에는 긴 이름 구분이 남는다.|
|한글·아이콘·곡선|18→19|scale의 ko 100%, en 125%, ja 150%, he 200%와 four의 14px 통계에서 글자·곡선·아이콘 선명. 긴 이름은 지도에서 과도하게 축약된다.|
|색·상태·일관성|19→19|두 테마 보조문 대비와 입력 표시는 양호하다. 현재 칸과 배정 대상 칸의 관계는 설명이 부족하다.|
|모션·전환|17→19|본문 09의 윤곽과 하단 배경이 실제로 이어지고 저동작 표본은 정착 상태와 동일하다. 실영상에서는 전환 직후 이전 화면 한 표본이 있고 물리 주사율은 측정하지 않았다.|
|**UI**|**91→95**|**+4**|

|UX 각 20|r19→r20|현행 근거와 감점 사유|
|---|---:|---|
|탐색·학습|18→19|기기 이름·주소·현재 칸 및 현지어 검색을 유지한다. 다른 칸에 배정하는 이유는 추론해야 한다.|
|조작 효율|18→19|정방향 Tab 33→2, 09 전체 이름에 스크롤 0회. 비슷한 이름은 옆 목록 대조가 필요하다.|
|입력 안전·상태 인지|20→20|두 호스트 세대별 교환·복구 10표본, 양쪽 4세션 B 단독 입력, 경계 바깥 무수신과 전경 거부를 직접 확인했다. 시험 범위에 한정한다.|
|오류 예방·복구|19→19|페어링 중복 억제, 앱 교체 승인 전 보존, 일괄 삭제 기본 취소 확인. 승인한 삭제는 되돌릴 수 없다.|
|접근성·키보드|17→18|Home·Enter, 미리보기 취소 후 09 복귀, 상세 복귀와 레일 뒤 보이는 초점을 확인했다. 실제 낭독과 시스템 최대 글자 증거는 없다.|
|**UX**|**92→95**|**+3**|

### P0 해소 · 01↔09 명령과 수신

[Default 수신](captures/after/151-r20-final/hosts/Default-host.jsonl) · [Direct 수신](captures/after/151-r20-final/hosts/Direct-host.jsonl) · [01 활성](captures/after/151-r20-final/hosts/Default-new1-active.png) · [복구 후 09](captures/after/151-r20-final/hosts/Direct-back9-active.png). 하단 선택·연결 해제·재연결·입력 해제의 번호와 이름을 타일, 저장 배치, selected/active와 대조했다. 수신기 D는 시험 창 이름이며 해당 기기의 칸 ID는 I다.

|양 런처 각각|선택·명령|실제 단독 수신|
|---|---|---|
|before1|01 A|A 37701 세대 1|
|new1|01 I|D 37881 세대 2|
|new9|09 A|A 세대 1|
|back1|01 A|A 세대 1|
|back9|09 I|D 세대 2|

각 표본에 F9 뒤 클릭 513/514와 J 256/257이 한 쌍씩 해당 수신기에만 도착했다. 배치 변경이 세대를 바꾸지 않았다. [집계](captures/after/151-r20-final/review.log). r19의 번호 오인 S1 후보는 이 경로에서 해소됐다. 연결 해제·재연결 버튼은 표시를 대조했고 각 버튼 실행에 따른 세대 교체는 별도 미검증이다.

**350ms 이전 독립 추가 시험.** frames에서 버튼을 놓은 뒤 목표 0·25·50·80·120·165·210·260·315ms의 각 캡처를 400ms 표본과 비교했다. 실제 시작·완료는 frames-Default.log와 frames-Direct.log다. [영역별 RGB 비교](captures/after/151-r20-final/compare.log)의 세 글자는 하단, 01, 09 영역 순이며 Y는 동일하다. [초기 화면 발췌](captures/after/151-r20-final/early.png)에서 Default 분할 0~13ms는 이전 배치, 25~42ms는 01 I 명령과 01 I 타일이다. Direct 되돌리기 0~14ms는 이전 목록, 50~86ms는 복원된 01 A다. 분할 01의 배경색 변화는 120ms 목표 표본에서 정착했다. 양쪽 new1·new9·back1·back9에서 하단은 첫 표본부터 정착본과 같았다. 새 칸과 이전 명령의 혼합은 관측되지 않았다. 캡처 사이 모든 표시 프레임까지 보장하지 않는다.

### P1·P2 해소와 잔여 마찰

- [교환·취소·삭제·입력 비교](captures/after/151-r20-final/layout.png). 양쪽 모두 09 클릭 → 확장 Home → Enter → Tab 1회 취소 → 2회 적용. Esc는 저장을 바꾸지 않고 출발 09로 복귀했다. 다시 Enter → Home → Enter → Tab 두 번 → Enter로 I…A 저장, 되돌리기로 A…I 복원. keycheck.log와 keycheck/*-cancel.png 참조. mix.log의 마우스 도착 선택도 같은 순서로 적용했다. 전체 경로를 키보드로만 시작한 시험과 구분한다.
- [좁은 미리보기](captures/after/151-r20-final/nine/Default-preview9.png)에서 09→01, 01→09만 화살표가 있고 02~08은 그대로다. [비율 편집](captures/after/151-r20-final/ratio/Direct-ratio.png)은 32 크기 중립 손잡이와 44 조작 영역을 분리했다. 10·90% 극단값 전수는 이번에 생략했다.
- [독립 픽셀 비교](captures/after/151-r20-final/review.log)에서 분할 본문 y≥78은 일반 Default 59·101ms, Direct 58·106ms에 09 근방만 정착본과 다르고 각각 191·198ms에 일치했다. reduced는 첫 19·25ms부터 이후 모든 표본이 각 최종본과 일치했다. nine.log, reduced.log 참조.
- [상세](captures/after/151-r20-final/unique/Direct-ko-detail.png)에서 편집실 D·현재 칸 01과 127.0.0.1:37904를 함께 표시했다. [Esc 복귀](captures/after/151-r20-final/unique/Direct-ko-back.png)는 검색 D와 결과 행 초점 유지. Default도 동일했다. scale의 Desktop 표본은 D가 앱명에도 들어가므로 단일 이름 판정에는 unique의 Photo 조건만 썼다.
- [언어 대조](captures/after/151-r20-final/locales.png)와 [추가 표본](captures/after/151-r20-final/screens.png)에서 일본어 PC 찾기·추가·관리·기본 배치, 히브리어 모두 새로고침과 명령 검색을 확인했다. 히브리어 메뉴는 RTL, 주소 숫자는 LTR이다. F10은 Direct의 명령 검색과 Default의 설정 진입을 구분했다. r19의 두 S2는 지정 표본에서 해소됐다.

### 회귀와 교차 근거

- [경계 원본](captures/after/151-r20-final/edges/Default-observed.jsonl). Default 125% contain 최대화 2560×1369에서 실제 영상 x1436~2369, y101~626. 네 변·네 모서리 안쪽 8점은 각 1쌍, 바로 밖 8점과 잔류 17회는 수신 0. y233의 x2369는 수신, x2370은 무수신이다.
- four/*-four.jsonl과 *-events.jsonl에서 양 런처 모두 C 선택 중 B만 키와 클릭 각각 한 쌍, A·C·D는 빈 파일이다. 설정 및 Esc에서 활성은 비었다. raw/Direct-observed.jsonl은 전경 거부 뒤 rawMouse=false, 활성 공란, 이벤트 0이다.
- pair/*-pair.jsonl에서 양쪽 모두 취소 후 포트 앞 0 별칭과 재시작·연타·확인 취소까지 기존 요청 1개, 신뢰 0. 자연 만료 뒤 명시 재요청과 승인으로 누적 2, 대기 0, 신뢰 1이다. PIN은 보고에서 제외했다.
- switch/*-app-state.jsonl에서 currentgame=0인 시험 호스트의 앱 교체 전·확인·Esc·버튼 취소·재확인 5단계 동안 Desktop, 세대 1, 프로필 SHA256, PID(Default 38328, Direct 52572)가 유지됐다. storage/*-check.jsonl에서 A 01 유지·C 02 복원과 되돌리기, B·D 두 개 삭제 및 복구 불가 고지, 기본 Enter·Esc·버튼 취소 보존, 승인 후 A·C만 남음을 확인했다.
- **구현팀 제출** [README](../handoff/ui/151-r20/README.md)의 B 09→01 후 C 선택에도 B만 수신, UIA의 복사 버튼 80×44, 1·2회 Tab과 저동작 한 번 변경은 별도 관측이다. 감속 영상은 시각 대조용이고 시간은 [표본 JSON](../handoff/ui/151-r20/observed-body-change-ms.json)과 독립 기록을 구분했다.
- **별도 기능 QA** [phase3d](../qa/phase3d-151-r20-delta-report.md)와 [수신표](../qa/runs/phase3d/input.csv)의 4회 합계 B 16쌍·C 8쌍·A 0, 약 350ms 뒤 UIA 일치와 방향이 같다. 독립 수신 횟수에 합산하지 않았다.

## impeccable critique

|휴리스틱|/4|근거|
|---|---:|---|
|1 상태 가시성|4|연결 수·선택·입력·전경 거부가 구별됨|
|2 현실 대응|3|현재 칸과 배정 대상의 관계 설명 부족|
|3 사용자 제어|4|Esc 복귀·교환 취소·복원|
|4 일관성|4|시험 언어의 현지어 명령과 현재 칸 일치|
|5 오류 예방|4|승인 전 보존·삭제 기본 취소·외부 클릭 차단|
|6 기억보다 인식|3|지도 안에서 공통 접두사만 남음|
|7 유연성과 효율|4|두 단계 Tab과 지도·목록 경로|
|8 미니멀한 구성|4|통계 한 줄과 중립 손잡이|
|9 오류 진단과 회복|4|주소 보존과 재승인, 전경 거부 안내|
|10 도움말과 문서|4|비율 입력 대안·교환 예고·삭제 영향과 다음 행동 제공|

## ui-ux-pro-max 고정 체크리스트

P는 관측 범위에서 통과, U는 미검증이다. [Qt 검사](captures/after/151-r20-final/probe.log), [초점 기록](captures/after/151-r20-final/scroll.log), [색상·크기 실측](captures/after/151-r20-final/review.log)을 함께 사용했다.

|원순번|판정|r20 근거|
|---|---|---|
|Process 1 관련 검색|P|ux-check.txt 키보드·모션 규칙 검색|
|Process 2 핵심 규칙 검토|P|대비·목표·초점·저동작 실측|
|Process 4 저동작·시스템 최대 글자|U|저동작 확인, OS 최대 미확인|
|Process 5 다크 독립 대비|P|어두운 설정 본문 13.87 대 1|
|Process 6 터치 목표·안전영역|P|화면상 44 목표와 하단 여백, 물리 터치는 별도|
|Visual 1 이모지 대체|P|상단 도형 아이콘, 방향 기호|
|Visual 2 일관된 아이콘|P|두 테마 같은 탐색 도형·정렬|
|Visual 4 누름 이동 없음|P|probe/row-hover·row-press 같은 행 위치|
|Visual 5 의미 색 토큰|P|입력 띠와 선택 테두리 구분|
|Interaction 1 누름 피드백|P|row-held.tree pressed와 배경 변화|
|Interaction 2 조작 크기|P|probe의 표시·활성 버튼과 필드 44 미만 없음, divider 44|
|Interaction 3 공통 시간|P|일반 140, 저동작 0 토큰|
|Interaction 4 비활성|P|목적지가 없을 때 교환 적용 비활성|
|Interaction 5 스크린리더 순서·이름|U|Qt 이름 확인, 실제 내레이터 미확인|
|Interaction 6 조작 충돌|P|외부 8점 무수신, 레일 뒤 Enter 대상 일치|
|Dark 1 주 문자|P|설정 13.87·17.45 대 1|
|Dark 2 보조 문자|P|설정 7.27·7.92, 누른 행 5.18·5.67 대 1|
|Dark 3 윤곽·상호작용|P|outline과 패널 대비 4.33·6.52 대 1|
|Dark 4 모달 배경|P|popup·light-popup 배경 감광과 전면 분리|
|Layout 1 안전영역|P|960 하단 명령과 09 행 노출|
|Layout 2 고정 막대|P|스크롤 뒤 설정 헤더와 초점 분리|
|Layout 4 반응 여백|P|960에서 24, 1280에서 32|
|Layout 5 간격 체계|P|4단위 목록 간격과 12 지도 간격|
|Accessibility 1 장식 제외|P|start·selected 트리에서 장식이 별도 조작 대상으로 노출되지 않음|
|Accessibility 2 대체 이름|P|layout.tree의 현재 칸·이름|
|Accessibility 3 상태 전달|P|selected.tree의 선택됨과 selected 속성|
|Accessibility 4 필드 안내|P|bad.tree에서 입력 필드와 오류 설명 연계|
|Accessibility 5 색 외 표시|P|입력 중·선택됨 상태어|
|Accessibility 6 저동작·동적 글자|U|앱 18 및 Qt 36 표본, OS 연동 미입증|
|Accessibility 7 초점 가림|P|레일 후 화면 맞춤에 복귀, Tab으로 HDR 이동|
|Accessibility 8 드래그 대안|P|지도 Home·Enter 및 목록 교환, 비율 직접 입력 안내|
|Accessibility 11 오류 보존|P|bad.txt에서 잘못된 주소 ??? !!! 유지|

## 결함과 미검증

S0·S1은 검증 표본에서 발견하지 않았다. 남은 S2는 다음 두 건이다.

1. **9면 지도 내 식별.** nine/Default-preview9에서 아홉 이름이 모두 ‘색 보정 편…’이다. 오른쪽 목록과 하단 두 이름으로 구별할 수 있다. 타일 이름만 Text.ElideMiddle 또는 끝 문자 보존 축약을 적용하고 01·09의 A/I가 동시에 읽히는지 확인한다.
2. **배정 대상 설명.** unique/Direct-ko-detail에서 ‘편집실 D · 현재 칸 01’과 ‘화면 04에 배정’이 함께 나온다. 현재 배치와 선택 칸은 실제로 다르며 번호 계산은 맞다. 버튼을 ‘선택한 04에 배정’으로 바꾸고 대상 이름도 초점 설명에 넣는다.

물리 WM_INPUT 등록·이동·해제, 실제 전경 복귀, 물리 키 유지와 호버 전환, 실제 터치·내레이터·OS 최대 글자, 원어민 품질, 외부 실장비, 강제 단절·방화벽·장시간 손실은 미검증이다. 사용자 데스크톱과 공유 클립보드에 접근하지 않았고 주소 복사도 실행하지 않았다.

**최종 판정.** 이 해시의 두 런처는 검증한 디자인 범위에서 각 95점과 두 보조 기준을 충족했다. 교환 후 명령 번호와 실제 수신이 일치했고 기존 중대 결함 후보는 해소됐다. 실장비 검증과 미확인 환경의 출고 판단은 소유자에게 남는다.

