import QtQuick
import qs.theme
import qs.widgets

// Icon and, if it has one, its value.
Row {
    id: root

    default property alias badge: image.data
    property bool dimmed
    property real iconOpacity: 1
    property alias icon: image.name
    property alias iconSize: image.size
    property alias text: label.text
    property alias color: label.color

    anchors.verticalCenter: parent?.verticalCenter
    spacing: Metrics.space1

    Icon {
        id: image

        anchors.verticalCenter: parent.verticalCenter
        opacity: root.dimmed ? 0.4 : root.iconOpacity
    }

    Label {
        id: label

        anchors.verticalCenter: parent.verticalCenter
        horizontalAlignment: Text.AlignLeft
        visible: text !== ""
    }
}
