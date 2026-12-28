import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

Pill {
    acceptedButtons: Qt.RightButton
    leftPadding: Metrics.space3
    popover: "menu"
    tooltip: I18n.tr("bar.menu")

    onClicked: Quickshell.execDetached(["rofi", "-show", "drun"])

    Icon {
        anchors.verticalCenter: parent.verticalCenter
        name: "mac"
        size: 20
    }
}
