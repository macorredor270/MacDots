import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.services
import qs.theme
import qs.widgets

// One window per screen: draws the open popover under the part of the bar that owns it.
PanelWindow {
    id: root

    required property var modelData
    readonly property bool opened: Popovers.current !== "" && Popovers.screen === modelData
    readonly property var pages: ({
            menu: "Menu.qml",
            workspaces: "WorkspaceMap.qml",
            media: "Media.qml",
            calendar: "Calendar.qml",
            system: "System.qml",
            connections: "Connections.qml",
            notifications: "NotificationCenter.qml",
            tray: "TrayMenu.qml"
        })

    WlrLayershell.keyboardFocus: Popovers.deliberate || Popovers.pinned || Popovers.overCard ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "macdots-popover"
    color: "transparent"
    exclusiveZone: 0
    implicitHeight: card.height + Metrics.space2
    implicitWidth: card.width
    screen: modelData
    visible: opened

    // Only when it opens: going along the bar just swaps the content.
    onOpenedChanged: {
        if (opened)
            appear.restart();
    }

    anchors {
        left: true
        top: true
    }

    margins {
        left: Math.round(Math.max(Metrics.space2, Math.min(modelData.width - card.width - Metrics.space2, Popovers.center - card.width / 2)))
    }

    FocusScope {
        anchors.fill: parent
        focus: true

        Keys.onEscapePressed: Popovers.close()

        // Covers the gap with the bar too, so crossing it does not close anything.
        HoverHandler {
            onHoveredChanged: Popovers.overCard = hovered
        }

        Card {
            id: card

            height: loader.height + Metrics.space4 * 2
            width: loader.width + Metrics.space4 * 2
            y: Metrics.space2

            Loader {
                id: loader

                focus: true
                source: root.opened ? Qt.resolvedUrl(root.pages[Popovers.current]) : ""
                x: Metrics.space4
                y: Metrics.space4
            }
        }

        ParallelAnimation {
            id: appear

            NumberAnimation {
                duration: Motion.normal
                from: 0
                property: "opacity"
                target: card
                to: 1
            }

            NumberAnimation {
                duration: Motion.normal
                easing.type: Motion.easing
                from: 0
                property: "y"
                target: card
                to: Metrics.space2
            }
        }
    }
}
