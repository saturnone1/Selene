# 엔진 캡처 프로세스와 포트

[공통 인계 문서](../capture-ports.md) · [시험 보고서](r08-start/README-ko.md) · [전체 바인드 표](r08-start/bindings.csv) · [기동·정리 시각](r08-start/runs.csv) · [SHA-256](r08-start/hashes.csv)

각 행의 run은 실행 ID다. 시각은 UTC Unix 밀리초다. 원본 times.jsonl·fixture-times.jsonl의 at은 마이크로초, OS GetProcessTimes의 created_ms 및 exit_ms는 밀리초다. 원본은 r08-start/{run}/ 아래에 있다. 표의 raw 열은 r08-start 기준이다.

- bound 14회는 고정 151-r08 DLL E5762D5D2284905255278BEB713D6B7103C6AAD0CAA8F5E20754C2FC48C15D6B로 수행했다. r08과 next 양쪽에서 호스트 PID는 fixture-times.jsonl, 캡처 자식 PID·실제 주소·시각은 times.jsonl의 udp_live, 요청한 목적지와 포트는 obs.log에서 확인한다. bound에 없는 래퍼 PID와 OS의 생성·종료 시각은 확인 대기다. 종료 뒤 udp_closed로 점유 해제를 확인했다.
- next 8회는 r08 별도 사본에 후보 DLL BAB7BF10ED31822D40F7B93370DBE300281FBA1DDF1BE00D933D19FEFD7BFBA0만 적용했다. 새 QML 패키지의 최종 승인용 자료와 구분한다. 래퍼 E:/Moonlight-QML-151/engine/target/start08/capture.exe와 자식 E:/MoonParity1e36/host-ffmpeg.exe의 실제 경로, 부모 PID, OS 생성 및 종료 시각을 process와 process_exit로 기록했다.
- 제어 127.0.0.1:42101, FFmpeg 전송 목적지는 루프백이다. Windows가 보고한 송신 UDP 바인드는 0.0.0.0에서 음성 42920/42921, 영상 42924/42925였다. 42922/42923은 예약 범위 중 미사용이다. 22회 모두 네 포트에서 실제 자식 점유와 종료 후 해제를 확인했다. RTCP 소켓 점유는 패킷 송출 여부를 뜻하지 않는다.
- pilot 12회는 바인드 계측 전이다. 과거 다섯 사건의 바인드와 캡처 수명도 확인 대기다. identity 누락과 단위 시험은 캡처 해당 없음이다.

## QA-060 버튼 수신기

고정 r09의 양 런처에서 교환 설정을 바꿔 총 네 차례 수신했다. [버튼 보고서](buttons-r09/README-ko.md)와 [실제 포트 및 PID](buttons-r09/live/151-r09-bindings.csv)를 참조한다. 별도 engine/target/buttons09/capture.exe가 127.0.0.1:42101 시험 호스트에서 기동했다. FFmpeg 자식은 0.0.0.0 UDP 42920/21 및 42924/25를 사용했다. 자식 종료와 포트 해제 후 다음 시험을 시작한다.
