import QtQuick
import QtQuick.Layouts
import qs.theme
import qs.utils
import qs.widgets

Rectangle {
    id: root

    required property var process
    property bool selected
    property bool current

    signal clicked

    Accessible.description: process.command
    Accessible.name: process.name
    Accessible.role: Accessible.ListItem
    Accessible.onPressAction: clicked()
    border.color: current ? Colors.borderStrong : "transparent"
    color: selected ? Colors.pressed : mouse.containsMouse ? Colors.hover : "transparent"
    implicitHeight: 28
    radius: Metrics.radiusSmall

    RowLayout {
        spacing: Metrics.space3

        anchors {
            fill: parent
            leftMargin: Metrics.space2
            rightMargin: Metrics.space2
        }

        Cell {
            Layout.preferredWidth: 64
            text: root.process.pid
        }

        Label {
            Layout.fillWidth: true
            text: mouse.containsMouse && root.process.command ? root.process.command : root.process.name
        }

        Cell {
            Layout.preferredWidth: 90
            text: root.process.user
        }

        Cell {
            Layout.preferredWidth: 40
            text: root.process.state
        }

        Cell {
            Layout.preferredWidth: 70
            color: root.process.cpu >= 50 ? Colors.warning : Colors.text
            horizontalAlignment: Text.AlignRight
            text: `${root.process.cpu.toFixed(1)}%`
        }

        Cell {
            Layout.preferredWidth: 80
            color: Colors.text
            horizontalAlignment: Text.AlignRight
            text: Units.size(root.process.memory)
        }
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        hoverEnabled: true

        onClicked: root.clicked()
    }

    component Cell: Label {
        color: Colors.textMuted
        font.family: Typography.mono
        font.pixelSize: Typography.caption
    }
}
