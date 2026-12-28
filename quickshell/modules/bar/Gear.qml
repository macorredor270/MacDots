import QtQuick
import qs.services
import qs.theme

Pill {
    acceptedButtons: Qt.LeftButton
    rightPadding: Metrics.space3
    tooltip: I18n.tr("settings.title")

    onClicked: Windows.toggle("settings")

    Stat {
        icon: "settings"
    }
}
