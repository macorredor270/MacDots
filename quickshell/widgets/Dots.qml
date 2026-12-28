pragma ComponentBehavior: Bound
import QtQuick
import qs.theme

// How far one is in something with steps.
Row {
    id: root

    required property int count
    required property int current

    Accessible.name: `${current + 1} / ${count}`
    Accessible.role: Accessible.StaticText
    spacing: Metrics.space2 - 2

    Repeater {
        model: root.count

        Rectangle {
            required property int index
            readonly property bool here: index === root.current

            color: Colors.text
            height: 6
            opacity: here ? 1 : 0.28
            radius: 3
            width: here ? 20 : 6

            Behavior on opacity {
                Glide {}
            }

            Behavior on width {
                Glide {}
            }
        }
    }
}
