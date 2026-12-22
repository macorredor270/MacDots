import QtQuick
import Quickshell
import qs.services
import qs.widgets

Pill {
    acceptedButtons: Qt.RightButton
    opensOnHover: false
    popover: "menu"
    tooltip: I18n.tr("bar.menu")

    onClicked: Quickshell.execDetached(["rofi", "-show", "drun"])

    Icon {
        anchors.verticalCenter: parent.verticalCenter
        name: "mac"
        size: 17
    }
}
