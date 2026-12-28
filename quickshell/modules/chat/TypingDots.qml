pragma ComponentBehavior: Bound
import QtQuick
import qs.theme

// Someone is writing.
Row {
    id: root

    spacing: 4

    Repeater {
        model: 3

        Rectangle {
            id: dot

            required property int index

            color: Colors.textMuted
            height: 6
            opacity: 0.35
            radius: 3
            width: 6

            SequentialAnimation {
                loops: Animation.Infinite
                running: Motion.active && root.visible

                PauseAnimation {
                    duration: dot.index * 140
                }

                NumberAnimation {
                    duration: 260
                    easing.type: Easing.InOutSine
                    property: "opacity"
                    target: dot
                    to: 1
                }

                NumberAnimation {
                    duration: 260
                    easing.type: Easing.InOutSine
                    property: "opacity"
                    target: dot
                    to: 0.35
                }

                PauseAnimation {
                    duration: (2 - dot.index) * 140 + 200
                }
            }
        }
    }
}
