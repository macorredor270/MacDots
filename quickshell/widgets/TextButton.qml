import QtQuick
import qs.theme

Rectangle {
    id: root

    property alias text: label.text
    property bool primary

    signal clicked

    Accessible.name: text
    Accessible.role: Accessible.Button
    Accessible.onPressAction: clicked()
    activeFocusOnTab: true
    border.color: activeFocus ? Colors.borderStrong : primary ? "transparent" : Colors.border
    color: primary ? Colors.action : mouse.pressed ? Colors.pressed : mouse.containsMouse ? Colors.hover : Colors.subtle
    implicitHeight: 28
    implicitWidth: label.implicitWidth + Metrics.space3 * 2
    opacity: !enabled ? 0.4 : primary && mouse.containsMouse ? 0.88 : 1
    radius: Metrics.radiusSmall

    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()

    Behavior on color {
        ColorAnimation {
            duration: Motion.fast
        }
    }

    Label {
        id: label

        anchors.centerIn: parent
        color: root.primary ? Colors.actionText : Colors.text
        width: Math.min(implicitWidth, root.width - Metrics.space3 * 2)
        font.pixelSize: Typography.small
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        hoverEnabled: true

        onClicked: root.clicked()
    }
}
