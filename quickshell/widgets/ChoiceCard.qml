import QtQuick
import qs.theme

// One of a few options that are better seen than read.
Rectangle {
    id: root

    required property string label
    property bool selected

    signal picked

    Accessible.checked: selected
    Accessible.name: label
    Accessible.role: Accessible.RadioButton
    Accessible.onPressAction: {
        if (enabled)
            picked();
    }
    activeFocusOnTab: true
    border.color: selected ? Colors.text : activeFocus ? Colors.accent : Colors.line
    border.width: selected || activeFocus ? 2 : 1
    color: mouse.containsMouse || selected ? Colors.pressed : Colors.control
    radius: Metrics.radiusMenu
    scale: mouse.pressed ? 0.97 : 1

    Keys.onReturnPressed: picked()
    Keys.onSpacePressed: picked()

    Behavior on color {
        ColorAnimation {
            duration: Motion.fast
        }
    }

    Behavior on scale {
        Glide {
            duration: Motion.normal
        }
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        hoverEnabled: true

        onClicked: root.picked()
    }
}
