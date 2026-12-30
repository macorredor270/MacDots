import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Part of the bar that reacts to the pointer; it can own a popover or a tooltip.
Item {
    id: root

    default property alias content: row.data
    property alias spacing: row.spacing
    property string tooltip
    property string popover
    property int acceptedButtons: Qt.NoButton
    property bool highlighted: false
    property bool hoverBackdrop: true
    property int leftPadding: Metrics.space1 + 2
    property int rightPadding: Metrics.space1 + 2
    readonly property ShellScreen screen: QsWindow.window?.screen ?? null
    readonly property bool active: popover !== "" && Popovers.isOpen(root)
    readonly property bool hovered: mouse.containsMouse

    signal clicked(button: int)
    signal scrolled(up: bool)

    Accessible.name: tooltip || popover
    Accessible.role: Accessible.Button
    implicitHeight: Metrics.barHeight
    implicitWidth: row.implicitWidth + leftPadding + rightPadding

    Component.onDestruction: Popovers.unregister(root)
    onPopoverChanged: {
        if (popover && screen)
            Popovers.register(root);
        else
            Popovers.unregister(root);
    }
    onScreenChanged: {
        if (popover && screen)
            Popovers.register(root);
        else
            Popovers.unregister(root);
    }

    // Flat at rest; subtle rounded ghost highlight only on hover or when open.
    Rectangle {
        readonly property int insetX: Math.max(0, Math.min(root.leftPadding - 1, root.rightPadding - 1, 5))

        anchors.bottom: parent.bottom
        anchors.bottomMargin: 4
        anchors.top: parent.top
        anchors.topMargin: 3
        color: mouse.pressed ? Colors.pressed : root.active || root.highlighted ? Colors.control : root.hoverBackdrop && mouse.containsMouse ? Colors.hover : "transparent"
        radius: Metrics.radiusControl
        visible: root.hoverBackdrop || root.active || root.highlighted
        width: row.implicitWidth + insetX * 2
        x: root.leftPadding - insetX

        Behavior on color {
            ColorAnimation {
                duration: Motion.fast
            }
        }
    }

    MouseArea {
        id: mouse

        // A wheel notch is 120 units; touchpads send it in small pieces.
        property int wheel: 0
        // Clicking dismisses the hover tooltip until the pointer leaves.
        property bool tooltipDismissed: false

        acceptedButtons: root.acceptedButtons | (root.popover ? Qt.LeftButton : Qt.NoButton)
        anchors.fill: parent
        hoverEnabled: true

        onClicked: event => {
            tooltipDismissed = true;
            if (root.popover && event.button === Qt.LeftButton)
                Popovers.toggle(root);
            else
                root.clicked(event.button);
        }
        onExited: {
            tooltipDismissed = false;
            wheel = 0;
        }
        onPressed: tooltipDismissed = true
        onWheel: event => {
            if (event.angleDelta.y === 0)
                return;
            wheel += event.angleDelta.y;
            if (Math.abs(wheel) >= 120) {
                root.scrolled(wheel > 0);
                wheel = 0;
            }
        }
    }

    Row {
        id: row

        height: parent.height
        spacing: Metrics.space2
        x: root.leftPadding
    }

    LazyLoader {
        active: root.tooltip !== "" && mouse.containsMouse && !mouse.tooltipDismissed && Popovers.current === ""

        Tooltip {
            shown: mouse.containsMouse && !mouse.tooltipDismissed && Popovers.current === ""
            target: root
            text: root.tooltip
        }
    }
}
