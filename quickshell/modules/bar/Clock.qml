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
        text: clock.date.toLocaleDateString(Qt.locale(Macd.language), I18n.tr("date.short"))
    }

    // The clock of the lock screen, in small.
    Label {
        id: time

        anchors.verticalCenter: parent.verticalCenter
        font.family: Macd.settings.lockFont ?? Typography.family
        font.pixelSize: Typography.page
        font.weight: Macd.settings.lockClockWeight ?? Font.DemiBold
        text: Qt.formatDateTime(clock.date, (Macd.settings.clock24h ?? true) ? "HH:mm" : "h:mm AP")
        // Not every letter has figures of one width: a 1 would move the date.
        width: Math.ceil(widest.advanceWidth)

        TextMetrics {
            id: widest

            font: time.font
            text: time.text.replace(/\d/g, "0")
        }
    }
}
