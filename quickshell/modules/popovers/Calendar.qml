pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

ColumnLayout {
    id: root

    readonly property int panelWidth: 380
    readonly property int cell: 52
    readonly property var locale: Qt.locale(Macd.language)
    property Item marked
    // First day of the month on show.
    property date shown: new Date(clock.date.getFullYear(), clock.date.getMonth(), 1)

    function move(months: int): void {
        turn.from = months * 28;
        turn.restart();
        fresh.restart();
        shown = new Date(shown.getFullYear(), shown.getMonth() + months, 1);
    }

    focus: true
    spacing: Metrics.space3
    width: panelWidth

    Keys.onLeftPressed: {
        if (ClockTools.activeTab === "calendar")
            move(-1);
    }
    Keys.onRightPressed: {
        if (ClockTools.activeTab === "calendar")
            move(1);
    }

    SystemClock {
        id: clock

        precision: SystemClock.Hours
    }

    // Ringing alert banner appears at the top regardless of the active tab.
    Rectangle {
        Layout.fillWidth: true
        border.color: Colors.accent
        border.width: 1
        color: Colors.control
        implicitHeight: ringingRow.implicitHeight + Metrics.space2 * 2
        radius: Metrics.radiusControl
        visible: ClockTools.ringing

        RowLayout {
            id: ringingRow

            anchors.fill: parent
            anchors.margins: Metrics.space2
            spacing: Metrics.space2

            Icon {
                name: ClockTools.ringingAlarm !== null ? "alarm" : "timer"
            }

            Column {
                Layout.fillWidth: true
                spacing: 2

                Label {
                    font.weight: Font.DemiBold
                    text: ClockTools.ringingAlarm !== null ? (ClockTools.ringingAlarm.label || I18n.tr("clock.alarms.ringing")) : I18n.tr("clock.timer.done")
                    width: parent.width
                }

                Label {
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    text: ClockTools.ringingAlarm !== null ? ClockTools.ringingAlarm.time : (ClockTools.ringingTimer?.label || "")
                    visible: text !== ""
                    width: parent.width
                }
            }

            TextButton {
                text: I18n.tr("clock.snooze")
                visible: ClockTools.ringingAlarm !== null

                onClicked: ClockTools.snoozeAlarm()
            }

            TextButton {
                primary: true
                text: I18n.tr("clock.stop")

                onClicked: ClockTools.dismissRinging()
            }
        }
    }

    // Segmented mode switcher: Calendar · Timer · Stopwatch · Alarms.
    Rectangle {
        Layout.fillWidth: true
        border.color: Colors.line
        border.width: 1
        color: Colors.window
        implicitHeight: 32
        radius: Metrics.radiusControl + 2

        Highlight {
            across: 26
            extent: root.marked?.width ?? 0
            place: 3 + (root.marked?.x ?? 0)
            shift: 3
            visible: extent > 0
        }

        RowLayout {
            anchors.fill: parent
            anchors.margins: 3
            spacing: 2

            Repeater {
                model: [
                    {
                        id: "calendar",
                        text: I18n.tr("clock.calendar"),
                        activeDot: false
                    },
                    {
                        id: "timer",
                        text: I18n.tr("clock.timer"),
                        activeDot: ClockTools.runningTimer !== null || ClockTools.ringingTimer !== null
                    },
                    {
                        id: "stopwatch",
                        text: I18n.tr("clock.stopwatch"),
                        activeDot: ClockTools.stopwatchRunning
                    },
                    {
                        id: "alarms",
                        text: I18n.tr("clock.alarms"),
                        activeDot: ClockTools.nextAlarmText !== "" || ClockTools.ringingAlarm !== null
                    }
                ]

                Rectangle {
                    id: segment

                    required property var modelData
                    readonly property bool selected: ClockTools.activeTab === modelData.id

                    Layout.fillHeight: true
                    Layout.fillWidth: true
                    Layout.preferredWidth: tabRow.implicitWidth + Metrics.space3
                    color: !selected && segmentMouse.containsMouse ? Colors.hover : "transparent"
                    radius: Metrics.radiusControl

                    Component.onCompleted: {
                        if (selected)
                            root.marked = this;
                    }
                    onSelectedChanged: {
                        if (selected)
                            root.marked = this;
                    }

                    Behavior on color {
                        ColorAnimation {
                            duration: Motion.fast
                        }
                    }

                    Row {
                        id: tabRow

                        anchors.centerIn: parent
                        spacing: 4

                        Label {
                            anchors.verticalCenter: parent.verticalCenter
                            color: segment.selected ? Colors.text : Colors.textMuted
                            font.pixelSize: Typography.small
                            font.weight: segment.selected ? Font.DemiBold : Font.Normal
                            text: segment.modelData.text
                        }

                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            color: Colors.accent
                            height: 5
                            radius: 2.5
                            visible: segment.modelData.activeDot
                            width: 5
                        }
                    }

                    MouseArea {
                        id: segmentMouse

                        anchors.fill: parent
                        hoverEnabled: true

                        onClicked: ClockTools.activeTab = segment.modelData.id
                    }
                }
            }
        }
    }

    // Tab 1: Monthly calendar.
    ColumnLayout {
        Layout.fillWidth: true
        spacing: Metrics.space2
        visible: ClockTools.activeTab === "calendar"

        RowLayout {
            Layout.fillWidth: true
            spacing: Metrics.space1

            Label {
                Layout.fillWidth: true
                Layout.leftMargin: Metrics.space1
                font.pixelSize: Typography.title
                font.weight: Font.DemiBold
                text: `${root.locale.standaloneMonthName(root.shown.getMonth())} ${root.shown.getFullYear()}`.replace(/^./, first => first.toUpperCase())
            }

            IconButton {
                icon: "chevron-left"
                label: I18n.tr("calendar.previous")

                onClicked: root.move(-1)
            }

            TextButton {
                text: I18n.tr("calendar.today")

                onClicked: root.shown = new Date(clock.date.getFullYear(), clock.date.getMonth(), 1)
            }

            IconButton {
                icon: "chevron-right"
                label: I18n.tr("calendar.next")

                onClicked: root.move(1)
            }
        }

        Grid {
            id: month

            property real away

            Layout.alignment: Qt.AlignHCenter
            columns: 7

            transform: Shift {
                along: month.away
            }

            Glide {
                id: turn

                property: "away"
                target: month
                to: 0
            }

            NumberAnimation {
                id: fresh

                duration: Motion.normal
                from: 0
                property: "opacity"
                target: month
                to: 1
            }

            Repeater {
                model: 7

                Label {
                    required property int index

                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    height: 24
                    horizontalAlignment: Text.AlignHCenter
                    text: root.locale.standaloneDayName((index + 1) % 7, Locale.ShortFormat)
                    width: root.cell
                }
            }

            Repeater {
                model: Month.days(root.shown.getFullYear(), root.shown.getMonth())

                Item {
                    id: day

                    required property var modelData
                    readonly property bool today: modelData.toDateString() === clock.date.toDateString()

                    height: 36
                    width: root.cell

                    Rectangle {
                        anchors.centerIn: parent
                        color: day.today ? Colors.accent : dayMouse.containsMouse ? Colors.hover : "transparent"
                        height: 32
                        radius: Metrics.radiusControl
                        width: 32

                        Behavior on color {
                            ColorAnimation {
                                duration: Motion.fast
                            }
                        }

                        Label {
                            anchors.centerIn: parent
                            color: {
                                if (day.today)
                                    return Colors.accentText;
                                return day.modelData.getMonth() === root.shown.getMonth() ? Colors.text : Colors.textMuted;
                            }
                            font.pixelSize: Typography.small
                            font.weight: day.today ? Font.DemiBold : Font.Normal
                            text: day.modelData.getDate()
                        }

                        MouseArea {
                            id: dayMouse

                            anchors.fill: parent
                            hoverEnabled: true
                        }
                    }
                }
            }
        }
    }

    // Tab 2: Native timers + Pomodoro presets.
    TimerView {
        Layout.fillWidth: true
        visible: ClockTools.activeTab === "timer"
    }

    // Tab 3: Native stopwatch with laps.
    StopwatchView {
        Layout.fillWidth: true
        visible: ClockTools.activeTab === "stopwatch"
    }

    // Tab 4: Persistent alarms.
    AlarmsView {
        Layout.fillWidth: true
        visible: ClockTools.activeTab === "alarms"
    }
}
