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
            anchors.left: parent.left

            Launcher {}

            WorkspaceDots {
                screen: root.screen
            }

            Media {}
        }

        Island {
            anchors.horizontalCenter: parent.horizontalCenter

            Clock {}
        }

        Row {
            anchors.right: parent.right
            spacing: Metrics.space2

            Tray {
                window: root
            }

            Island {
                System {}

                Output {}
            }

            Bell {}

            Gear {}
        }
    }
}
