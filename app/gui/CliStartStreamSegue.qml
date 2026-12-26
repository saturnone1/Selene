import QtQuick 2.0
import QtQuick.Controls 2.2

import ComputerManager 1.0

Item {
    function onSearchingComputer() {
        stageLabel.text = qsTr("Establishing connection to PC...")
    }

    function onSearchingApp() {
        stageLabel.text = qsTr("Loading app list...")
    }

    function onSessionCreated(appName, session) {
        var component = Qt.createComponent("StreamSegue.qml")
        stackView.push(component, {
            "appName": appName,
            "session": session,
            "quitAfter": true
        })
    }

    function onLaunchFailed(message) {
        if (workspaceWorker) {
            console.error("Workspace error: " + message)
            Qt.quit()
            return
        }
        errorDialog.text = message
        errorDialog.open()
        console.error(message)
    }

    function onAppQuitRequired(appName) {
        if (workspaceWorker) {
            onLaunchFailed(qsTr("호스트에서 다른 앱이 실행 중입니다. 호스트 관리에서 확인해 주세요."))
            return
        }
        quitAppDialog.appName = appName
        quitAppDialog.open()
    }

    StackView.onActivated: {
        toolBar.visible = false

        if (!launcher.isExecuted()) {
            launcher.searchingComputer.connect(onSearchingComputer)
            launcher.searchingApp.connect(onSearchingApp)
            launcher.sessionCreated.connect(onSessionCreated)
            launcher.failed.connect(onLaunchFailed)
            launcher.appQuitRequired.connect(onAppQuitRequired)
            launcher.execute(ComputerManager)
        }
    }

    Row {
        anchors.centerIn: parent
        spacing: 5

        BusyIndicator {
            id: stageSpinner
            running: visible
        }

        Label {
            id: stageLabel
            height: stageSpinner.height
            font.pointSize: 20
            verticalAlignment: Text.AlignVCenter

            wrapMode: Text.Wrap
        }
    }

    ErrorMessageDialog {
        id: errorDialog

        onClosed: {
            Qt.quit();
        }
    }

    NavigableMessageDialog {
        id: quitAppDialog
        text:qsTr("%1을(를) 종료할까요? 저장하지 않은 작업은 사라집니다.").arg(appName)
        standardButtons: Dialog.Yes | Dialog.No
        property string appName : ""

        function quitApp() {
            stageLabel.text = qsTranslate("QuitSegue", "Quitting %1...").arg(appName)
            launcher.quitRunningApp()
        }

        onAccepted: quitApp()
        onRejected: Qt.quit()
    }
}
