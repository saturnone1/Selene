import QtQuick 2.9
import QtQuick.Controls 2.2
import QtQuick.Controls.Material 2.2

import AppModel 1.0
import ComputerManager 1.0
import SdlGamepadKeyNavigation 1.0

CenteredGridView {
    property color selectionColor
    property color focusColor
    signal focusHostsRequested()
    signal focusActionRequested()
    property bool embedded: false
    property bool pageActive: StackView.status === StackView.Active
    property string computerUuid
    property AppModel appModel : createModel()
    property bool showHiddenGames
    property bool showGames

    id: appGrid
    focus: true
    activeFocusOnTab: true
    topMargin: embedded ? 0 : 20
    bottomMargin: 5
    minMargin: embedded ? 0 : 10
    clip: embedded
    cellWidth: embedded ? Math.max(1, width) : 190; cellHeight: embedded ? 58 : 244;

    function computerLost()
    {
        // Go back to the PC view on PC loss
        stackView.pop()
    }

    Component.onCompleted: {
        // Don't show any highlighted item until interacting with them.
        // We do this here instead of onActivated to avoid losing the user's
        // selection when backing out of a different page of the app.
        currentIndex = embedded && count ? Math.max(0, appModel.getDirectLaunchAppIndex()) : -1
    }

    StackView.onActivated: {
        appModel.computerLost.connect(computerLost)

        // Highlight the first item if a gamepad is connected
        if (currentIndex === -1 && SdlGamepadKeyNavigation.getConnectedGamepads() > 0) {
            currentIndex = 0
        }

        if (!showGames && !showHiddenGames) {
            // Check if there's a direct launch app
            var directLaunchAppIndex = model.getDirectLaunchAppIndex();
            if (directLaunchAppIndex >= 0) {
                // Start the direct launch app if nothing else is running
                currentIndex = directLaunchAppIndex
                currentItem.launchOrResumeSelectedApp(false)

                // Set showGames so we will not loop when the stream ends
                showGames = true
            }
        }
    }

    StackView.onDeactivating: {
        appModel.computerLost.disconnect(computerLost)
    }

    function createModel()
    {
        var model = Qt.createQmlObject('import AppModel 1.0; AppModel {}', appGrid, '')
        model.initialize(ComputerManager, computerUuid, showHiddenGames)
        return model
    }

    onCountChanged: if (embedded && count > 0 && currentIndex < 0) currentIndex = 0

    model: appModel

    delegate: NavigableItemDelegate {
        width: embedded ? appGrid.width : 180; height: embedded ? 54 : 234;
        property bool isRunning: model.running
        readonly property string displayName: model.name
        readonly property bool hasCover: appIcon.status === Image.Ready && !appIcon.isPlaceholder
        readonly property url cover: hasCover ? appIcon.source : ""
        Accessible.name: model.name
        Accessible.selected: embedded && index === appGrid.currentIndex
        Rectangle {
            visible: embedded; anchors.fill: parent; radius: 4
            color: index === appGrid.currentIndex ? selectionColor : "transparent"
            border.width: index === appGrid.currentIndex && appGrid.activeFocus ? 2 : 0; border.color: focusColor
            Label {
                anchors.fill: parent; leftPadding: 58; rightPadding: 38
                verticalAlignment: Text.AlignVCenter; font.pixelSize: 15
                text: model.name; elide: Text.ElideRight
            }
            Image {
                visible: index === appGrid.currentIndex
                anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
                width: 18; height: 18; source: "qrc:/res/baseline-check_circle_outline-24px.svg"
            }
        }
        grid: appGrid

        property alias appContextMenu: appContextMenuLoader.item
        property alias appNameText: appNameTextLoader.item

        // Dim the app if it's hidden
        opacity: model.hidden ? 0.4 : 1.0

        Image {
            property bool isPlaceholder: false

            id: appIcon
            asynchronous: embedded
            visible: !embedded || hasCover
            x: embedded ? 10 : (parent.width - width) / 2
            y: embedded ? 4 : 10
            width: embedded ? 36 : 160
            height: embedded ? 46 : 214
            fillMode: embedded ? Image.PreserveAspectFit : Image.Stretch
            source: model.boxart

            onSourceSizeChanged: {
                // Nearly all of Nvidia's official box art does not match the dimensions of placeholder
                // images, however the one known exception is Overcooked. Therefore, we only execute
                // the image size checks if this is not an app collector game. We know the officially
                // supported games all have box art, so this check is not required.
                if (!model.appCollectorGame &&
                    ((sourceSize.width === 130 && sourceSize.height === 180) || // GFE 2.0 placeholder image
                     (sourceSize.width === 628 && sourceSize.height === 888) || // GFE 3.0 placeholder image
                     (sourceSize.width === 200 && sourceSize.height === 266)))  // Our no_app_image.png
                {
                    isPlaceholder = true
                }
                else
                {
                    isPlaceholder = false
                }

            }

            // Display a tooltip with the full name if it's truncated
            ToolTip.text: model.name
            ToolTip.delay: 1000
            ToolTip.timeout: 5000
            ToolTip.visible: !embedded && (parent.hovered || parent.highlighted) && (!appNameText || appNameText.truncated)
        }

        Loader {
            active: !embedded && model.running
            asynchronous: true
            anchors.fill: appIcon

            sourceComponent: Item {
                RoundButton {
                    // Don't steal focus from the toolbar buttons
                    focusPolicy: Qt.NoFocus

                    anchors.horizontalCenterOffset: appIcon.isPlaceholder ? -36 : 0
                    anchors.verticalCenterOffset: appIcon.isPlaceholder ? -60 : -48
                    anchors.centerIn: parent
                    implicitWidth: 64
                    implicitHeight: 64

                    icon.source: "qrc:/res/play_arrow_FILL1_wght700_GRAD200_opsz48.svg"
                    icon.width: 54
                    icon.height: 54

                    onClicked: {
                        launchOrResumeSelectedApp(true)
                    }

                    ToolTip.text: qsTr("화면 연결 재개")
                    ToolTip.delay: 1000
                    ToolTip.timeout: 3000
                    ToolTip.visible: hovered

                    Material.background: "#D0808080"
                }

                RoundButton {
                    // Don't steal focus from the toolbar buttons
                    focusPolicy: Qt.NoFocus

                    anchors.horizontalCenterOffset: appIcon.isPlaceholder ? 36 : 0
                    anchors.verticalCenterOffset: appIcon.isPlaceholder ? -60 : 48
                    anchors.centerIn: parent
                    implicitWidth: 64
                    implicitHeight: 64

                    icon.source: "qrc:/res/stop_FILL1_wght700_GRAD200_opsz48.svg"
                    icon.width: 54
                    icon.height: 54

                    onClicked: {
                        doQuitGame()
                    }

                    ToolTip.text: qsTr("앱 종료")
                    ToolTip.delay: 1000
                    ToolTip.timeout: 3000
                    ToolTip.visible: hovered

                    Material.background: "#D0808080"
                }
            }
        }

        Loader {
            id: appNameTextLoader
            active: !embedded && appIcon.isPlaceholder

            // This loader is not asynchronous to avoid noticeable differences
            // in the time in which the text loads for each game.

            width: appIcon.width
            height: model.running ? 140 : appIcon.height

            anchors.left: appIcon.left
            anchors.right: appIcon.right
            anchors.bottom: appIcon.bottom

            sourceComponent: Label {
                id: appNameText
                text: model.name
                font.pointSize: 17
                leftPadding: 20
                rightPadding: 20
                verticalAlignment: Text.AlignVCenter
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                elide: Text.ElideRight
            }
        }

        function launchOrResumeSelectedApp(quitExistingApp)
        {
            if (!appGrid.pageActive) {
                return
            }

            var runningId = appModel.getRunningAppId()
            if (runningId !== 0 && runningId !== model.appid) {
                if (quitExistingApp) {
                    quitAppDialog.appName = appModel.getRunningAppName()
                    quitAppDialog.segueToStream = true
                    quitAppDialog.nextAppName = model.name
                    quitAppDialog.nextAppId = model.appid
                    quitAppDialog.open()
                }

                return
            }

            var component = Qt.createComponent("StreamSegue.qml")
            stackView.push(component, {
                               "appName": model.name,
                               "session": appModel.createSessionForApp(model.appid),
                               "isResume": runningId === model.appid
                           })
        }

        onClicked: {
            // Only allow clicking on the box art for non-running games.
            // For running games, buttons will appear to resume or quit which
            // will handle starting the game and clicks on the box art will
            // be ignored.
            if (embedded) { appGrid.currentIndex = index; appGrid.forceActiveFocus() }
            else if (!model.running) {
                launchOrResumeSelectedApp(true)
            }
        }

        onPressAndHold: {
            // popup() ensures the menu appears under the mouse cursor
            if (appContextMenu.popup) {
                appContextMenu.popup()
            }
            else {
                // Qt 5.9 doesn't have popup()
                appContextMenu.open()
            }
        }

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.RightButton;
            onClicked: {
                parent.pressAndHold()
            }
        }

        Keys.onReturnPressed: {
            // Open the app context menu if activated via the gamepad or keyboard
            // for running games. If the game isn't running, the above onClicked
            // method will handle the launch.
            if (embedded) launchOrResumeSelectedApp(true)
            else if (model.running) {
                // This will be keyboard/gamepad driven so use
                // open() instead of popup()
                appContextMenu.open()
            }
        }

        Keys.onEnterPressed: {
            // Open the app context menu if activated via the gamepad or keyboard
            // for running games. If the game isn't running, the above onClicked
            // method will handle the launch.
            if (embedded) launchOrResumeSelectedApp(true)
            else if (model.running) {
                // This will be keyboard/gamepad driven so use
                // open() instead of popup()
                appContextMenu.open()
            }
        }

        Keys.onLeftPressed: if (embedded) focusHostsRequested(); else grid.moveCurrentIndexLeft()
        Keys.onUpPressed: {
            grid.moveCurrentIndexUp()
            if (grid.currentItem === this) {
                if (embedded) focusActionRequested()
                else nextItemInFocusChain(false).forceActiveFocus(Qt.TabFocus)
            }
        }
        Keys.onMenuPressed: {
            // This will be keyboard/gamepad driven so use open() instead of popup()
            appContextMenu.open()
        }

        function doQuitGame() {
            if (!appGrid.pageActive) {
                return
            }

            quitAppDialog.appName = appModel.getRunningAppName()
            quitAppDialog.segueToStream = false
            quitAppDialog.open()
        }

        Loader {
            id: appContextMenuLoader
            asynchronous: true
            sourceComponent: NavigableMenu {
                id: appContextMenu
                initiator: appContextMenuLoader.parent
                NavigableMenuItem {
                    text: model.running ? qsTr("화면 연결 재개") : qsTr("화면 연결")
                    onTriggered: launchOrResumeSelectedApp(true)
                }
                NavigableMenuItem {
                    text: qsTr("앱 종료")
                    onTriggered: doQuitGame()
                    visible: model.running
                }
                NavigableMenuItem {
                    checkable: true
                    checked: model.directLaunch
                    text: qsTr("Direct Launch")
                    onTriggered: appModel.setAppDirectLaunch(model.index, !model.directLaunch)
                    enabled: !model.hidden

                    ToolTip.text: qsTr("Launch this app immediately when the host is selected, bypassing the app selection grid.")
                    ToolTip.delay: 1000
                    ToolTip.timeout: 3000
                    ToolTip.visible: hovered
                }
                NavigableMenuItem {
                    checkable: true
                    checked: model.hidden
                    text: qsTr("앱 숨기기")
                    onTriggered: appModel.setAppHidden(model.index, !model.hidden)
                    enabled: model.hidden || (!model.running && !model.directLaunch)

                    ToolTip.text: qsTr("목록에서 이 앱을 숨깁니다. 숨긴 앱은 PC를 마우스 오른쪽 버튼으로 클릭한 뒤 %1에서 확인할 수 있습니다.").arg(qsTr("모든 앱 보기"))
                    ToolTip.delay: 1000
                    ToolTip.timeout: 5000
                    ToolTip.visible: hovered
                }
            }
        }
    }

    Row {
        width: parent.width
        anchors.centerIn: parent
        spacing: 0
        visible: appGrid.count === 0

        Label {
            width: parent.width
            text: qsTr("등록된 앱이 없거나 숨겨져 있습니다. 호스트의 앱 설정을 확인하세요.")
            font.pointSize: embedded ? 11 : 16
            verticalAlignment: Text.AlignVCenter
            wrapMode: Text.Wrap
        }
    }

    NavigableMessageDialog {
        id: quitAppDialog
        property string appName : ""
        property bool segueToStream : false
        property string nextAppName: ""
        property int nextAppId: 0
        text:qsTr("%1을(를) 종료할까요? 저장하지 않은 작업은 사라집니다.").arg(appName)
        standardButtons: Dialog.Yes | Dialog.No

        function quitApp() {
            var component = Qt.createComponent("QuitSegue.qml")
            var params = {"appName": appName, "quitRunningAppFn": function() { appModel.quitRunningApp() }}
            if (segueToStream) {
                var nextSession = appModel.createSessionForApp(nextAppId)
                if (nextSession !== null) {
                    // Store the session and app name if we're going to stream after
                    // successfully quitting the old app.
                    params.nextAppName = nextAppName
                    params.nextSession = nextSession
                }
                else {
                    params.nextAppName = null
                    params.nextSession = null
                }
            }
            else {
                params.nextAppName = null
                params.nextSession = null
            }

            stackView.push(component, params)
        }

        onAccepted: quitApp()
    }

    ScrollBar.vertical: ScrollBar {}
}
