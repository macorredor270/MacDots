import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.theme

PanelWindow {
    id: root

    required property var modelData

    WlrLayershell.namespace: "macdots-bar"
    color: "transparent"
    implicitHeight: Metrics.barHeight + Metrics.space2
    screen: modelData

    anchors {
        left: true
        right: true
        top: true
    }

    Item {
        anchors {
            fill: parent
            leftMargin: Metrics.space2
            rightMargin: Metrics.space2
            topMargin: Metrics.space2
        }

        Island {
            id: leftSide

            anchors.left: parent.left

            Launcher {}

            WorkspaceDots {
                screen: root.screen
            }

            Media {}
        }

        // Centred, but it gives way when a side grows into the middle.
        Island {
            x: Math.max(leftSide.width + Metrics.space2, Math.min((parent.width - width) / 2, rightSide.x - width - Metrics.space2))

            Clock {}
        }

        Row {
            id: rightSide

            anchors.right: parent.right
            spacing: Metrics.space2

            Tray {}

            Island {
                System {}

                Output {}
            }

            Bell {}

            Gear {}
        }
    }
}
