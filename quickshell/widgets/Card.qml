import QtQuick
import qs.theme

// Floating surface: thin border and a line of light along the top edge.
Rectangle {
    id: root

    border.color: Colors.border
    color: Colors.card
    radius: Metrics.radiusCard

    Rectangle {
        anchors.left: parent.left
        anchors.leftMargin: root.radius
        anchors.right: parent.right
        anchors.rightMargin: root.radius
        anchors.top: parent.top
        color: Colors.border
        height: 1
    }
}
