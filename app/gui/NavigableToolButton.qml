import QtQuick 2.0
import QtQuick.Controls 2.2
import QtQuick.Layouts 1.3

ToolButton {
    property string iconSource

    activeFocusOnTab: true

    icon.source: iconSource
    // Keep the owner toolbar icon size fixed at 32px. It is independent of the
    // button geometry, so it cannot feed back into the button width (the loop
    // upstream fixed by sizing from height).
    icon.width: 32
    icon.height: 32

    // Keep the Material highlight aligned with the compact desktop toolbar.
    Layout.preferredHeight: parent.height

    function activate() {
        if (visible && enabled) {
            clicked()
        }
    }

    Keys.onReturnPressed: {
        activate()
    }

    Keys.onEnterPressed: {
        activate()
    }

    Keys.onRightPressed: {
        nextItemInFocusChain(true).forceActiveFocus(Qt.TabFocus)
    }

    Keys.onLeftPressed: {
        nextItemInFocusChain(false).forceActiveFocus(Qt.TabFocus)
    }
}
