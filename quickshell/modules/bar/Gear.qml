import QtQuick
import qs.services
import qs.theme

Pill {
    acceptedButtons: Qt.LeftButton
    leftPadding: 6
    rightPadding: Metrics.space2
    tooltip: I18n.tr("settings.title")

    onClicked: Windows.toggle("settings")

    Stat {
        icon: "settings"
        iconSize: Metrics.icon
    }
}
