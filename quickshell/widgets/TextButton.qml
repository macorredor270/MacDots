import QtQuick
import qs.theme

Rectangle {
    id: root

    property alias text: label.text
    // The action of the window: one at most.
    property bool primary

    signal clicked

    Accessible.name: text
    Accessible.role: Accessible.Button
    Accessible.onPressAction: {
        if (enabled)
            clicked();
    }
    activeFocusOnTab: true
    border.color: activeFocus ? Colors.accent : "transparent"
    border.width: 2
    color: primary ? Colors.text : mouse.pressed ? Colors.track : mouse.containsMouse ? Colors.pressed : Colors.control
    implicitHeight: Metrics.control
    implicitWidth: label.implicitWidth + Metrics.space3 * 2
    opacity: !enabled ? 0.4 : primary && mouse.containsMouse ? 0.88 : 1
    radius: Metrics.radiusControl

    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()

    scale: mouse.pressed ? 0.94 : 1

    Behavior on scale {
        Glide {
            duration: Motion.normal
        }
    }

    Behavior on color {
        ColorAnimation {
            duration: Motion.fast
        }
    }

    Label {
        id: label

        anchors.centerIn: parent
        color: root.primary ? Colors.window : Colors.text
        width: Math.max(0, Math.min(implicitWidth, root.width - Metrics.space3 * 2))
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        hoverEnabled: true

        onClicked: root.clicked()
    }
}
