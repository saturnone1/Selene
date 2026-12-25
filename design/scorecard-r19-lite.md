# 151-r19 약식 심사 · 숨긴 화면 복원과 삭제

**Default·Direct 모두 변경 장면 통과.** [r18](scorecard-r18-lite.md)의 복원 위치 안내와 삭제 후 복구 불가 안내 누락 S2 두 건이 해소됐다. 시험 범위의 신규 S0·S1·S2는 각 0건이다. 삭제는 확정 즉시 저장되며 실행 취소할 수 없다.

[매니페스트](../handoff/ui/151-r19/manifest.csv) SHA256 85ECC9C3C5B7A9D23C591648AA8D4C7DDC6634B7B82F13A78DB7E6DD48D66442 일치. builds/151-r19/Moonlight 아래 두 CMD, Moonlight.exe, Main.qml, moon151.dll, assets/legacy_locales.json을 목록과 대조했다.

## 독립 조작과 저장 결과

각 CMD를 전용 데스크톱에서 별도 임시 프로필·identity로 실행했다. 한국어 960×640에서 A만 표시하고 B·C·D는 숨겼다. 호스트 연결과 영상 캡처 자식은 없다. [Default 단계 기록](captures/after/151-r19-lite/storage/Default-check.jsonl)과 [Direct 단계 기록](captures/after/151-r19-lite/storage/Direct-check.jsonl)에 저장 파일의 SHA256, 화면 이름·ID와 배치를 남겼다.

|장면|양쪽 독립 관측|Default / Direct|
|---|---|---|
|복원 전|‘01 · A 옆에 복원 · 02에 추가’와 C행 ‘복원 02’가 일치했다.|[Default](captures/after/151-r19-lite/storage/Default-picker.png) · [Direct](captures/after/151-r19-lite/storage/Direct-picker.png)|
|C 복원|A 01 유지, C 02 추가. 되돌리면 A 단독으로 복귀하고 네 항목은 보존됐다.|[Default](captures/after/151-r19-lite/storage/Default-restored.png) · [Direct](captures/after/151-r19-lite/storage/Direct-restored.png)|
|재복원 후 다음 위치|선택한 C 02 옆 03에 추가한다고 제목과 두 행에 표시했다.|[Default](captures/after/151-r19-lite/storage/Default-next.png) · [Direct](captures/after/151-r19-lite/storage/Direct-next.png)|
|삭제 승인 전|B와 D가 별도 행에 보였다. 제목과 실행 버튼은 ‘숨긴 화면 2개 삭제’, 경고는 ‘삭제하면 즉시 저장되며 되돌릴 수 없습니다.’였다. 흰 초점선은 취소에 있었다.|[Default](captures/after/151-r19-lite/storage/Default-confirm.png) · [Direct](captures/after/151-r19-lite/storage/Direct-confirm.png)|

위 네 장면은 각 장면별로 두 런처의 PNG 해시도 같았다. 삭제 확인창을 열고 기본 Enter, Esc, 취소 클릭을 각각 별도로 시험했다. 세 경우 모두 확인 전과 프로필 바이트가 같고 A·C 배치와 네 항목이 유지됐다. 실행 버튼을 명시적으로 클릭했을 때만 B·D가 삭제돼 A·C만 남았다. 이후 비활성 되돌리기를 클릭해도 파일은 바뀌지 않았다.

## 제출 자료와 미검증

[구현팀 README](../handoff/ui/151-r19/README.md)의 [복원 안내](../handoff/ui/151-r19/layout/Default-picker.png), [결과](../handoff/ui/151-r19/layout/Direct-restore.png), [삭제 확인](../handoff/ui/151-r19/layout/Direct-confirm.png)은 독립 결과와 일치한다. 삭제 후 재기동 보존은 구현팀 관측이다.

변경 없는 일본어 입력 안내와 클릭 선택·입력 구분은 r18 참고 근거로만 남긴다. 실제 호버 전환, 물리 WM_INPUT, 전경 복귀, 다른 언어와 배율, 외부 파일 동시 수정은 독립 미검증이다. 전수 심사나 출고 승인으로 확대하지 않는다.
