import QtQuick 2.9
import QtQuick.Controls 2.2
import QtQuick.Layouts 1.3

import ComputerModel 1.0

import ComputerManager 1.0
import StreamingPreferences 1.0
import SystemProperties 1.0
import SdlGamepadKeyNavigation 1.0

FocusScope {
    id: workbench
    focus: true
    property ComputerModel computerModel: createModel()
    readonly property bool narrow: width < 660
    readonly property color accent: "#91d5cb"
    readonly property color selectedColor: "#354643"
    readonly property var host: hosts.currentItem
    objectName: qsTr("연결할 PC")

    Rectangle { anchors.fill: parent; color: "#1c2022" }

    // Note: Any initialization done here that is critical for streaming must
    // also be done in CliStartStreamSegue.qml, since this code does not run
    // for command-line initiated streams.
    StackView.onActivated: {
        // Setup signals on CM
        ComputerManager.computerAddCompleted.connect(addComplete)

    }

    StackView.onDeactivating: {
        ComputerManager.computerAddCompleted.disconnect(addComplete)
    }

    function pairingComplete(error)
    {
        if (!pairDialog.pairingInProgress) return
        // Close the PIN dialog
        pairDialog.close()

        // Display a failed dialog if we got an error
        if (error !== undefined) {
            errorDialog.text = error
            errorDialog.helpText = ""
            errorDialog.open()
        }
    }

    function addComplete(success, detectedPortBlocking)
    {
        if (!success) {
            errorDialog.text = qsTr("Unable to connect to the specified PC.")

            if (detectedPortBlocking) {
                errorDialog.helpText = ""
                errorDialog.text += "\n\n" + qsTr("This PC's Internet connection is blocking Moonlight. Streaming over the Internet may not work while connected to this network.")
            }
            else {
                errorDialog.helpText = qsTr("Click the Help button for possible solutions.")
            }

            errorDialog.open()
        }
    }

    function createModel()
    {
        var model = Qt.createQmlObject('import ComputerModel 1.0; ComputerModel {}', workbench, '')
        model.initialize(ComputerManager)
        model.pairingCompleted.connect(pairingComplete)
        model.connectionTestCompleted.connect(testConnectionDialog.connectionTestComplete)
        return model
    }

    Rectangle {
        id: sidebar
        color: "#23282a"
        width: narrow ? parent.width : Math.min(320, Math.max(224, parent.width * 0.29))
        height: narrow && hosts.count ? Math.min(parent.height * 0.39, 180) : parent.height
        Label {
            id: listTitle
            x: 16; y: 12
            text: qsTr("Hosts") + "   " + hosts.count
            font.pixelSize: 15; font.bold: true
        }
        ListView {
            id: hosts
            anchors { top: listTitle.bottom; topMargin: 8; left: parent.left; right: parent.right; bottom: parent.bottom; margins: 8 }
            clip: true
            focus: true
            activeFocusOnTab: true
            model: computerModel
            spacing: 2
            onCountChanged: if (count && currentIndex < 0) currentIndex = 0
            Keys.onMenuPressed: if (currentItem && currentItem.pcContextMenu) currentItem.pcContextMenu.open()
            Keys.onDeletePressed: if (currentItem) currentItem.requestRemoval()
            Keys.onRightPressed: if (primary.enabled) primary.forceActiveFocus()
            Keys.onReturnPressed: if (primary.enabled) primary.clicked()
            Keys.onEnterPressed: if (primary.enabled) primary.clicked()
            ScrollBar.vertical: ScrollBar {}
            delegate: ItemDelegate {
                id: row
                width: hosts.width; height: 56
                property var record: model
                readonly property string hostUuid: model.uuid
                ToolTip.text: model.name
                ToolTip.delay: 1000
                ToolTip.visible: (hovered || highlighted) && pcNameText.truncated
                property alias pcContextMenu: pcContextMenuLoader.item
                readonly property string stateText: model.statusUnknown ? qsTr("Checking") : !model.online ? qsTr("Offline")
                    : !model.serverSupported ? qsTr("Unsupported") : !model.paired ? qsTr("Pairing required")
                    : model.busy ? qsTr("In use") : qsTr("Available")
                Accessible.name: model.name + ", " + stateText
                Accessible.selected: ListView.isCurrentItem
                background: Rectangle {
                    radius: 5
                    color: row.ListView.isCurrentItem ? selectedColor : row.hovered ? "#303638" : "transparent"
                    border.color: row.ListView.isCurrentItem && hosts.activeFocus ? accent : "transparent"
                    border.width: 2
                }
                leftPadding: 46
                Image {
                    x: 12; anchors.verticalCenter: parent.verticalCenter
                    width: 23; height: 23; sourceSize.width: 23; sourceSize.height: 23
                    source: "qrc:/res/desktop_windows-48px.svg"
                    opacity: row.ListView.isCurrentItem ? 1 : 0.65
                }
                contentItem: Column {
                    spacing: 2
                    Label { id: pcNameText; width: parent.width; text: model.name; elide: Text.ElideRight; font.pixelSize: 16; font.bold: row.ListView.isCurrentItem }
                    Label { width: parent.width; text: row.stateText; color: "#c4cecd"; font.pixelSize: 12 }
                }
                Loader {
                    id: pcContextMenuLoader
                    asynchronous: false
                    sourceComponent: NavigableMenu {
                        id: pcContextMenu
                        initiator: pcContextMenuLoader.parent
                        MenuItem {
                            text: qsTr("PC Status: %1").arg(model.online ? qsTr("Online") : qsTr("Offline"))
                            font.bold: true
                            enabled: false
                        }
                        NavigableMenuItem {
                            text: qsTr("모든 앱 보기")
                            onTriggered: {
                                if (workbench.StackView.status !== StackView.Active) return
                                var component = Qt.createComponent("AppView.qml")
                                stackView.push(component, {"computerUuid": model.uuid, "objectName": model.name, "showHiddenGames": true})
                            }
                            visible: model.online && model.paired
                        }
                        NavigableMenuItem {
                            text: qsTr("Wake PC")
                            onTriggered: computerModel.wakeComputer(index)
                            visible: !model.online && model.wakeable
                        }
                        NavigableMenuItem {
                            visible: false
                            enabled: false
                            text: qsTr("Test Network")
                            onTriggered: {
                                computerModel.testConnectionForComputer(index)
                                testConnectionDialog.open()
                            }
                        }

                        NavigableMenuItem {
                            text: qsTr("Rename PC")
                            onTriggered: {
                                renamePcDialog.pcUuid = model.uuid
                                renamePcDialog.originalName = model.name
                                renamePcDialog.open()
                            }
                        }
                        NavigableMenuItem {
                            text: qsTr("Delete PC")
                            onTriggered: {
                                deletePcDialog.pcUuid = model.uuid
                                deletePcDialog.pcName = model.name
                                deletePcDialog.open()
                            }
                        }
                        NavigableMenuItem {
                            text: qsTr("View Details")
                            onTriggered: {
                                showPcDetailsDialog.pcDetails = model.details
                                showPcDetailsDialog.open()
                            }
                        }
                    }
                }

                onClicked: { hosts.currentIndex = index; hosts.forceActiveFocus() }

                function activateHost() {
                    if (workbench.StackView.status !== StackView.Active || pairDialog.pairingInProgress) return
                    if (model.online && model.serverSupported && !model.paired) {
                        var pin = computerModel.generatePinString()
                        computerModel.pairComputer(index, pin)
                        pairDialog.pin = pin
                        pairDialog.open()
                    } else if (!model.online && model.wakeable) {
                        computerModel.wakeComputer(index)
                    } else {
                        showPcDetailsDialog.pcDetails = model.details
                        showPcDetailsDialog.open()
                    }
                }

                onPressAndHold: {
                    // popup() ensures the menu appears under the mouse cursor
                    if (pcContextMenu.popup) {
                        pcContextMenu.popup()
                    }
                    else {
                        // Qt 5.9 doesn't have popup()
                        pcContextMenu.open()
                    }
                }

                MouseArea {
                    anchors.fill: parent
                    acceptedButtons: Qt.RightButton;
                    onClicked: {
                        parent.pressAndHold()
                    }
                }

                Keys.onMenuPressed: {
                    // We must use open() here so the menu is positioned on
                    // the ItemDelegate and not where the mouse cursor is
                    pcContextMenu.open()
                }

                function requestRemoval() {
                    deletePcDialog.pcUuid = model.uuid
                    deletePcDialog.pcName = model.name
                    deletePcDialog.open()
                }
            }

        }
    }

    Label {
        anchors.centerIn: parent
        width: parent.width - 48
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        visible: !hosts.count
        text: StreamingPreferences.enableMdns ? qsTr("내부망에서 연결 가능한 PC를 찾고 있습니다...") : qsTr("PC 자동 검색이 꺼져 있습니다. PC를 직접 추가하세요.")
    }

    ColumnLayout {
        visible: !!host
        anchors {
            left: narrow ? parent.left : sidebar.right
            top: narrow ? sidebar.bottom : parent.top
            right: parent.right; bottom: parent.bottom
            margins: narrow ? 12 : 24
        }
        spacing: 6
        RowLayout {
            Layout.fillWidth: true
            spacing: 12
            Label {
                Layout.maximumWidth: Math.max(80, parent.width - stateLabel.implicitWidth - 16)
                text: host ? host.record.name : ""
                font.pixelSize: 21; font.bold: true; elide: Text.ElideRight
            }
            Label { id: stateLabel; text: host ? host.stateText : ""; color: "#c4cecd"; font.pixelSize: 14 }
            Item { Layout.fillWidth: true }
        }
        Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: "#3b4143" }
        RowLayout {
            Layout.fillWidth: true
            Layout.topMargin: narrow ? 4 : 9
            Layout.bottomMargin: narrow ? 4 : 9
            spacing: narrow ? 12 : 18
            Image {
                visible: !!primary.selectedApp && primary.selectedApp.hasCover
                source: primary.selectedApp ? primary.selectedApp.cover : ""
                Layout.preferredWidth: narrow ? 54 : 80
                Layout.preferredHeight: narrow ? 72 : 106
                fillMode: Image.PreserveAspectFit
                Accessible.ignored: true
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 3
                Label {
                    Layout.fillWidth: true
                    visible: !!primary.selectedApp
                    text: primary.selectedApp ? primary.selectedApp.displayName : ""
                    elide: Text.ElideRight; font.pixelSize: narrow ? 21 : 26; font.bold: true
                }
                Button {
                    id: primary
                    property var selectedApp: apps.item ? apps.item.currentItem : null
                    enabled: !!host && !host.record.statusUnknown && (!apps.canShowApps || !!selectedApp)
                    text: !host ? "" : !host.record.online && host.record.wakeable ? qsTr("Wake PC")
                        : !host.record.online || !host.record.serverSupported ? qsTr("View Details")
                        : !host.record.paired ? qsTr("Pair") : selectedApp && selectedApp.isRunning ? qsTr("Resume") : qsTr("Connect")
                    Accessible.name: selectedApp ? selectedApp.displayName + ", " + text : text
                    implicitHeight: 44
                    leftPadding: 16; rightPadding: 16
                    background: Rectangle {
                        radius: 5; color: primary.enabled ? accent : "#384042"
                        border.width: primary.activeFocus ? 3 : 0; border.color: "white"
                    }
                    contentItem: Label {
                        text: primary.text; font.pixelSize: 15; font.bold: true
                        color: primary.enabled ? "#152725" : "#bdc7c6"
                        horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                    }
                    onClicked: {
                        if (selectedApp) selectedApp.launchOrResumeSelectedApp(true)
                        else if (host) host.activateHost()
                    }
                    Keys.onReturnPressed: clicked()
                    Keys.onEnterPressed: clicked()
                    Keys.onLeftPressed: hosts.forceActiveFocus()
                    Keys.onDownPressed: if (apps.item) apps.item.forceActiveFocus()
                }
            }
        }
        Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: "#3b4143" }
        Label { visible: apps.canShowApps; text: qsTr("Apps"); font.pixelSize: 15; font.bold: true; Layout.topMargin: narrow ? 2 : 10 }
        Loader {
            id: apps
            Layout.fillWidth: true; Layout.fillHeight: true
            property var selectedHost: host
            property string selectedUuid: host ? host.hostUuid : ""
            readonly property bool canShowApps: !!host && !host.record.statusUnknown && host.record.online && host.record.paired && host.record.serverSupported
            function reload() {
                source = ""
                if (canShowApps && selectedUuid.length > 0)
                    setSource("AppView.qml", {computerUuid: selectedUuid, embedded: true,
                              pageActive: Qt.binding(function() { return workbench.StackView.status === StackView.Active }),
                              selectionColor: selectedColor, focusColor: accent})
            }
            onCanShowAppsChanged: Qt.callLater(reload)
            onSelectedUuidChanged: Qt.callLater(reload)
            onSelectedHostChanged: Qt.callLater(reload)
            Connections {
                target: apps.item
                function onFocusHostsRequested() { hosts.forceActiveFocus() }
                function onFocusActionRequested() { primary.forceActiveFocus() }
            }
            KeyNavigation.left: hosts
            KeyNavigation.up: primary
        }
    }

    ErrorMessageDialog {
        id: errorDialog

        // Using Setup-Guide here instead of Troubleshooting because it's likely that users
        // will arrive here by forgetting to enable GameStream or not forwarding ports.
    }

    NavigableMessageDialog {
        id: pairDialog
        closePolicy: Popup.CloseOnEscape

        // don't allow edits to the rest of the window while open
        property string pin : "0000"
        property bool pairingInProgress: false
        onAboutToShow: pairingInProgress = true
        onAboutToHide: pairingInProgress = false
        text:qsTr("Please enter %1 on your host PC. This dialog will close when pairing is completed.").arg(pin)+"\n\n"+
             qsTr("If your host PC is running Sunshine, navigate to the Sunshine web UI to enter the PIN.")
        standardButtons: Dialog.Cancel
        onRejected: {
            // FIXME: We should interrupt pairing here
        }
    }

    NavigableMessageDialog {
        id: deletePcDialog
        // don't allow edits to the rest of the window while open
        property string pcUuid : ""
        property string pcName : ""
        text: qsTr("Are you sure you want to remove '%1'?").arg(pcName)
        standardButtons: Dialog.Yes | Dialog.No

        onAccepted: {
            computerModel.deleteComputer(pcUuid)
        }
    }

    NavigableMessageDialog {
        id: testConnectionDialog
        closePolicy: Popup.CloseOnEscape
        standardButtons: Dialog.Ok

        onAboutToShow: {
            testConnectionDialog.text = qsTr("Moonlight is testing your network connection to determine if any required ports are blocked.") + "\n\n" + qsTr("This may take a few seconds…")
            showSpinner = true
        }

        function connectionTestComplete(result, blockedPorts)
        {
            if (result === -1) {
                text = qsTr("The network test could not be performed because none of Moonlight's connection testing servers were reachable from this PC. Check your Internet connection or try again later.")
                imageSrc = "qrc:/res/baseline-warning-24px.svg"
            }
            else if (result === 0) {
                text = qsTr("This network does not appear to be blocking Moonlight. If you still have trouble connecting, check your PC's firewall settings.") + "\n\n" + qsTr("If you are trying to stream over the Internet, install the Moonlight Internet Hosting Tool on your gaming PC and run the included Internet Streaming Tester to check your gaming PC's Internet connection.")
                imageSrc = "qrc:/res/baseline-check_circle_outline-24px.svg"
            }
            else {
                text = qsTr("Your PC's current network connection seems to be blocking Moonlight. Streaming over the Internet may not work while connected to this network.") + "\n\n" + qsTr("The following network ports were blocked:") + "\n"
                text += blockedPorts
                imageSrc = "qrc:/res/baseline-error_outline-24px.svg"
            }

            // Stop showing the spinner and show the image instead
            showSpinner = false
        }
    }

    NavigableDialog {
        id: renamePcDialog
        property string label: qsTr("Enter the new name for this PC:")
        property string originalName
        property string pcUuid : "";

        standardButtons: Dialog.Ok | Dialog.Cancel

        onOpened: {
            // Force keyboard focus on the textbox so keyboard navigation works
            editText.forceActiveFocus()
        }

        onClosed: {
            editText.clear()
        }

        onAccepted: {
            if (editText.text) {
                computerModel.renameComputer(pcUuid, editText.text)
            }
        }

        ColumnLayout {
            Label {
                text: renamePcDialog.label
                font.bold: true
            }

            TextField {
                id: editText
                placeholderText: renamePcDialog.originalName
                Layout.fillWidth: true
                focus: true

                Keys.onReturnPressed: {
                    renamePcDialog.accept()
                }

                Keys.onEnterPressed: {
                    renamePcDialog.accept()
                }
            }
        }
    }

    NavigableMessageDialog {
        id: showPcDetailsDialog
        property string pcDetails : "";
        text: showPcDetailsDialog.pcDetails
        imageSrc: "qrc:/res/baseline-help_outline-24px.svg"
        standardButtons: Dialog.Ok
    }

}
