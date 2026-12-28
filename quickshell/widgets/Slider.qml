import QtQuick
import qs.theme

// Shows `value` and asks for a new one with `moved`; the owner decides whether to change it.
Item {
    id: root

    required property string label
    property real value
    property real from: 0
    property real to: 100
    property real step: 5
    // Off inside a page that scrolls: the wheel is for the page, not for what passes below.
    property bool wheel: true
    // While dragging, the handle follows the pointer and not the value that comes back.
    property real dragged: 0
    readonly property real shown: Math.max(0, Math.min(1, ((mouse.pressed ? dragged : value) - from) / Math.max(to - from, 0.001)))

    signal moved(value: real)

    Accessible.name: label
    Accessible.role: Accessible.Slider
    activeFocusOnTab: true
    implicitHeight: 18
    opacity: enabled ? 1 : 0.4

    Keys.onLeftPressed: moved(Math.max(from, value - step))
    Keys.onRightPressed: moved(Math.min(to, value + step))

    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        color: Colors.track
        height: 4
        radius: 2
        width: parent.width

        Rectangle {
            color: Colors.text
            height: parent.height
            radius: 2
            width: parent.width * root.shown
        }
    }

    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        border.color: root.activeFocus ? Colors.accent : "transparent"
        border.width: 2
        color: Colors.text
        height: mouse.containsMouse || mouse.pressed || root.activeFocus ? 14 : 10
        radius: height / 2
        width: height
        x: (root.width - width) * root.shown

        Behavior on height {
            NumberAnimation {
                duration: Motion.fast
            }
        }
    }

    MouseArea {
        id: mouse

        property int turned: 0

        function follow(x: real): void {
            root.dragged = root.from + Math.max(0, Math.min(1, x / width)) * (root.to - root.from);
            root.moved(root.dragged);
        }

        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        hoverEnabled: true
        preventStealing: true

        onPositionChanged: event => {
            if (pressed)
                follow(event.x);
        }
        onPressed: event => follow(event.x)
        onWheel: event => {
            if (!root.wheel) {
                event.accepted = false;
                return;
            }
            turned += event.angleDelta.y;
            if (Math.abs(turned) >= 120) {
                root.moved(Math.max(root.from, Math.min(root.to, root.value + (turned > 0 ? root.step : -root.step))));
                turned = 0;
            }
        }
    }
}
