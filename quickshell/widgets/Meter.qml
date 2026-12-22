import QtQuick
import qs.theme

Rectangle {
    id: root

    property real percent
    property alias fill: bar.color

    color: Colors.track
    implicitHeight: 4
    radius: height / 2

    Rectangle {
        id: bar

        color: Colors.text
        height: parent.height
        radius: parent.radius
        width: parent.width * Math.max(0, Math.min(100, root.percent)) / 100

        Behavior on width {
            NumberAnimation {
                duration: Motion.normal
                easing.type: Motion.easing
            }
        }
    }
}
