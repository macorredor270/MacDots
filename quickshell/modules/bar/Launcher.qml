import QtQuick
import qs.services
import qs.theme
import qs.widgets

Pill {
    acceptedButtons: Qt.LeftButton
    highlighted: Home.opened
    leftPadding: Metrics.space2
    rightPadding: Metrics.space2
    tooltip: I18n.tr("bar.menu")

    onClicked: Home.toggle("")

    Icon {
        anchors.verticalCenter: parent.verticalCenter
        name: "mac"
        size: 18
    }
}
