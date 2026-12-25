import QtQuick
import QtWebEngine
WebEngineView {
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
