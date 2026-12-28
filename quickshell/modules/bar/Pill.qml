import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Part of an island that reacts to the pointer; it can own a popover or a tooltip.
Rectangle {
    id: root

    default property alias content: row.data
    property alias spacing: row.spacing
    property string tooltip
    property string popover
    property bool opensOnHover: true
    property int acceptedButtons: Qt.NoButton
    property int padding: Metrics.space2
    readonly property ShellScreen screen: QsWindow.window?.screen ?? null
    readonly property bool active: popover !== "" && Popovers.isOpen(root)
    readonly property alias pointed: mouse.containsMouse

    signal clicked(button: int)
    signal scrolled(up: bool)

    Accessible.name: tooltip || popover
    Accessible.role: Accessible.Button
    color: mouse.pressed || active ? Colors.pressed : mouse.containsMouse ? Colors.hover : "transparent"
    implicitHeight: Metrics.control
    implicitWidth: row.implicitWidth + padding * 2
    radius: Metrics.radiusControl

    Component.onDestruction: Popovers.unregister(root)
    onScreenChanged: {
        if (popover && screen)
            Popovers.register(root);
    }

    Behavior on color {
        ColorAnimation {
            duration: Motion.fast
        }
    }

    MouseArea {
        id: mouse

        // A wheel notch is 120 units; touchpads send it in small pieces.
        property int wheel: 0

        acceptedButtons: root.acceptedButtons | (root.popover ? Qt.LeftButton : Qt.NoButton)
        anchors.fill: parent
        hoverEnabled: true

        onClicked: event => {
            if (root.popover && event.button === Qt.LeftButton)
                Popovers.toggle(root);
            else
                root.clicked(event.button);
        }
        onContainsMouseChanged: {
            if (!root.popover)
                return;
            if (containsMouse)
                Popovers.enter(root);
            else
                Popovers.leave();
        }
        onWheel: event => {
            wheel += event.angleDelta.y;
            if (Math.abs(wheel) >= 120) {
                root.scrolled(wheel > 0);
                wheel = 0;
            }
        }
    }

    Row {
        id: row

        anchors.centerIn: parent
        height: parent.height
        spacing: Metrics.space3
    }

    Tooltip {
        anchor.item: root
        shown: mouse.containsMouse && Popovers.current === ""
        text: root.tooltip
    }
}
