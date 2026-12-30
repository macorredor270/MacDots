pragma ComponentBehavior: Bound
import QtQuick
import qs.theme
import qs.widgets

// How windows make room for each other, in small.
Rectangle {
    id: root

    // Where each window goes when there are one, two or three: x, y, width and height, in halves.
    readonly property var places: [[[0, 0, 2, 2]], [[0, 0, 1, 2], [1, 0, 1, 2]], [[0, 0, 1, 2], [1, 0, 1, 1], [1, 1, 1, 1]]]
    readonly property var turns: [1, 2, 3, 2]
    property int turn: Motion.active ? 0 : 2
    readonly property var now: places[turns[turn] - 1]
    readonly property real gap: Metrics.space2 - 2

    border.color: Colors.line
    color: Colors.window
    implicitHeight: 168
    radius: Metrics.radiusMenu

    Timer {
        interval: Motion.greeting / 2
        repeat: true
        running: Motion.active && root.visible

        onTriggered: root.turn = (root.turn + 1) % root.turns.length
    }

    Repeater {
        model: 3

        Rectangle {
            id: tile

            required property int index
            readonly property bool open: index < root.now.length
            // The one that is not there waits where it will come in.
            readonly property var place: open ? root.now[index] : root.places[2][index]
            readonly property real half: (root.width - root.gap * 3) / 2
            readonly property real tall: (root.height - root.gap * 3) / 2

            border.color: index === root.now.length - 1 ? Colors.outline : Colors.line
            color: Colors.pressed
            height: place[3] * tall + (place[3] - 1) * root.gap
            opacity: open ? 1 : 0
            radius: Metrics.radiusControl
            scale: open ? 1 : 0.9
            width: place[2] * half + (place[2] - 1) * root.gap
            x: root.gap + place[0] * (half + root.gap)
            y: root.gap + place[1] * (tall + root.gap)

            Behavior on height {
                Glide {}
            }

            Behavior on opacity {
                Glide {}
            }

            Behavior on scale {
                Glide {}
            }

            Behavior on width {
                Glide {}
            }

            Behavior on x {
                enabled: tile.open

                Glide {}
            }

            Behavior on y {
                enabled: tile.open

                Glide {}
            }
        }
    }
}
