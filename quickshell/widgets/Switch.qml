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
    Accessible.onPressAction: toggled(!checked)
    activeFocusOnTab: true
    border.color: activeFocus ? Colors.borderStrong : "transparent"
    color: checked ? Colors.action : Colors.track
    implicitHeight: 18
    implicitWidth: 32
    opacity: enabled ? 1 : 0.4
    radius: height / 2

    Keys.onReturnPressed: toggled(!checked)
    Keys.onSpacePressed: toggled(!checked)

    Behavior on color {
        ColorAnimation {
            duration: Motion.normal
        }
    }

    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        color: root.checked ? Colors.actionText : Colors.textMuted
        height: 12
        radius: 6
        width: 12
        x: root.checked ? root.width - width - 3 : 3

        Behavior on x {
            NumberAnimation {
                duration: Motion.normal
                easing.type: Motion.easing
            }
        }
    }

    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor

        onClicked: root.toggled(!root.checked)
    }
}
