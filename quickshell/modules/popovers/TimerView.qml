pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Multi-timer view with one-click duration and Pomodoro presets.
ColumnLayout {
    id: root

    property int customHours: 0
    property int customMinutes: 5
    property int customSeconds: 0

    function stepValue(current: int, delta: int, max: int): int {
        return (current + delta + (max + 1)) % (max + 1);
    }

    function startCustom(): void {
        const total = customHours * 3600 + customMinutes * 60 + customSeconds;
        if (total <= 0)
            return;
        ClockTools.startTimer(total, labelField.text);
        labelField.text = "";
    }

    spacing: Metrics.space3

    // Quick duration presets (flush 2-row grid: durations + Pomodoro).
    ColumnLayout {
        Layout.fillWidth: true
        spacing: Metrics.space1 + 2

        RowLayout {
            Layout.fillWidth: true
            spacing: Metrics.space1 + 2

            Repeater {
                model: [
                    {
                        text: "1m",
                        seconds: 60
                    },
                    {
                        text: "5m",
                        seconds: 300
                    },
                    {
                        text: "10m",
                        seconds: 600
                    },
                    {
                        text: "15m",
                        seconds: 900
                    },
                    {
                        text: "30m",
                        seconds: 1800
                    }
                ]

                TextButton {
                    required property var modelData

                    Layout.fillWidth: true
                    text: modelData.text

                    onClicked: ClockTools.startTimer(modelData.seconds, "")
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Metrics.space1 + 2

            Repeater {
                model: [
                    {
                        text: `${I18n.tr("clock.timer.pomodoro")} 25m`,
                        seconds: 1500,
                        label: I18n.tr("clock.timer.pomodoro")
                    },
                    {
                        text: `${I18n.tr("clock.timer.break")} 5m`,
                        seconds: 300,
                        label: I18n.tr("clock.timer.break")
                    },
                    {
                        text: `${I18n.tr("clock.timer.break")} 15m`,
                        seconds: 900,
                        label: I18n.tr("clock.timer.break")
                    }
                ]

                TextButton {
                    required property var modelData

                    Layout.fillWidth: true
                    text: modelData.text

                    onClicked: ClockTools.startTimer(modelData.seconds, modelData.label)
                }
            }
        }
    }

    // Custom H:M:S creator (supports click and mouse wheel on each column).
    Rectangle {
        Layout.fillWidth: true
        border.color: Colors.line
        border.width: 1
        color: Colors.window
        implicitHeight: creatorCol.implicitHeight + Metrics.space3 * 2
        radius: Metrics.radiusControl

        ColumnLayout {
            id: creatorCol

            anchors.fill: parent
            anchors.margins: Metrics.space3
            spacing: Metrics.space2

            RowLayout {
                Layout.alignment: Qt.AlignHCenter
                spacing: Metrics.space2

                Repeater {
                    model: ["h", "m", "s"]

                    Item {
                        id: spinner

                        required property string modelData
                        readonly property int value: modelData === "h" ? root.customHours : modelData === "m" ? root.customMinutes : root.customSeconds
                        property int wheelAccum: 0

                        function bump(delta: int): void {
                            if (modelData === "h")
                                root.customHours = root.stepValue(root.customHours, delta, 23);
                            else if (modelData === "m")
                                root.customMinutes = root.stepValue(root.customMinutes, delta, 59);
                            else
                                root.customSeconds = root.stepValue(root.customSeconds, delta, 59);
                        }

                        implicitHeight: 54
                        implicitWidth: 82

                        Column {
                            anchors.centerIn: parent
                            spacing: 2

                            Row {
                                anchors.horizontalCenter: parent.horizontalCenter
                                spacing: 2

                                IconButton {
                                    icon: "minus"
                                    iconSize: 12
                                    implicitHeight: 24
                                    implicitWidth: 24
                                    label: "-"

                                    onClicked: spinner.bump(-1)
                                }

                                Label {
                                    anchors.verticalCenter: parent.verticalCenter
                                    font.pixelSize: 18
                                    font.weight: Font.DemiBold
                                    horizontalAlignment: Text.AlignHCenter
                                    text: ClockTools.pad2(spinner.value)
                                    width: 28
                                }

                                IconButton {
                                    icon: "plus"
                                    iconSize: 12
                                    implicitHeight: 24
                                    implicitWidth: 24
                                    label: "+"

                                    onClicked: spinner.bump(1)
                                }
                            }

                            Label {
                                anchors.horizontalCenter: parent.horizontalCenter
                                color: Colors.textMuted
                                font.pixelSize: Typography.small
                                text: spinner.modelData
                            }
                        }

                        WheelHandler {
                            onWheel: event => {
                                if (event.angleDelta.y === 0)
                                    return;
                                spinner.wheelAccum += event.angleDelta.y;
                                if (Math.abs(spinner.wheelAccum) >= 120) {
                                    spinner.bump(spinner.wheelAccum > 0 ? 1 : -1);
                                    spinner.wheelAccum = 0;
                                }
                            }
                        }
                    }
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Metrics.space2

                Field {
                    id: labelField

                    Layout.fillWidth: true
                    placeholder: I18n.tr("clock.label")

                    onAccepted: root.startCustom()
                }

                TextButton {
                    enabled: root.customHours * 3600 + root.customMinutes * 60 + root.customSeconds > 0
                    primary: true
                    text: I18n.tr("clock.start")

                    onClicked: root.startCustom()
                }
            }
        }
    }

    // Active timers list.
    Flickable {
        Layout.fillWidth: true
        Layout.preferredHeight: Math.min(timersCol.implicitHeight, 260)
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        contentHeight: timersCol.implicitHeight
        visible: ClockTools.timers.length > 0

        ColumnLayout {
            id: timersCol

            spacing: Metrics.space2
            width: parent.width

            Repeater {
                model: ScriptModel {
                    objectProp: "id"
                    values: ClockTools.timers
                }

                Rectangle {
                    id: card

                    required property var modelData
                    readonly property real remaining: ClockTools.remainingOf(modelData)
                    readonly property real progress: modelData.totalMs > 0 ? Math.max(0, Math.min(1, remaining / modelData.totalMs)) : 0

                    Layout.fillWidth: true
                    border.color: modelData.finished ? Colors.accent : Colors.line
                    border.width: 1
                    color: Colors.window
                    implicitHeight: timerCol.implicitHeight + Metrics.space2 * 2
                    radius: Metrics.radiusControl

                    ColumnLayout {
                        id: timerCol

                        anchors.fill: parent
                        anchors.margins: Metrics.space2
                        spacing: Metrics.space2

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Metrics.space2

                            Column {
                                Layout.fillWidth: true
                                spacing: 2

                                Label {
                                    color: card.modelData.finished ? Colors.accent : Colors.text
                                    font.pixelSize: 20
                                    font.weight: Font.DemiBold
                                    text: ClockTools.formatDuration(card.remaining, false)
                                    width: parent.width
                                }

                                Label {
                                    color: Colors.textMuted
                                    font.pixelSize: Typography.small
                                    text: card.modelData.label || ClockTools.formatDuration(card.modelData.totalMs, false)
                                    width: parent.width
                                }
                            }

                            TextButton {
                                text: "+1m"

                                onClicked: ClockTools.addMinute(card.modelData.id)
                            }

                            IconButton {
                                filled: card.modelData.running
                                icon: card.modelData.running ? "pause-dark" : "timer"
                                label: I18n.tr(card.modelData.running ? "clock.pause" : "clock.resume")

                                onClicked: ClockTools.toggleTimer(card.modelData.id)
                            }

                            IconButton {
                                icon: "refresh"
                                label: I18n.tr("clock.reset")

                                onClicked: ClockTools.resetTimer(card.modelData.id)
                            }

                            IconButton {
                                icon: "close"
                                label: I18n.tr("clock.delete")

                                onClicked: ClockTools.removeTimer(card.modelData.id)
                            }
                        }

                        Rectangle {
                            Layout.fillWidth: true
                            color: Colors.control
                            implicitHeight: 3
                            radius: 1.5

                            Rectangle {
                                color: card.modelData.finished ? Colors.warning : Colors.accent
                                height: parent.height
                                radius: parent.radius
                                width: Math.round(parent.width * card.progress)
                            }
                        }
                    }
                }
            }
        }
    }

    Label {
        Layout.alignment: Qt.AlignHCenter
        Layout.bottomMargin: Metrics.space1
        color: Colors.textMuted
        font.pixelSize: Typography.small
        text: I18n.tr("clock.timer.empty")
        visible: ClockTools.timers.length === 0
    }
}
