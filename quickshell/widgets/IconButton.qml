import QtQuick
import qs.theme

Rectangle {
    id: root

    required property string label
    property alias icon: image.name
    property alias iconSize: image.size
    property bool active
    property bool filled

    signal clicked

    Accessible.name: label
    Accessible.role: Accessible.Button
    Accessible.onPressAction: clicked()
    activeFocusOnTab: true
    border.color: activeFocus ? Colors.borderStrong : "transparent"
    color: filled ? Colors.action : mouse.pressed ? Colors.pressed : mouse.containsMouse || active ? Colors.hover : "transparent"
    implicitHeight: Metrics.control
    implicitWidth: implicitHeight
    opacity: enabled ? 1 : 0.35
    radius: filled ? height / 2 : Metrics.radiusSmall

    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()

    Behavior on color {
        ColorAnimation {
            duration: Motion.fast
        }
    }

    Icon {
        id: image

        anchors.centerIn: parent
        opacity: root.filled || root.active || mouse.containsMouse ? 1 : 0.7
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        hoverEnabled: true

        onClicked: root.clicked()
    }
}
