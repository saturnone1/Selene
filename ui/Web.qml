// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import QtQuick
import QtWebEngine
WebEngineView {
    readonly property string loadState: loading ? "불러오는 중" : lastResult
    property string lastResult: "불러오는 중"
    onLoadingChanged: request => {
        if (request.status === WebEngineView.LoadSucceededStatus) lastResult = "연결됨"
        else if (request.status === WebEngineView.LoadFailedStatus) lastResult = "연결 실패"
        else if (request.status === WebEngineView.LoadStoppedStatus) lastResult = "중지됨"
    }
    property real savedX: 0
    property real savedY: 0
    onScrollPositionChanged: if (visible) { savedX = scrollPosition.x; savedY = scrollPosition.y }
    onVisibleChanged: if (visible && (savedX > 0 || savedY > 0)) {
        let sx = savedX, sy = savedY
        Qt.callLater(() => runJavaScript("window.scrollTo(" + sx + "," + sy + ")"))
    }
    profile: WebEngineProfile { offTheRecord: true }
    settings.localContentCanAccessFileUrls: false
    settings.javascriptCanOpenWindows: false
    onNavigationRequested: request => {
        if (!/^https?:\/\//i.test(request.url.toString())) request.reject()
    }
}
