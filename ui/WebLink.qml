// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
// Stands in for Web.qml where Qt WebEngine does not exist. The loader's context supplies tx and the theme.
import QtQuick
Rectangle {
    id: link
    property url url
    readonly property string loadState: "브라우저에서 열기"
    readonly property real savedX: 0
    readonly property real savedY: 0
    color: videoCanvas
    Column {
        anchors.centerIn: parent
        width: Math.min(420, parent.width - 24)
        spacing: 12
        Text {
            width: parent.width; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideMiddle
            textFormat: Text.PlainText; color: "white"; font.family: app.fontName; font.pixelSize: 16; font.weight: 600
            text: link.url.toString()
        }
        Text {
            width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
            textFormat: Text.PlainText; color: videoHint; font.family: app.fontName; font.pixelSize: 14
            visible: link.height > 160
            text: tx("이 PC용 빌드에서는 웹 화면을 칸 안에 표시할 수 없습니다.")
        }
        Rectangle {
            id: button
            objectName: "webLinkOpen"
            anchors.horizontalCenter: parent.horizontalCenter
            width: label.implicitWidth + 32; height: 40; radius: 10
            color: "transparent"; border.color: "white"; border.width: activeFocus ? 2 : 1
            activeFocusOnTab: true
            Accessible.role: Accessible.Button
            Accessible.name: label.text
            Accessible.onPressAction: open()
            function open() { if (/^https?:\/\//i.test(link.url.toString())) Qt.openUrlExternally(link.url) }
            Keys.onReturnPressed: open()
            Keys.onSpacePressed: open()
            TapHandler { onTapped: button.open() }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            Text {
                id: label
                anchors.centerIn: parent
                textFormat: Text.PlainText; color: "white"; font.family: app.fontName; font.pixelSize: 15; font.weight: 600
                text: tx("브라우저에서 열기")
            }
        }
    }
}
