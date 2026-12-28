import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.theme

// Against the edges of the screen, so that a corner is enough to reach what is in it.
PanelWindow {
    id: root

    required property var modelData

    WlrLayershell.namespace: "macdots-bar"
    color: Colors.window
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

        // What changes goes first, so the icons of the corner keep their place.
        System {}

        Tray {}

        Output {}

        Bell {}

        Gear {}
    }
}
