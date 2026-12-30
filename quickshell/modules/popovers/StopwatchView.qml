pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// High-precision native stopwatch with split lap history.
ColumnLayout {
    spacing: Metrics.space3

    Rectangle {
        Layout.fillWidth: true
        border.color: Colors.line
        border.width: 1
        color: Colors.window
        implicitHeight: 92
        radius: Metrics.radiusControl

        Label {
            anchors.centerIn: parent
            font.pixelSize: 34
            font.weight: Font.DemiBold
            text: ClockTools.formatDuration(ClockTools.stopwatchElapsedMs, true)
        }
    }

    RowLayout {
        Layout.alignment: Qt.AlignHCenter
        spacing: Metrics.space2

        IconButton {
            enabled: ClockTools.stopwatchElapsedMs > 0 || ClockTools.laps.length > 0
            icon: "refresh"
            label: I18n.tr("clock.reset")

            onClicked: ClockTools.resetStopwatch()
        }

        TextButton {
            implicitWidth: 120
            primary: true
            text: I18n.tr(ClockTools.stopwatchRunning ? "clock.pause" : ClockTools.stopwatchElapsedMs > 0 ? "clock.resume" : "clock.start")

            onClicked: ClockTools.toggleStopwatch()
        }

        IconButton {
            enabled: ClockTools.stopwatchRunning || ClockTools.stopwatchElapsedMs > 0
            icon: "flag"
            label: I18n.tr("clock.lap")

            onClicked: ClockTools.lapStopwatch()
        }
    }

    ListView {
        id: lapsList

        Layout.fillWidth: true
        Layout.preferredHeight: Math.min(count * 32, 160)
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        model: ScriptModel {
            objectProp: "number"
            values: ClockTools.laps
        }
        spacing: 4
        visible: count > 0

        delegate: Rectangle {
            required property var modelData

            color: Colors.window
            height: 28
            radius: Metrics.radiusControl
            width: lapsList.width

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Metrics.space2
                anchors.rightMargin: Metrics.space2

                Label {
                    Layout.fillWidth: true
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    text: I18n.tr("clock.lapNumber", modelData.number)
                }

                Label {
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    text: `+${ClockTools.formatDuration(modelData.splitMs, true)}`
                }

                Label {
                    Layout.leftMargin: Metrics.space2
                    font.pixelSize: Typography.small
                    font.weight: Font.DemiBold
                    text: ClockTools.formatDuration(modelData.totalMs, true)
                }
            }
        }
    }
}
