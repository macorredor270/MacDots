pragma ComponentBehavior: Bound
import QtQuick
import qs.theme

// One bar per value, from 0 to 100.
Item {
    id: root

    required property var values
    required property color color

    Rectangle {
        anchors.fill: parent
        color: Colors.track
        opacity: 0.4
        radius: Metrics.radius / 2
    }

    Repeater {
        model: root.values.length

        Item {
            id: bar

            required property int index
            readonly property real slot: root.width / root.values.length

            height: root.height
            width: Math.max(1, slot - 2)
            x: index * slot

            Rectangle {
                anchors.bottom: parent.bottom
                color: root.color
                height: parent.height * Math.min(100, root.values[bar.index] ?? 0) / 100
                radius: 1
                width: parent.width
            }
        }
    }
}
