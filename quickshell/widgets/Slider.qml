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
    // While dragging, the handle follows the pointer and not the value that comes back, which also takes a moment at the end.
    property real dragged: 0
    // It glides to a value that comes from outside; the pointer has it at once.
    property real drawn: shown
    readonly property real shown: Math.max(0, Math.min(1, ((mouse.pressed || settling.running ? dragged : value) - from) / Math.max(to - from, 0.001)))

    Behavior on drawn {
        enabled: !mouse.pressed && !settling.running

        Glide {
            duration: Motion.normal
        }
    }

    signal moved(value: real)

    function turn(by: real): void {
        settling.stop();
        moved(Math.max(from, Math.min(to, value + by)));
    }

    Accessible.name: label
    Accessible.role: Accessible.Slider
    activeFocusOnTab: true
    implicitHeight: 20
    opacity: enabled ? 1 : 0.4

    Keys.onLeftPressed: turn(-step)
    Keys.onRightPressed: turn(step)

    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        color: Colors.track
        height: 4
        radius: 2
        width: parent.width

        Rectangle {
            color: Colors.accent
            height: parent.height
            radius: 2
            width: parent.width * root.drawn
        }
    }

    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        border.color: root.activeFocus ? Colors.accent : "transparent"
        border.width: 3
        color: Colors.text
        height: root.activeFocus ? 18 : mouse.containsMouse || mouse.pressed ? 14 : 12
        radius: height / 2
        width: height
        x: (root.width - width) * root.drawn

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
            if (width <= 0)
                return;
            root.dragged = root.from + Math.max(0, Math.min(1, x / width)) * (root.to - root.from);
            root.moved(root.dragged);
        }

        anchors.fill: parent
        hoverEnabled: true
        preventStealing: true

        onPositionChanged: event => {
            if (pressed)
                follow(event.x);
        }
        onPressed: event => follow(event.x)
        onReleased: settling.restart()
        onWheel: event => {
            if (!root.wheel) {
                event.accepted = false;
                return;
            }
            if (event.angleDelta.y === 0)
                return;
            turned += event.angleDelta.y;
            if (Math.abs(turned) >= 120) {
                root.turn(turned > 0 ? root.step : -root.step);
                turned = 0;
            }
        }
    }

    Timer {
        id: settling

        interval: 400
    }
}
