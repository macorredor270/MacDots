import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Middle click stops a ringing timer or alarm immediately.
Pill {
    acceptedButtons: Qt.MiddleButton
    highlighted: ClockTools.ringing
    leftPadding: Metrics.space2 + 2
    popover: "calendar"
    rightPadding: Metrics.space2 + 2
    spacing: Metrics.space2
    tooltip: ClockTools.nextAlarmText !== "" ? `${I18n.tr("clock.alarms")} · ${ClockTools.nextAlarmText}` : ""

    onClicked: {
        if (ClockTools.ringing)
            ClockTools.dismissRinging();
    }

    SystemClock {
        id: clock

        precision: SystemClock.Minutes
    }

    Label {
        anchors.verticalCenter: parent.verticalCenter
        color: Colors.textMuted
        text: clock.date.toLocaleDateString(Qt.locale(Macd.language), I18n.tr("date.short"))
    }

    Label {
        anchors.verticalCenter: parent.verticalCenter
        font.weight: Font.DemiBold
        text: Qt.formatDateTime(clock.date, (Macd.settings.clock24h ?? true) ? "HH:mm" : "h:mm AP")
    }

    // Live native timer, stopwatch or alarm status right beside the time.
    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        color: ClockTools.ringing ? Colors.accent : "transparent"
        height: 20
        radius: 5
        visible: ClockTools.barMode !== ""
        width: statusRow.implicitWidth + (ClockTools.ringing ? Metrics.space2 : 0)

        Row {
            id: statusRow

            anchors.centerIn: parent
            spacing: Metrics.space1

            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: ClockTools.ringingTimer !== null ? "timer" : ClockTools.ringingAlarm !== null || ClockTools.barMode === "alarm" ? "alarm" : ClockTools.barMode === "stopwatch" ? "stopwatch" : "timer"
                opacity: ClockTools.ringing ? 1 : 0.75
                size: 15
            }

            Label {
                anchors.verticalCenter: parent.verticalCenter
                color: ClockTools.ringing ? Colors.accentText : ClockTools.barMode === "alarm" ? Colors.textMuted : Colors.text
                font.weight: ClockTools.ringing || ClockTools.barMode === "timer" ? Font.DemiBold : Font.Normal
                text: ClockTools.barText
            }
        }
    }
}
