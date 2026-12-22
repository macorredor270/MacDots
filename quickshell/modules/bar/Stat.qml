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

    anchors.verticalCenter: parent?.verticalCenter
    spacing: Metrics.space1 + 1

    Icon {
        id: image

        anchors.verticalCenter: parent.verticalCenter
        opacity: root.dimmed ? 0.3 : 0.65
    }

    Label {
        id: label

        font.family: Typography.mono
        font.pixelSize: Typography.small

        anchors.verticalCenter: parent.verticalCenter
    }
}
