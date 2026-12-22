import QtQuick
import qs.services

Island {
    Pill {
        acceptedButtons: Qt.LeftButton
        tooltip: I18n.tr("settings.title")

        onClicked: Windows.toggle("settings")

        Stat {
            icon: "settings"
            text: ""
        }
    }
}
