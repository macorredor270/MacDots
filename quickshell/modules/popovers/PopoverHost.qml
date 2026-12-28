import QtQuick
import Quickshell
import Quickshell.Hyprland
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

    WlrLayershell.keyboardFocus: opened ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "macdots-popover"
    color: "transparent"
    exclusiveZone: 0
    // Tall and fixed, so a growing card does not resize the surface on every frame.
    implicitHeight: modelData.height - Metrics.barHeight - Metrics.space4
    implicitWidth: card.width + card.x * 2
    screen: modelData
    // It stays while it fades out, with what it was showing.
    visible: opened || card.opacity > 0

    // Only the card catches the pointer: the rest of the surface lets it through.
    mask: Region {
        height: card.height + Metrics.space2
        width: card.width
        x: card.x
    }

    property string page

    Binding {
        property: "page"
        restoreMode: Binding.RestoreNone
        target: root
        value: root.pages[Popovers.current] ?? ""
        when: root.opened
    }

    // Only when it opens: going along the bar just swaps the content.
    onOpenedChanged: {
        if (opened) {
            disappear.stop();
            appear.restart();
        } else {
            appear.stop();
            disappear.restart();
        }
    }

    // It stays until a click anywhere else; those on the bars are for their buttons.
    HyprlandFocusGrab {
        active: root.opened
        windows: root.opened ? [root, ...new Set(Object.values(Popovers.anchors).map(anchor => anchor.QsWindow.window))] : []

        onCleared: Popovers.close()
    }

    anchors {
        left: true
        top: true
    }

    margins {
        left: Math.round(Math.max(Metrics.space2, Math.min(modelData.width - card.width - Metrics.space2, Popovers.center - card.width / 2))) - card.x
    }

    FocusScope {
        anchors.fill: parent
        focus: true

        Keys.onEscapePressed: Popovers.close()

        Card {
            id: card

            height: loader.height + Metrics.space4 * 2
            width: loader.width + Metrics.space4 * 2
            opacity: 0
            // Room for the shadow.
            x: Metrics.space4
            y: Metrics.space2

            // Unfolding a list grows the card instead of jumping.
            Behavior on height {
                enabled: card.opacity === 1

                NumberAnimation {
                    duration: Motion.normal
                    easing.type: Motion.easing
                }
            }

            FocusScope {
                anchors.fill: parent
                clip: true
                focus: true

                Loader {
                    id: loader

                    focus: true
                    source: root.visible && root.page ? Qt.resolvedUrl(root.page) : ""
                    x: Metrics.space4
                    y: Metrics.space4
                }
            }
        }

        ParallelAnimation {
            id: appear

            NumberAnimation {
                duration: Motion.normal
                easing.type: Motion.easing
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

        // Leaving is quicker than arriving.
        NumberAnimation {
            id: disappear

            duration: Motion.fast
            property: "opacity"
            target: card
            to: 0
        }
    }
}
