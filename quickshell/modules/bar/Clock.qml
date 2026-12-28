import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

Pill {
    popover: "calendar"
    spacing: Metrics.space2

    SystemClock {
        id: clock

        precision: SystemClock.Minutes
    }

    Label {
        anchors.verticalCenter: parent.verticalCenter
        font.weight: Font.DemiBold
        text: Qt.formatDateTime(clock.date, (Macd.settings.clock24h ?? true) ? "HH:mm" : "h:mm AP")
    }

    Label {
        anchors.verticalCenter: parent.verticalCenter
        color: Colors.textMuted
        text: clock.date.toLocaleDateString(Qt.locale(Macd.language), I18n.tr("date.short"))
    }
}
