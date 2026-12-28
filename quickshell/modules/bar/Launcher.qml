import QtQuick
import qs.services
import qs.theme
import qs.widgets

Pill {
    acceptedButtons: Qt.LeftButton
    leftPadding: Metrics.space3
    tooltip: I18n.tr("bar.menu")

    onClicked: Home.toggle("")

    Icon {
        anchors.verticalCenter: parent.verticalCenter
        name: "mac"
        size: 20
    }
}
