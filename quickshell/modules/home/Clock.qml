import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// With the letter, the size and the weight chosen for the lock screen.
Column {
    id: root

    required property string fontFamily

    spacing: Metrics.space1

    SystemClock {
        id: clock

        precision: SystemClock.Minutes
    }

    Label {
        id: time

        font.family: root.fontFamily
        font.pixelSize: Math.round(Math.min(Macd.settings.lockClockSize ?? 112, Screen.height * 0.22))
        font.weight: Macd.settings.lockClockWeight ?? Font.DemiBold
        leftPadding: -ink.tightBoundingRect.x
        text: Qt.formatTime(clock.date, Macd.settings.clock24h ?? true ? "HH:mm" : "h:mm")

        TextMetrics {
            id: ink

            font: time.font
            text: time.text
        }
    }

    Label {
        font.family: root.fontFamily
        font.pixelSize: Typography.lockDate
        text: clock.date.toLocaleDateString(Qt.locale(Macd.language), Locale.LongFormat)
    }
}
