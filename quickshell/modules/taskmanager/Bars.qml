pragma ComponentBehavior: Bound
import QtQuick
import qs.theme

// One bar per value, from 0 to 100.
Item {
    id: root

    required property var values
    required property color color

    Repeater {
        model: root.values.length

        Rectangle {
            id: bar

            required property int index
            readonly property real slot: root.width / root.values.length

            color: Colors.track
            height: root.height
            radius: 1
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
