pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

Step {
    title: I18n.tr("setup.time")

    BigClock {
        Layout.alignment: Qt.AlignHCenter
        size: Typography.greeting
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Metrics.space3
        uniformCellSizes: true

        Repeater {
            model: [[true, "setup.time.24", "18:30"], [false, "setup.time.12", "6:30"]]

            ChoiceCard {
                id: card

                required property var modelData

                Layout.fillWidth: true
                implicitHeight: 72
                label: I18n.tr(modelData[1])
                selected: (Macd.settings.clock24h ?? true) === modelData[0]

                onPicked: Macd.set("clock24h", modelData[0])

                Column {
                    anchors.centerIn: parent
                    spacing: 2

                    Label {
                        anchors.horizontalCenter: parent.horizontalCenter
                        font.pixelSize: Typography.title
                        font.weight: Font.DemiBold
                        text: card.modelData[2]
                    }

                    Label {
                        anchors.horizontalCenter: parent.horizontalCenter
                        color: Colors.textMuted
                        text: card.label
                    }
                }
            }
        }
    }

    Group {
        TimezoneRow {}
    }
}
