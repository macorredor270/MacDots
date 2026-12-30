import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.services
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

    Component.onDestruction: Popovers.setBarHover(root.screen.name, false)

    HoverHandler {
        onHoveredChanged: Popovers.setBarHover(root.screen.name, hovered)
    }

    // The empty space opens the menu of the system, only with the right button.
    MouseArea {
        acceptedButtons: Qt.RightButton
        anchors.fill: parent

        onClicked: event => Popovers.toggleBarMenu(root.screen, event.x)
    }

    Row {
        id: leftSide

        height: parent.height
        spacing: Metrics.space1
        x: Metrics.space1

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

        x: Math.round(Math.max(leftSide.x + leftSide.width + indicators.width, Math.min((parent.width - width) / 2, rightSide.x - width)))
    }

    Row {
        id: rightSide

        anchors.right: parent.right
        anchors.rightMargin: Metrics.space1
        height: parent.height
        spacing: 2

        // What changes goes first, so the icons of the corner keep their place.
        System {}

        Tray {}

        Output {}

        Bell {}

        Gear {}
    }

    Separator {
        anchors.bottom: parent.bottom
        width: parent.width
    }
}
