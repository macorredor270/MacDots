pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

Step {
    about: I18n.tr("setup.hello.about")
    room: Metrics.sceneWide
    title: I18n.tr("setup.language")

    GridLayout {
        Layout.fillWidth: true
        columnSpacing: Metrics.space3
        columns: 3
        rowSpacing: Metrics.space3
        uniformCellWidths: true

        Repeater {
            model: I18n.languages

            ChoiceCard {
                id: card

                required property var modelData

                Layout.fillWidth: true
                implicitHeight: 72
                label: modelData.name
                selected: Macd.language === modelData.id

                onPicked: Macd.send("set_language", {
                    language: modelData.id
                })

                Column {
                    anchors.left: parent.left
                    anchors.leftMargin: Metrics.space4
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 2

                    Label {
                        font.pixelSize: Typography.title
                        font.weight: Font.DemiBold
                        text: card.modelData.name
                    }

                    Label {
                        color: Colors.textMuted
                        text: card.modelData.greeting
                    }
                }

                Icon {
                    anchors.right: parent.right
                    anchors.rightMargin: Metrics.space4
                    anchors.verticalCenter: parent.verticalCenter
                    name: "check"
                    opacity: card.selected ? 1 : 0

                    Behavior on opacity {
                        Glide {}
                    }
                }
            }
        }
    }
}
