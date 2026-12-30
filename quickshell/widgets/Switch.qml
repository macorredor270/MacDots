import QtQuick
import qs.theme

Rectangle {
    id: root

    required property string label
    property bool checked

    signal toggled(checked: bool)

    Accessible.checkable: true
    Accessible.checked: checked
    Accessible.name: label
    Accessible.role: Accessible.CheckBox
    Accessible.onPressAction: {
        if (enabled)
            toggled(!checked);
    }
    activeFocusOnTab: true
    color: checked ? Colors.accent : Colors.track
    implicitHeight: 20
    implicitWidth: 36
    opacity: enabled ? 1 : 0.4
    radius: height / 2

    Keys.onReturnPressed: toggled(!checked)
    Keys.onSpacePressed: toggled(!checked)

    Behavior on color {
        ColorAnimation {
            duration: Motion.normal
        }
    }

    // Apart from the switch: on it, the accent would not be seen.
    Rectangle {
        anchors.fill: parent
        anchors.margins: -4
        border.color: Colors.accent
        border.width: 2
        color: "transparent"
        radius: height / 2
        visible: root.activeFocus
    }

    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        color: root.checked ? Colors.accentText : Colors.text
        height: 14
        radius: 7
        // Pressed, it leans towards where it is going.
        width: mouse.pressed ? 18 : 14
        x: root.checked ? root.width - width - 3 : 3

        Behavior on x {
            Glide {}
        }

        Behavior on width {
            Glide {}
        }
    }

    MouseArea {
        id: mouse

        anchors.fill: parent

        onClicked: root.toggled(!root.checked)
    }
}
