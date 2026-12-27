// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Localized operator controls; never pass profile names or addresses through this catalog.
use std::sync::{
    LazyLock,
    atomic::{AtomicUsize, Ordering},
};
static LANGUAGE: AtomicUsize = AtomicUsize::new(1);
static CATALOG: LazyLock<
    std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
> = LazyLock::new(|| {
    serde_json::from_str(include_str!("legacy_locales.json")).expect("bundled locale data")
});
pub fn initialize(language: &str) {
    use moonlight_workspace::languages::{CODES, NAMES};
    let index = if language == "system" {
        let mut buf = [0u16; 85];
        let n = unsafe {
            use windows_sys::Win32::Globalization::*;
            LCIDToLocaleName(
                u32::from(GetUserDefaultUILanguage()),
                buf.as_mut_ptr(),
                85,
                0,
            )
        };
        let tag = String::from_utf16_lossy(&buf[..n.saturating_sub(1).max(0) as usize])
            .to_lowercase()
            .replace('-', "_");
        CODES.iter().position(|&s| s == tag).or_else(|| {
            let base = tag.split('_').next()?;
            if base == "zh" {
                return Some(if tag.ends_with("hk") || tag.ends_with("mo") {
                    17
                } else {
                    3
                });
            }
            CODES.iter().position(|s| s.split('_').next() == Some(base))
        })
    } else {
        NAMES.iter().position(|s| *s == language).or_else(|| {
            let tag = language.replace('-', "_").to_ascii_lowercase();
            CODES.iter().position(|code| *code == tag).or_else(|| {
                let base = tag.split('_').next()?;
                CODES
                    .iter()
                    .position(|code| code.split('_').next() == Some(base))
            })
        })
    };
    LANGUAGE.store(index.unwrap_or(1), Ordering::Relaxed);
}
pub fn korean() -> bool {
    LANGUAGE.load(Ordering::Relaxed) == 11
}
pub fn rtl() -> bool {
    matches!(
        moonlight_workspace::languages::CODES[LANGUAGE.load(Ordering::Relaxed)],
        "he" | "ckb"
    )
}
pub fn message_style(style: u32) -> u32 {
    if rtl() {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        style | MB_RTLREADING | MB_RIGHT
    } else {
        style
    }
}
fn translated(text: &str) -> Option<&'static str> {
    let code = moonlight_workspace::languages::CODES[LANGUAGE.load(Ordering::Relaxed)];
    CATALOG.get(code)?.get(text).map(String::as_str)
}
pub fn stored_choice<'a>(text: &str, choices: &'a [&str]) -> Option<&'a str> {
    let mut matched = choices.iter().copied().filter(|key| {
        CATALOG
            .values()
            .any(|catalog| catalog.get(*key).is_some_and(|s| s == text))
    });
    let first = matched.next()?;
    matched.next().is_none().then_some(first)
}
pub fn command(id: usize, english: &str) -> &str {
    if !korean() {
        return translated(&id.to_string())
            .or_else(|| translated(english))
            .unwrap_or(english);
    }
    match id {
        5101 => "파일을 선택한 화면으로 복사",
        5102 => "허용된 파일을 이 PC로 복사",
        5103 => "선택한 화면에 텍스트 보내기",
        5104 => "선택한 화면에서 텍스트 받기",
        5105 => "현재 전송 취소",
        5106 => "파일을 선택한 화면으로 이동",
        5107 => "허용된 파일을 이 PC로 이동",
        5201 => "호스트 추가 또는 변경…",
        5202 => "선택한 호스트 PIN 인증    F5",
        5203 => "원격 앱 선택…",
        5204 => "선택 화면 연결    F8",
        5205 => "연결 해제    F7",
        5206 => "4분할 격자",
        5207 => "작업 공간 단축키…",
        5208 => "로컬 호스트 찾기",
        5209 => "PIN 인증 취소",
        5210 => "현재 구성을 프리셋으로 저장…",
        5211 => "저장한 프리셋 불러오기…",
        5212 => "한 화면",
        5213 => "좌우 2분할",
        5214 => "주 화면 + 보조 2개",
        5215 => "모든 화면 연결",
        5216 => "연결된 화면 모두 해제",
        5217 => "작업 공간 상태…",
        5218 => "이 화면에서 브라우저 열기…",
        5219 => "원격 화면으로 돌아가기",
        5220 => "연결 관리…",
        5221 => "선택 화면에 호스트 지정…",
        5222 => "호스트 등록…",
        5223 => "호스트 별칭 변경…",
        5224 => "즐겨찾기 전환",
        5225 => "호스트 등록 해제…",
        5226 => "공통 스트림 설정…",
        5227 => "선택 화면 설정…",
        5228 => "보기 및 연결 설정…",
        5229 => "네트워크에서 호스트 찾기",
        5230 => "발견된 호스트…",
        5231 => "행마다 너비 따로",
        5232 => "열마다 높이 따로",
        5233 => "전체 배치 반반 맞춤",
        5234 => "숨긴 화면 다시 배치…",
        5235 => "프리셋 이름 변경…",
        5236 => "프리셋 삭제…",
        5237 => "단축키 지정…",
        5238 => "현재 구성으로 프리셋 갱신…",
        5239 => "변경 사항 저장 또는 취소…",
        5240 => "작업 공간 저장",
        5241 => "PC 깨우기",
        5242 => "깨우기용 MAC 주소 설정…",
        5243 => "저장된 인증 해제…",
        5244 => "호스트 연결 확인 및 세부 정보…",
        5245 => "선택한 원격 앱 종료…",
        5246 => "색상 테마…",
        5247 => "UI 글꼴…",
        5248 => "글자 크기…",
        5249 => "오른쪽 설정 패널 표시 전환",
        5250 => "등록된 호스트 상태 새로 고침",
        5251 => "등록된 호스트에 연결…",
        5253 => "선택 구분선 분할 비율…",
        5256 => "작업 공간 내보내기…",
        5257 => "작업 공간 또는 Qt 호스트 목록 가져오기…",
        5258 => "저장 위치 변경…",
        5259 => "숨긴 화면 모두 정리…",
        5260 => "화면만 보기 전환",
        5261 => "관리 패널 고정 전환",
        5262 => "Selene 정보…",
        5263 => "관리 메뉴 단축키…",
        5264 => "전체화면 단축키…",
        5266 => "다음 키 조합을 선택 화면으로 보내기…",
        _ => english,
    }
}
pub fn label(text: &str) -> &str {
    if !korean() {
        return translated(text).unwrap_or(text);
    }
    match text {
        "Return to workspace" => "작업대 복귀",
        "Video fit" => "영상 크기",
        "contain" => "비율 유지",
        "stretch" => "늘이기",
        "cover" => "꽉 채우기(가장자리 잘림)",
        "Select preset" => "프리셋 선택",
        "Show selected streaming app in Discord Rich Presence" => {
            "Discord에 선택한 스트리밍 앱 표시"
        }
        "Disconnected" => "연결 안 됨",
        "Refresh apps" => "앱 갱신",
        "Settings" => "설정",
        "Split horizontally" => "좌우로 나누기",
        "Split vertically" => "상하로 나누기",
        "Send text" => "선택한 화면으로 텍스트 보내기",
        "Receive text" => "선택한 화면에서 텍스트 받기",
        "Copy file to pane" => "선택한 화면으로 파일 복사",
        "Copy file from pane" => "선택한 화면에서 파일 복사",
        "Move file to pane" => "선택한 화면으로 파일 이동",
        "Move file from pane" => "선택한 화면에서 파일 이동",
        "Load named preset" => "프리셋 불러오기",
        "Save named preset" => "프리셋 저장",
        "Rename preset" => "프리셋 이름 변경",
        "Delete preset" => "프리셋 삭제",
        "Split" => "나누기",
        "Layout" => "화면 배치",
        "Connect all" => "모두 연결",
        "Save and apply" => "저장하고 적용",
        "Bitrate" => "비트레이트",
        "Choose a PC in the host library" => "호스트 목록에서 PC를 선택하세요",
        "Apps" => "앱",
        "View details" => "상세 정보",
        "Pair" => "페어링",
        "Resume" => "연결 재개",
        "Available" => "연결 가능",
        "Pairing required" => "페어링 필요",
        "In use" => "사용 중",
        "Checking" => "확인 중",
        "Wake PC" => "PC 켜기",
        "Click a pane to select its connection target." => "화면을 클릭해 연결 대상을 선택하세요.",
        "Panes" => "개 화면",
        "Selected" => "선택됨",
        "Edit layout" => "화면 배치 편집",
        "View" => "보기",
        "Connect all panes" => "모든 화면 연결",
        "Connect this pane" => "이 화면 연결",
        "Connection target" => "연결 대상",
        "Common settings" => "공통 설정",
        "Host actions" => "호스트 관리 ▾",
        "Advanced settings" => "▸ 코덱 · 화면 · 입력 세부 설정",
        "Target and application" => "▸ 연결 대상 · 원격 앱 · 다른 화면 설정",
        "Changing quality and applying it reconnects this pane." => {
            "화질을 바꾸고 적용하면 이 화면만 다시 연결합니다."
        }
        "Scan now" => "지금 검색",
        "Manage" => "관리",
        "+ Add host" => "+ 호스트 추가",
        "No host assigned" => "연결 대상 없음",
        "Pane" => "화면",
        "Management menu" => "관리 메뉴",
        "Connect to PC" => "연결할 PC",
        "Add PC" => "PC 추가",
        "Workspace" => "작업 공간",
        "Four panes" => "4분할",
        "Split pane" => "화면 나누기",
        "Presets" => "프리셋",
        "Transfer" => "전송",
        "Status unknown" => "상태 미확인",
        "Register a host to get started" => "연결할 PC를 추가하세요",
        "No cached applications. Pair or refresh this host." => {
            "저장된 앱이 없습니다. PC와 페어링한 후 앱을 불러오세요."
        }
        "Add a PC to browse its applications." => "PC를 추가하면 앱을 선택할 수 있습니다.",
        "Host and application library" => "호스트 및 앱",
        "Applications" => "앱 목록",
        "applications" => "개 앱",
        "page" => "페이지",
        " (default)" => " (기본)",
        " (hidden)" => " (숨김)",
        "Previous" => "이전",
        "Next" => "다음",
        "Show hidden" => "숨긴 앱 표시",
        "Exclude hidden" => "숨긴 앱 제외",
        "Unhide" => "숨김 해제",
        "Hide" => "숨기기",
        "Clear default" => "기본값 해제",
        "Set default" => "기본값 지정",
        "Select" => "선택",
        "Apply" => "적용",
        "Cancel" => "취소",
        "&Host" => "호스트(&H)",
        "&Layout" => "화면 배치(&L)",
        "&Settings" => "설정(&S)",
        "&Presets" => "프리셋(&P)",
        "&Browser" => "브라우저(&B)",
        "&Transfer" => "전송(&T)",
        "Hosts" => "호스트",
        "Pane settings" => "화면 설정",
        "Registered hosts" => "등록된 호스트",
        "Selected pane" => "선택한 화면",
        "Search hosts" => "호스트 검색",
        "Assign to pane" => "화면에 지정",
        "Connect host" => "호스트 연결",
        "Register host…" => "호스트 등록…",
        "Rename…" => "별칭 변경…",
        "Favorite" => "즐겨찾기",
        "Unregister…" => "등록 해제…",
        "Applications…" => "원격 앱…",
        "Pair with PIN" => "PIN 인증",
        "Connect" => "연결",
        "Disconnect" => "연결 해제",
        "Status…" => "상태…",
        "Pane settings…" => "화면 설정…",
        "Connection workbench…" => "연결 관리…",
        "All hosts" => "모든 호스트",
        "Favorites" => "즐겨찾기",
        "Connected" => "연결됨",
        "Online" => "온라인",
        "Offline" => "오프라인",
        "Discovered" => "네트워크에서 발견",
        "Resolution" => "해상도",
        "Frame rate" => "프레임 속도",
        "Video bitrate (kbps)" => "비트레이트 (kbps)",
        "Packet size (bytes)" => "패킷 크기 (바이트)",
        "Video decoder" => "비디오 디코더",
        "Speaker configuration" => "스피커 구성",
        "Audio policy" => "오디오 정책",
        "Connect on open" => "작업 공간을 열면 자동 연결",
        "Reconnect after a dropped stream" => "연결이 끊어지면 자동 복구",
        "Reconnect delay" => "다시 연결하는 간격",
        "Keep hidden streams connected" => "숨긴 화면의 연결 유지",
        "Fullscreen focus follows mouse" => "전체화면에서 마우스로 입력 대상 전환",
        "Discover LAN hosts automatically" => "자동 네트워크 검색",
        "Discovery interval (seconds)" => "검색 주기 (초)",
        "Stream inactivity timeout (seconds)" => "연결 끊김 감지 시간 (초)",
        "Mute when workspace is in background" => "작업 공간이 비활성 상태이면 음소거",
        "Workspace launch window" => "시작 창 표시 모드",
        "Management host key" => "로컬 관리 전용 키",
        "Keep input on the same pane while keys are held" => "키를 누르는 동안 입력 대상 유지",
        "Quit the selected host app on explicit disconnect" => {
            "직접 연결을 해제하면 선택한 호스트 앱 종료"
        }
        "Show connection quality warnings" => "연결 품질 경고 표시",
        "Show configuration warnings on startup" => "시작할 때 구성 경고 표시",
        "Check the host control port after connection failures" => {
            "연결 실패 시 호스트 제어 포트 확인"
        }
        "Workspace language (next launch)" => "표시 언어 (다음 실행부터 적용)",
        "Play audio on host" => "호스트에서 소리 재생",
        "Keep display awake during streaming" => "스트리밍 중 절전 방지",
        "Allow host display changes" => "호스트 해상도 변경 허용",
        "Stream statistics" => "성능 정보 표시",
        "Swap mouse buttons" => "마우스 버튼 교환",
        "Reverse scroll direction" => "스크롤 방향 반전",
        "Pace decoded frames at the requested rate" => "프레임 페이싱",
        "Synchronize workspace paints with the desktop compositor" => "수직 동기화",
        _ => translated(text).unwrap_or(text),
    }
}
