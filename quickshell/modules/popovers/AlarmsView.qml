pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Persistent alarms with weekday repeats, toggles and snooze.
ColumnLayout {
    id: root

    readonly property var locale: Qt.locale(Macd.language)
    property int newHour: 7
    property int newMinute: 30
    property var newDays: []

    function toggleDay(day: int): void {
        if (newDays.includes(day))
            newDays = newDays.filter(other => other !== day);
        else
            newDays = [...newDays, day].sort();
    }

    function dayShort(day: int): string {
        const text = locale.standaloneDayName((day + 1) % 7, Locale.NarrowFormat);
        return text.toUpperCase();
    }

    function describeDays(days: var): string {
        if (!days || days.length === 0)
            return I18n.tr("clock.alarms.once");
        if (days.length === 7)
            return I18n.tr("clock.alarms.daily");
        return days.map(day => dayShort(day)).join(" · ");
    }

    function createAlarm(): void {
        ClockTools.addAlarm(newHour, newMinute, alarmLabel.text, newDays);
        alarmLabel.text = "";
        newDays = [];
    }

    spacing: Metrics.space3

    // New alarm creator.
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
            spacing: Metrics.space2 + 2

            RowLayout {
                Layout.alignment: Qt.AlignHCenter
                spacing: Metrics.space2

                Item {
                    implicitHeight: 34
                    implicitWidth: 96

                    Row {
                        anchors.centerIn: parent
                        spacing: 4

                        IconButton {
                            icon: "minus"
                            iconSize: 12
                            implicitHeight: 24
                            implicitWidth: 24
                            label: "-"

                            onClicked: root.newHour = (root.newHour + 23) % 24
                        }

                        Label {
                            anchors.verticalCenter: parent.verticalCenter
                            font.pixelSize: 22
                            font.weight: Font.DemiBold
                            horizontalAlignment: Text.AlignHCenter
                            text: ClockTools.pad2(root.newHour)
                            width: 34
                        }

                        IconButton {
                            icon: "plus"
                            iconSize: 12
                            implicitHeight: 24
                            implicitWidth: 24
                            label: "+"

                            onClicked: root.newHour = (root.newHour + 1) % 24
                        }
                    }

                    WheelHandler {
                        property int accum: 0

                        onWheel: event => {
                            if (event.angleDelta.y === 0)
                                return;
                            accum += event.angleDelta.y;
                            if (Math.abs(accum) >= 120) {
                                root.newHour = (root.newHour + (accum > 0 ? 1 : 23)) % 24;
                                accum = 0;
                            }
                        }
                    }
                }

                Label {
                    color: Colors.textMuted
                    font.pixelSize: 20
                    font.weight: Font.DemiBold
                    text: ":"
                }

                Item {
                    implicitHeight: 34
                    implicitWidth: 96

                    Row {
                        anchors.centerIn: parent
                        spacing: 4

                        IconButton {
                            icon: "minus"
                            iconSize: 12
                            implicitHeight: 24
                            implicitWidth: 24
                            label: "-"

                            onClicked: root.newMinute = (root.newMinute + 59) % 60
                        }

                        Label {
                            anchors.verticalCenter: parent.verticalCenter
                            font.pixelSize: 22
                            font.weight: Font.DemiBold
                            horizontalAlignment: Text.AlignHCenter
                            text: ClockTools.pad2(root.newMinute)
                            width: 34
                        }

                        IconButton {
                            icon: "plus"
                            iconSize: 12
                            implicitHeight: 24
                            implicitWidth: 24
                            label: "+"

                            onClicked: root.newMinute = (root.newMinute + 1) % 60
                        }
                    }

                    WheelHandler {
                        property int accum: 0

                        onWheel: event => {
                            if (event.angleDelta.y === 0)
                                return;
                            accum += event.angleDelta.y;
                            if (Math.abs(accum) >= 120) {
                                root.newMinute = (root.newMinute + (accum > 0 ? 1 : 59)) % 60;
                                accum = 0;
                            }
                        }
                    }
                }
            }

            // Weekday repeat chips (Mon..Sun).
            Row {
                Layout.alignment: Qt.AlignHCenter
                spacing: 6

                Repeater {
                    model: 7

                    Rectangle {
                        id: dayChip

                        required property int index
                        readonly property bool chosen: root.newDays.includes(index)

                        color: chosen ? Colors.accent : chipMouse.containsMouse ? Colors.hover : Colors.control

                        Behavior on color {
                            ColorAnimation {
                                duration: Motion.fast
                            }
                        }
                        height: 26
                        radius: Metrics.radiusControl
                        width: 32

                        Label {
                            anchors.centerIn: parent
                            color: dayChip.chosen ? Colors.accentText : Colors.textMuted
                            font.pixelSize: Typography.small
                            font.weight: dayChip.chosen ? Font.DemiBold : Font.Normal
                            text: root.dayShort(dayChip.index)
                        }

                        MouseArea {
                            id: chipMouse

                            anchors.fill: parent
                            hoverEnabled: true

                            onClicked: root.toggleDay(dayChip.index)
                        }
                    }
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Metrics.space2

                Field {
                    id: alarmLabel

                    Layout.fillWidth: true
                    placeholder: I18n.tr("clock.label")

                    onAccepted: root.createAlarm()
                }

                TextButton {
                    primary: true
                    text: I18n.tr("clock.add")

                    onClicked: root.createAlarm()
                }
            }
        }
    }

    // Saved alarms list.
    Flickable {
        Layout.fillWidth: true
        Layout.preferredHeight: Math.min(alarmsCol.implicitHeight, 260)
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        contentHeight: alarmsCol.implicitHeight
        visible: ClockTools.alarms.length > 0

        ColumnLayout {
            id: alarmsCol

            spacing: Metrics.space2
            width: parent.width

            Repeater {
                model: ScriptModel {
                    objectProp: "id"
                    values: ClockTools.alarms
                }

                Rectangle {
                    id: alarmCard

                    required property var modelData

                    Layout.fillWidth: true
                    border.color: Colors.line
                    border.width: 1
                    color: Colors.window
                    implicitHeight: alarmRow.implicitHeight + Metrics.space2 * 2
                    radius: Metrics.radiusControl

                    RowLayout {
                        id: alarmRow

                        anchors.fill: parent
                        anchors.margins: Metrics.space2
                        spacing: Metrics.space2

                        Column {
                            Layout.fillWidth: true
                            opacity: alarmCard.modelData.enabled ? 1 : 0.45
                            spacing: 2

                            Label {
                                font.pixelSize: 18
                                font.weight: Font.DemiBold
                                text: ClockTools.formatTime(alarmCard.modelData.hour, alarmCard.modelData.minute)
                                width: parent.width
                            }

                            Label {
                                color: Colors.textMuted
                                font.pixelSize: Typography.small
                                text: [alarmCard.modelData.label, root.describeDays(alarmCard.modelData.days)].filter(Boolean).join(" · ")
                                width: parent.width
                            }
                        }

                        Switch {
                            checked: alarmCard.modelData.enabled
                            label: ClockTools.formatTime(alarmCard.modelData.hour, alarmCard.modelData.minute)

                            onToggled: ClockTools.toggleAlarm(alarmCard.modelData.id)
                        }

                        IconButton {
                            icon: "close"
                            label: I18n.tr("clock.delete")

                            onClicked: ClockTools.removeAlarm(alarmCard.modelData.id)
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
        text: I18n.tr("clock.alarms.empty")
        visible: ClockTools.alarms.length === 0
    }
}
