pragma ComponentBehavior: Bound
import QtQuick

// Under a menu or a notification. Drawn by hand: the software renderer has no effects.
Repeater {
    id: root

    required property Rectangle under
    // How far it goes; whoever uses it leaves that room around.
    readonly property int reach: 16

    model: reach / 2

    Rectangle {
        required property int index

        anchors.centerIn: parent
        anchors.verticalCenterOffset: 4
        color: "#0a000000"
        height: root.under.height + index * 3
        radius: root.under.radius + index * 1.5
        width: root.under.width + index * 3
        z: -1
    }
}
