import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.theme

// Written on the picture, and against the edges of the screen: a corner is enough to reach what is in it.
PanelWindow {
    id: root

    required property var modelData

    WlrLayershell.namespace: "macdots-bar"
    color: Colors.bar
    implicitHeight: Metrics.barHeight
    screen: modelData

    anchors {
        left: true
        right: true
        top: true
    }

    Row {
        id: leftSide

        height: parent.height

        Launcher {}

        WorkspaceNumbers {
            screen: root.screen
        }

        Media {}
    }

    // Beside the clock, which stays centred while they come and go.
    Indicators {
        id: indicators

        anchors.right: clock.left
    }

    // Centred, but it gives way when a side grows into the middle.
    Clock {
        id: clock

        x: Math.round(Math.max(leftSide.width + indicators.width, Math.min((parent.width - width) / 2, rightSide.x - width)))
    }

    Row {
        id: rightSide

        anchors.right: parent.right
        height: parent.height

        Tray {}

        Output {}

        System {}

        Bell {}

        Gear {}
    }
}
