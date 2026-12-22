import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Rectangle {
    id: root

    required property var row
    property bool selected
    property bool current
    property bool unfolded
    readonly property string image: Apps.icon(row.app)

    signal clicked
    signal unfoldRequested

    Accessible.description: row.detail
    Accessible.name: row.title
    Accessible.role: Accessible.ListItem
    Accessible.onPressAction: clicked()
    border.color: current ? Colors.borderStrong : "transparent"
    color: selected ? Colors.pressed : mouse.containsMouse ? Colors.hover : "transparent"
    implicitHeight: 34
    radius: Metrics.radiusSmall

    MouseArea {
        id: mouse

        anchors.fill: parent
        hoverEnabled: true

        onClicked: root.clicked()
    }

    RowLayout {
        spacing: Metrics.space3

        anchors {
            fill: parent
            leftMargin: Metrics.space2
            rightMargin: Metrics.space2
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.leftMargin: root.row.child ? Metrics.space4 * 2 : 0
            spacing: Metrics.space2

            Item {
                Layout.preferredHeight: 20
                Layout.preferredWidth: 14
                visible: !root.row.child

                Icon {
                    anchors.centerIn: parent
                    name: root.unfolded ? "chevron-down" : "chevron-right"
                    size: 12
                    visible: root.row.count > 1
                }

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    enabled: root.row.count > 1

                    onClicked: root.unfoldRequested()
                }
            }

            Item {
                Layout.preferredHeight: 20
                Layout.preferredWidth: 20
                visible: !root.row.child

                Image {
                    anchors.fill: parent
                    source: root.image
                    sourceSize: Qt.size(40, 40)
                    visible: root.image !== ""
                }

                Icon {
                    anchors.centerIn: parent
                    name: "cpu"
                    opacity: 0.4
                    visible: root.image === ""
                }
            }

            Label {
                text: root.row.count > 1 ? `${root.row.title} (${root.row.count})` : root.row.title
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textFaint
                font.pixelSize: Typography.caption
                text: mouse.containsMouse ? root.row.detail : ""
            }
        }

        Cell {
            Layout.preferredWidth: 80
            color: root.row.cpu >= 25 ? Colors.warning : Colors.text
            text: `${root.row.cpu.toFixed(1)}%`
        }

        Cell {
            Layout.preferredWidth: 100
            text: Units.size(root.row.memory)
        }
    }

    component Cell: Label {
        font.family: Typography.mono
        font.pixelSize: Typography.caption
        horizontalAlignment: Text.AlignRight
    }
}
