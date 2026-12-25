# 151-r15 시연 후보 약식 재심

**변경 장면 2건 통과.** 두 런처 모두 r14 잔여 디자인 S2 두 건이 재현되지 않았다. 검사 범위에서 신규 결함은 관측되지 않았다. 전체 점수와 출고 여부는 다시 판정하지 않았다.

## 독립 실행 관측

[실행 증거](captures/after/151-r15-lite/)에서 M은 Default 또는 Direct다. 각 CMD를 전용 데스크톱에서 임시 프로필·identity와 함께 960×640으로 실행했다. 페어링과 스트리밍을 시작하지 않아 PIN 발급과 캡처 자식은 없었다.

|대상|판정과 근거|
|---|---|
|동명 세 기기|통과. [r14의 02·04 축약명 충돌](captures/after/151-r14/three/Direct-three-960-tab10.png)이 [r15 지도와 목록](captures/after/151-r15-lite/three/Direct-three-960-tab10.png)에서 01 north, 02 twelve, 04 eleven으로 구분됐다. 두 CMD에서 02·04를 선택하고 Esc로 복귀한 뒤 Tab으로 세 행에 초점을 옮겼다. three/M-three-960-tab9·10·12.png에서 호스트 전체 이름과 포트 47989를 확인했다.|
|일본어·간체 관리 메뉴|통과. 앱 글자 18px에서 F3 → 기기 선택 → F2로 이동했다. 일본어 어두운 테마의 [상세](captures/after/151-r15-lite/menu/Default-ja-dark-details.png)·[관리](captures/after/151-r15-lite/menu/Direct-ja-dark-manage.png), 간체 밝은 테마의 [상세](captures/after/151-r15-lite/menu/Default-zh_cn-light-details.png)·[관리](captures/after/151-r15-lite/menu/Direct-zh_cn-light-manage.png)에서 상태 확인·앱 목록·칸 배정·관리·호스트 확인·저장·해제·삭제가 현지어로 표시됐다. 사용자 별칭 Studio 및 MAC 등 기술 용어는 유지됐다. 잘림을 발견하지 못했고 양 CMD 사이 네 화면의 RGB 차이가 없었다. 프로필 바이트도 유지됐다.|

**호버 확인 범위.** 패키지 QML과 DLL을 두 모드로 로드한 별도 Qt 검사에서 세 행에 마우스를 이동했다. qt/M-hover1·2·4.png와 접근 트리를 남겼다. [04 호버](captures/after/151-r15-lite/qt/Default-hover4.png)와 [04 키보드 초점](captures/after/151-r15-lite/three/Default-three-960-tab12.png) 모두 전체 주소가 보인다. 실제 CMD의 Tab과 Qt 모의 호버는 별도 관측이며 물리 포인터 시험은 미검증이다.

## 해시와 이월 범위

[독립 해시 대조](captures/after/151-r15-lite/hashes.txt)에서 r15 매니페스트 SHA-256은 A302C227D01F4059EB3F2D609AFEA722312B1A4D799BD0933EB19D67DE286989이고 3,140개 파일이 일치했다. r14와 달라진 경로는 아래 두 파일과 build-id.txt다. 두 파일은 [layout-locales 스테이징](../handoff/ui/layout-locales/README.md) 실파일과도 일치했다.

|파일|SHA-256|
|---|---|
|Main.qml|16558328C2D634D57302898ABF5592DF3789F3DBB354C21DE174C03BF660A7CE|
|assets/legacy_locales.json|B82A62BE8B7E72E48B52DEDEB25146C33BC3B92FB6BD0CB3545D3597EAD2995A|
|공통 moon151.dll|BAB7BF10ED31822D40F7B93370DBE300281FBA1DDF1BE00D933D19FEFD7BFBA0|

**구현팀 제출.** [smoke](../handoff/ui/151-r15/smoke/)와 [비교표](../handoff/ui/151-r15/smoke-compare.txt)의 시연 후보와 스테이징 간 20장 RGB 일치, 적용·복구 결과는 구현팀 관측이다. 이번 독립 비교는 위 변경 장면으로 제한했다.

**이월 근거와 미검증.** [r14 심사](scorecard-r14.md)의 매니페스트 SHA-256은 10D3A9C18FC7F2022A48A5751675DAD639280AB3F3E9F08DA36C55D94F72116D다. 공통 DLL과 변경 경로 비교를 근거로 기존 영상 입력·배율·페어링 기록은 r14 참고 자료로만 이월한다. r15에서 전체 배율, 나머지 테마 조합, 실호스트, QA-022 즉시 재승인, 내레이터, 원어민 검수는 재시험하지 않았다. r14의 QA-022 즉시 승인 실패는 해소로 처리하지 않는다.
