import QtQuick
import qs.theme
import qs.widgets

// Icon and value.
Row {
    id: root

    property bool dimmed
    property alias icon: image.name
    property alias text: label.text
    property alias color: label.color
    // Longest text the value can have: its room is reserved so that the bar never moves.
    property alias widest: room.text

    anchors.verticalCenter: parent?.verticalCenter
    spacing: Metrics.space1 + 1

    Icon {
        id: image

        anchors.verticalCenter: parent.verticalCenter
        opacity: root.dimmed ? 0.3 : 0.65
    }

    TextMetrics {
        id: room

        font: label.font
    }

    Label {
        id: label

        width: Math.max(implicitWidth, room.advanceWidth)

        font.family: Typography.mono
        font.pixelSize: Typography.small

        anchors.verticalCenter: parent.verticalCenter
    }
}
