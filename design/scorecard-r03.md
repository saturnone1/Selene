# Moonlight 151-r03 독립 재심 · 고정 32개 항목

**불합격. 21/32 통과(65.625%), 실패 6, 미검증 5.** r02는 14/32(43.75%)였다. 통과율은 21.875%p 올랐으며 기준 90%에는 8개가 더 필요하다. 기존 rubric.md에서 제외한 7개는 그대로 제외했고 미검증은 분모에 남겼다. 이번 점수는 요청한 ui-ux-pro-max 체크리스트다.

|r02 → r03|통과 P|실패 F|미검증 U|
|---|---:|---:|---:|
|기존 P 14|13|1|0|
|기존 F 16|7|5|4|
|기존 U 2|1|0|1|
|합계|21|6|5|

기존 F에서 P로 바뀐 항목은 Interaction 3, Layout 2·4, Accessibility 2·4·7·11이다. 기존 U 중 장식 노드 제외는 Qt 트리에서 확인했다. OS 최대 글자는 U를 유지했다. 새로 확인한 밝은 테마의 일반 설정값 대비 때문에 Light/Dark Mode 2는 P에서 F로 바뀌었다. F→U는 개선 완료를 뜻하지 않는다.

## 후보 고정과 검증 범위

- 후보는 E:/Moonlight-QML-151/builds/151-r03/Moonlight다. 표의 **H**는 매 행에 동일하게 적용하는 manifest.csv SHA-256 **609329F79FBC0D088495441B2ACD04A29851EB0FB19DB55CE2C4855E7839838A**이다.
- Main.qml SHA-256 **DD3AD988039C3DA3CEE1B3512CE0D0CAFF53E7848853EBACD3E165F69EE4C063**. moon151.dll SHA-256 **42B29279B21BA2ABB7AE4BE0269E61343514705ECFA94A52060DD0F906EE2418**. Moonlight.exe SHA-256 **BD8BCAD444321CCB5DFF7E3639D08D040CB8E96B8B4CF5353519D1F16D109620**.
- 점검 도중 같은 경로의 QML이 교체됐다. 초기 해시의 결과를 배제하고 최종 해시에서 재실행했다. 제출 매니페스트의 3,176개 파일을 전수 대조했으며 불일치 0건이다. hash.csv, metrics.txt, 각 시험의 *-end.txt가 근거다. review-32.csv의 32행도 전부 H를 가리킨다.
- 아래 독립 증거는 [pin1](captures/after/151-r03/pin1/) 기준이다. UI 표시는 [구현팀 인계 폴더](../handoff/ui/151-r03/) 기준이다. 각 행의 첫 근거는 구현팀 review-32.csv에 기재된 파일 또는 위치다. 뒤의 파일은 독립 측정 또는 별도 대조 자료다.
- Default.cmd와 Direct.cmd는 전용 Windows 데스크톱에서 각각 --profile <전용 폴더>/workspace.json 및 --identity-dir <전용 폴더>/identity로 실행했다. 양쪽 모두 교환을 되돌려도 이후 등록과 QHD·저동작이 유지됐고 재시작 후 JSON도 같았다. verified-run.log 및 verified-native/의 before·after·restart와 UI undo.log가 일치한다.
- 세부 조작은 별도 프로세스의 QtTest, UI 브리지 사본과 패키지 QML·DLL, 독립 프로필, 소프트웨어 렌더링을 사용했다. Qt 접근 인터페이스는 해당 프로세스에서만 켜고 창부터 재귀 탐색했다. Windows 전역 설정은 바꾸지 않았다. 실제 OS 최대 글자, Windows 내레이터 발화·탐색, 물리 터치와 12px 분할선의 최소 터치 충족은 미검증이다.

## 원문 순서별 독립 판정

원문 영역별 순번을 유지한다. P는 해당 조건의 관측 범위에서 통과, F는 반례 재현, U는 판정에 필요한 증거 부족을 뜻한다. 비율은 상대휘도 대비이며 좌표와 크기는 논리 단위다.

|영역·원문 순번|원문 항목|r02|r03|재현·관측 및 제출 근거와의 차이|구현 근거 / 대조 증거|해시|
|---|---|---|---|---|---|---|
|Process 1|Ran only searches relevant to the interface, such as `"keyboard focus modal" --domain ux` for modal keyboard behavior|P|**P**|심사 범위 검색을 keyboard focus modal로 제한해 초기와 같은 기준을 재적용했다.|UI tree-second-menu.json / process.txt|H|
|Process 2|Reviewed `quick-reference.md` §1–§3 (CRITICAL + HIGH) as a final pass|P|**P**|quick-reference §1~3의 대비·상태·입력·렌더링을 아래 실측과 대조했다.|UI tree-tab-scroll.json / process.txt, metrics.txt|H|
|Process 4|Verified behavior with **reduced-motion** enabled and **Dynamic Type**/largest system text size|U|**U**|앱 글자 크게 3회로 18px 상한, 동작 줄이기 true, motion 0ms 확인. 프로세스 글꼴 36px 주입은 화면을 바꾸지 못했다. OS 최대 글자 설정은 보류한다.|UI ui-nine.png / probe-run.log, probe/maxfont.png, probe/appfont36.png|H|
|Process 5|Checked dark mode contrast independently (never assume light-mode values carry over)|P|**P**|흑연 패널 본문 13.87, 보조 7.27, 입력 띠 14.96 대 1을 재계산했다.|UI Default-studio.png / probe/settings.png, metrics.txt|H|
|Process 6|Confirmed all touch targets ≥44pt and no content hidden behind safe areas|F|**U**|버튼·지우기·필드 44 이상은 확인했다. 구현 측 221개 집계는 분할선과 스크롤바 제외다. 12px 경계와 전체 물리 터치는 보류한다.|UI tree-layout.json / probe/layout.txt, probe/bad.txt, UI tree-layout.json|H|
|Visual Quality 1|No emojis used as icons (use SVG instead)|P|**P**|첫 화면·설정·타일의 장식과 조작 이미지는 SVG다. 이모지 대체 없음.|UI ui-welcome.png / probe/start.txt, probe/settings.txt|H|
|Visual Quality 2|All icons come from a consistent icon family and style|P|**P**|탐색·검색·지우기와 방향 아이콘의 선과 색 변형이 같은 SVG 계열이다.|UI ui-settings.png / probe/bad.png, map/nine.png|H|
|Visual Quality 4|Pressed-state visuals do not shift layout bounds or cause jitter|P|**P**|1면 버튼 누름의 변화 영역은 (24,78)~(68,122) 44×44 내부다. scale 1, 주변 픽셀 차이 없음.|UI Main.qml / Hit / press/button-hover.png, press/button-press.png, press-metrics.txt|H|
|Visual Quality 5|Semantic theme tokens are used consistently (no ad-hoc per-screen hardcoded colors)|F|**F**|outline·focusColor·pressedFill은 공통화됐다. 팝업 #303436, 타일 #2b2f31, 일반 상태별 개별 색과 밝은 모드 대비 문제가 남았다.|UI Main.qml / app / Main.qml 7~24·379~390·741 이후, probe/light-popup.png|H|
|Interaction 1|All tappable elements provide clear pressed feedback (ripple/opacity/elevation)|F|**F**|행·타일·버튼은 눌림 변화와 pressed 상태가 있다. 해상도 목록 1920×1080을 100ms 누른 화면은 hover와 픽셀 차이 0이었다. 놓으면 값이 바뀌었다.|UI Main.qml / Hit / metrics.txt, press-metrics.txt, press/choice-press.png, press.log|H|
|Interaction 2|Touch targets meet minimum size (>=44x44pt iOS, >=48x48dp Android)|F|**U**|1면 44×44, 주소 306×44, 지우기 44×44, 팝업 항목 296×46. 12×183 및 666×12 경계는 별도 대상이다. 키 대안과 물리 터치 충족은 구분했다.|UI tree-error.json / probe/layout.txt, probe/bad.tree, probe/popup.tree|H|
|Interaction 3|Micro-interaction timing uses shared, platform-appropriate tokens and remains responsive in context|F|**P**|헤더와 버튼이 공통 140ms를 사용한다. 동작 줄이기에서 0ms로 바뀌며 분할 전환 직후와 200ms 이미지가 일치한다.|UI Main.qml / motion / probe-run.log, probe/motion0.png, probe/motion200.png, metrics.txt|H|
|Interaction 4|Disabled states are visually clear and non-interactive|P|**P**|빈 주소에서 등록을 클릭해도 page 0 유지. 비활성·opacity 0.39, 입력 후 활성화된다.|UI ui-welcome.png / extra/disabled.tree, extra.log, probe/bad.png|H|
|Interaction 5|Screen reader focus order matches visual order, and interactive labels are descriptive|F|**U**|Qt 트리의 주요 이름과 Tab 이동은 확인했다. Windows 내레이터 발화 순서와 배경 항목 차단은 미검증이다. 해상도 Dialog 이름은 ‘ 선택’으로만 노출됐다.|UI tree-split.json / probe/popup.tree, extra.log, UI tree-tab-scroll.json|H|
|Interaction 6|Gesture regions avoid nested/conflicting interactions (tap/drag/back-swipe conflicts)|P|**P**|독립 B 입력 중 빈 C 선택 뒤 active pane1 유지. 두 모드 제출 trace도 B 입력과 C 선택이 분리된다. 실제 수신 근거의 범위는 아래에 기록했다.|UI Default-pointer.json / live/split-active.tree, live.log, UI 양 모드 pointer.json|H|
|Light/Dark Mode 1|Primary text contrast >=4.5:1 in both light and dark mode|P|**P**|공통 제목·본문은 흑연 패널 13.87, 흰 패널 17.45 대 1이다. 일반 설정값과 상태 문구는 다음 행에서 감점했다.|UI ui-settings.png / probe/settings.png, probe/light-settings.png, metrics.txt|H|
|Light/Dark Mode 2|Normal primary and secondary text contrast >=4.5:1 in both light and dark mode|P|**F**|보조 문구 7.27·7.92는 충족한다. 밝은 테마의 일반 크기 설정값 #68ac0a 대 흰색은 2.80, 연결 수 대 #eef0eb는 2.44로 4.5 미달이다. 제출표의 흑연 측정만으로 두 테마를 통과시키지 않았다.|UI ui-settings.png / probe/light-settings.png, probe/light-settings.txt, metrics.txt|H|
|Light/Dark Mode 3|Dividers/borders and interaction states are distinguishable in both modes|F|**F**|기존 2.77 윤곽은 5.32·4.33, 밝은 윤곽은 5.68로 개선됐다. 밝은 모드 흰 필드의 포커스 lime은 2.80, 선택 외곽과 주변 밝은 바탕은 2.44라 3 미달이다.|UI ui-welcome.png / Main.qml 11·22·403, probe/light-split.png, metrics.txt, light/focus-light.png|H|
|Light/Dark Mode 4|Modal/drawer scrim is measured against the real background and preserves foreground legibility|P|**P**|실제 패널의 픽셀은 어두운 #242729→#262729, 밝은 #ffffff→#939394다. 팝업 #303436과 흰 글자는 12.57, 선택 글자와 채움은 각 14.96·6.62다.|UI ui-second-menu.png / probe/popup.png, probe/light-popup.png, metrics.txt|H|
|Layout 1|Safe areas are respected for headers, tab bars, and bottom CTA bars|P|**P**|960×640·1280×840의 상단 탐색과 하단 명령이 보인다. 장문은 줄이고 접근 이름에는 전체 대상을 유지한다.|UI Default-split-active.png / map/split.png, map/wide.png, live/split-active.tree|H|
|Layout 2|Scroll content is not hidden behind fixed/sticky bars|F|**P**|저장 직후 C 클릭이 pane2, 우·좌가 pane3→pane2다. 6.6초 뒤와 일치한다. 저장 직후 다음 설정 팝업도 열렸다.|UI ui-second-menu.png / prefs-run.log, map/second.png, extra/scroll.png|H|
|Layout 4|Horizontal insets/gutters adapt correctly by device size and orientation|F|**P**|960에서 거터 24와 설정 x236, 1280에서 거터 32와 x244. 두 폭 모두 동일한 외곽 규칙을 따른다.|UI Default-studio-1280.png / probe-run.log, probe/light-settings.txt, probe/wide.txt|H|
|Layout 5|4/8dp spacing rhythm is maintained across component, section, and page levels|F|**F**|unit 4와 주요 간격 8·12는 확인했다. 하단 2, 배치 도구 6, 아이콘과 글자 9가 남아 전체 4/8 리듬은 불충족이다.|UI Main.qml / gutter / Main.qml의 unit 및 Row spacing, probe/layout.png|H|
|Accessibility 1|Decorative icons beside visible text are hidden from the accessibility tree (`aria-hidden="true"` on web or the native equivalent)|U|**P**|Qt 접근 인터페이스를 활성화하고 창부터 자식까지 재귀 조회했다. 설정의 아이콘 20개, 잘못된 주소 장면 5개에 대응하는 별도 Graphic은 0개다. 구현 트리 11개도 동일했다. 이 판정은 장식 노드 제외에 한정한다.|UI tree-welcome.json / probe/settings.tree, probe/bad.tree, metrics.txt, Main.qml Accessible.ignored|H|
|Accessibility 2|Meaningful images/icons without equivalent visible text have a text alternative|F|**P**|방향 전용 버튼은 ‘이전 화면’·‘다음 화면’, 지우기는 ‘입력 지우기’다. 영상 타일은 칸·화면·기기와 상태를 함께 제공한다.|UI tree-nine.json / map/nine.tree, probe/bad.tree, live/split-active.tree|H|
|Accessibility 3|Icon controls have an accessible name and announce applicable selected/pressed/expanded state|F|**F**|타일 selected·pressed와 입력 중 이름, 메뉴 항목 이름은 확인했다. 아래 화살표가 있는 해상도 버튼은 팝업을 열어도 expanded가 없고 Dialog 이름은 ‘ 선택’이다. 화면 읽기 발화는 별도 미검증이다.|UI tree-second-menu.json / probe/tile-held.tree, probe/popup.tree, probe/selected.tree, Main.qml 741, light.log|H|
|Accessibility 4|Form fields have labels, hints, and clear error messages|F|**P**|첫 화면과 PC 추가 양쪽에서 필드 이름·주소 예시·확인 오류 문구를 확인했다. 오류 문구는 같은 EditableText의 description으로 노출된다.|UI tree-error.json / probe/start.png, probe/bad.tree, extra/add-error.tree|H|
|Accessibility 5|Color is not the only indicator|P|**P**|B 입력 띠에 ‘입력 중’, C 외곽에 ‘선택됨’ 문구가 병기되고 하단도 두 대상을 분리한다.|UI Direct-split-active.png / live/split-active-small.png, UI Default-split-active.png, UI Direct-split-active.png|H|
|Accessibility 6|Reduced motion and dynamic text size are supported without layout breakage|F|**U**|앱 18px에서 설정·관리와 동작 줄이기를 확인했다. 프로세스 기본 글꼴 36px 전후 픽셀 차이 0이므로 동적 OS 확대가 반영된 증거가 없다.|UI ui-nine.png / probe/wide.txt, probe/appfont36.txt, metrics.txt, UI ui-nine.png|H|
|Accessibility 7|Sticky UI and overlays do not obscure keyboard focus|F|**P**|저장 표시가 제목 옆에 남아도 키보드 마지막 행의 y550+68=618, 트리의 창 오프셋 포함 하단 620으로 높이 640 안에 든다. 포커스 링 확인.|UI tree-tab-scroll.json / extra/scroll.png, extra/scroll.tree, extra.log|H|
|Accessibility 8|Dragging and swipe-only interactions have button/keyboard alternatives|P|**P**|지도와 목록 두 클릭으로 교환 초안을 만들었다. 분할선에 키 포커스를 둔 뒤 Enter로 비율 입력창이 열렸다. 물리 터치 크기는 별도 보류했다.|UI Default-draft.png / map/draft.png, extra/ratio.png, extra.log|H|
|Accessibility 11|Failed forms retain inline field errors; multi-error forms also focus a linked error summary after submit|F|**P**|단일 필드 오류를 6.7초 유지한 뒤에도 원문·포커스·접근 설명이 남았다. 유효한 주소 등록 성공 후 설명이 사라졌다. 수정 중에는 재제출 전까지 오류가 남는다. 이 주소 양식에는 다중 오류 요약 대상이 없다.|UI ui-corrected.png / extra/retained.txt, extra/retained.tree, extra/corrected.tree, probe/valid.tree|H|

## r02 S2 여섯 건 재현

|번호|r03 판정|관측과 남은 조치|
|---|---|---|
|01 알림 가림|해소|prefs/C → D → C-return은 pane2→pane3→pane2다. 저장 직후와 6.6초 후 동일하고 map/second에서 다음 메뉴가 열린다.|
|02 성공 뒤 오류|해소|extra/retained에서 오류와 값이 유지된다. extra/corrected에서 제출 전에는 문구가 남고 probe/valid.tree에서 정상 등록 후 설명이 비워졌다.|
|03 1칸 교환 진입|해소|map/one-list에서 1칸 우측 항목 클릭 시 기기 페이지 2로 이동한다. map/map의 4칸 전환 뒤 sourceId·destId가 비어 있다.|
|04 위치와 이름|해소|map/draft에 예정 이름과 화면 ID가 보인다. 적용 후 map/split의 01은 D, map/D의 검색 결과도 현재 칸 01이다.|
|05 대상 식별|해소|장문 표시 이름의 구별되는 끝과 번호를 유지한다. map/nine에서 06~09가 보이고 09가 선택됐다. map/nine.tree 및 live/split-active.tree의 전체 이름과 일치한다.|
|06 접근 이름·크기|부분 해소|타일과 지우기·입력 필드가 개선됐다. 팝업을 연 상태에도 해상도 버튼은 expanded=0, expandable=0이며 Dialog 이름은 ‘ 선택’이다. light.log와 probe/popup.tree 참조. 분할선·내레이터 판정은 보류한다.|

## 실영상과 실제 수신의 구분

- 제출된 Default-live.mp4와 Direct-live.mp4를 독립적으로 표본 추출했다. Default-film.png와 Direct-film.png, 양쪽 split-active 캡처와 trace.jsonl에서 B만 라임 입력 띠, C는 선택 테두리·선택됨, 하단은 C 연결 해제·재연결·입력 전환과 B 입력 해제다. Default 1797382007267, Direct 1797382024201에 selected=C, active=B였다. 두 모드 모두 설정 전환과 Esc 뒤 active가 비워지고 연결 수는 4→3→4로 회복됐다. metrics.txt에 전이를 남겼다.
- UI 팀의 두 pointer.json은 B에서 513·514가 한 번씩, A·C·D에서는 이벤트가 없었다. modules.txt는 양쪽 모두 r03의 moon151.dll 경로를 가리킨다. cli.txt에서 두 모드 모두 applist·describe-app·capture-app의 0 반환과 별도 describe-app의 1 반환을 확인했다. 해당 실패 사유는 이 숫자만으로 판정하지 않았다.
- 독립 실연결은 Default 루프백 한 세션이다. live/split-active.tree에서 B ‘입력 중’과 빈 C의 selected를 동시 확인했다. 제출 포인터 자료와 별개로 두 모드 네 호스트의 수신을 재현한 독립 QA 로그는 확보하지 못했다. 실제 키 전송·누락·오전송까지 통과로 보지 않는다.

## 다음 수정 순서

1. 밝은 테마에서 채움용 라임과 문자·포커스 색을 분리한다. 설정값과 연결 수는 4.5대1 이상, 흰 입력 필드와 밝은 바탕의 포커스는 3대1 이상으로 다시 측정한다.
2. 설정 팝업을 여는 제어에 확장 상태를 연결하고 Dialog가 실제 항목명을 읽게 한다. 선택지에도 공통 눌림 표현을 적용한다. 해상도 1920×1080을 누른 채로 비교하면 재현된다.
3. 공통 색·간격 변수에 화면별 예외를 정리한다. 분할선에는 이웃 타일의 클릭을 빼앗지 않는 44 이상 대체 제어를 제공한다. OS 최대 글자와 내레이터 발화는 별도 격리 Windows 시험에서 확인한다.

[후속 독립 QA](../qa/phase2b-151-r02-report.md)는 r02에서 두 모드 모두 B 단독 수신과 송신 수 2→0→2를 확인했다. r03과 r04는 각 빌드에서 별도 재검증해야 하며 이 자료로 점수를 변경하지 않는다.
