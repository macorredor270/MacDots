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

    readonly property int cell: 34
    readonly property var locale: Qt.locale(Macd.language)
    // First day of the month on show.
    property date shown: new Date(clock.date.getFullYear(), clock.date.getMonth(), 1)

    function move(months: int): void {
        shown = new Date(shown.getFullYear(), shown.getMonth() + months, 1);
    }

    focus: true
    spacing: Metrics.space2

    Keys.onLeftPressed: move(-1)
    Keys.onRightPressed: move(1)

    SystemClock {
        id: clock

        precision: SystemClock.Hours
    }

    RowLayout {
        spacing: Metrics.space1

        Label {
            Layout.fillWidth: true
            Layout.leftMargin: Metrics.space2
            font.capitalization: Font.Capitalize
            font.pixelSize: Typography.title
            font.weight: Font.DemiBold
            text: `${root.locale.standaloneMonthName(root.shown.getMonth())} ${root.shown.getFullYear()}`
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
        columns: 7

        Repeater {
            model: 7

            Label {
                required property int index

                color: Colors.textFaint
                font.pixelSize: Typography.caption
                height: 24
                horizontalAlignment: Text.AlignHCenter
                text: root.locale.standaloneDayName((index + 1) % 7, Locale.ShortFormat)
                width: root.cell
            }
        }

        Repeater {
            model: Month.days(root.shown.getFullYear(), root.shown.getMonth())

            Rectangle {
                id: day

                required property var modelData
                readonly property bool today: modelData.toDateString() === clock.date.toDateString()

                color: today ? Colors.accent : "transparent"
                height: root.cell
                radius: height / 2
                width: root.cell

                Label {
                    anchors.centerIn: parent
                    color: {
                        if (day.today)
                            return Colors.actionText;
                        return day.modelData.getMonth() === root.shown.getMonth() ? Colors.text : Colors.textFaint;
                    }
                    font.pixelSize: Typography.small
                    font.weight: day.today ? Font.Bold : Font.Medium
                    text: day.modelData.getDate()
                }
            }
        }
    }
}
