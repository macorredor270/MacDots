import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.theme
import qs.widgets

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

    // Centred, but it gives way when a side grows into the middle.
    Clock {
        x: Math.round(Math.max(leftSide.width, Math.min((parent.width - width) / 2, rightSide.x - width)))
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

    Separator {
        anchors.bottom: parent.bottom
        width: parent.width
    }
}
