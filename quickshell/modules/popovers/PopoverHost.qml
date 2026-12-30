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
            workspaces: "WorkspaceMap.qml",
            barMenu: "BarMenu.qml",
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

    onVisibleChanged: {
        if (!visible && Popovers.current === "")
            Popovers.flushAfterClose();
    }

    // Only the card catches the pointer: the rest of the surface lets it through.
    mask: Region {
        height: card.height + Metrics.space2
        width: card.width
        x: card.x
    }

    property string page

    // The pointer has been on it or on the bar: opened with the keyboard, it waits for whoever comes.
    property bool visited
    readonly property bool pointed: over.hovered || held.active || Popovers.overBar
    // Something half written does not go away on its own.
    readonly property bool writing: (loader.Window.activeFocusItem?.selectByMouse ?? false) && (loader.Window.activeFocusItem?.length ?? 0) > 0

    // Taking the focus makes the pointer blink over the bar, and that is not a visit.
    Timer {
        interval: Motion.fast
        running: root.opened && root.pointed && !root.visited

        onTriggered: root.visited = true
    }

    Timer {
        interval: Motion.popoverLeave
        running: root.opened && root.visited && !root.pointed && !root.writing

        onTriggered: Popovers.close()
    }

    Binding {
        property: "page"
        restoreMode: Binding.RestoreNone
        target: root
        value: root.pages[Popovers.current] ?? ""
        when: root.opened
    }

    function come(): void {
        if (!opened || !first.drawn)
            return;
        // Once its content is built.
        Qt.callLater(() => {
            if (root.opened)
                appear.restart();
        });
    }

    // Only when it opens: going along the bar just swaps the content.
    onOpenedChanged: {
        visited = false;
        if (opened) {
            disappear.stop();
            come();
        } else {
            appear.stop();
            disappear.restart();
        }
    }

    // It stays until a click anywhere else; those on the bars are for their buttons.
    HyprlandFocusGrab {
        active: root.opened
        windows: root.opened ? [root, ...new Set(Object.values(Popovers.anchors).map(anchor => anchor?.QsWindow?.window).filter(Boolean))] : []

        onCleared: Popovers.close()
    }

    anchors {
        left: true
        top: true
    }

    margins {
        left: {
            const gap = Math.max(Metrics.space2, Macd.settings.gapsOut ?? Metrics.space2);
            return Math.round(Math.max(gap, Math.min(modelData.width - card.width - gap, Popovers.center - card.width / 2))) - card.x;
        }
    }

    FocusScope {
        anchors.fill: parent
        focus: true

        Keys.onEscapePressed: Popovers.close()

        FirstFrame {
            id: first

            shown: root.visible

            onDrawnChanged: root.come()
        }

        Card {
            id: card

            height: loader.height + Metrics.space4 * 2
            width: loader.width + Metrics.space4 * 2
            opacity: 0
            scale: 0.95
            transformOrigin: Item.Top

            HoverHandler {
                id: over
            }

            // A slider dragged beyond the edge is still in use.
            PointHandler {
                id: held
            }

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

                    // Going along the bar, the new content fades in inside the card.
                    onLoaded: {
                        if (card.opacity === 1)
                            swap.restart();
                    }

                    NumberAnimation {
                        id: swap

                        duration: Motion.normal
                        from: 0
                        property: "opacity"
                        target: loader
                        to: 1
                    }
                }
            }
        }

        SequentialAnimation {
            id: appear

            PauseAnimation {
                duration: Motion.sharedOpenDelay
            }

            ParallelAnimation {
                NumberAnimation {
                    duration: Motion.popoverOpen
                    easing.type: Motion.popoverEasing
                    property: "opacity"
                    target: card
                    to: 1
                }

                NumberAnimation {
                    duration: Motion.popoverOpen
                    easing.type: Motion.popoverEasing
                    from: Math.max(0, Metrics.space2 - Motion.popoverSlideY)
                    property: "y"
                    target: card
                    to: Metrics.space2
                }

                NumberAnimation {
                    duration: Motion.popoverOpen
                    easing.type: Motion.popoverEasing
                    property: "scale"
                    target: card
                    to: 1
                }
            }
        }

        // Leaving is quicker than arriving.
        ParallelAnimation {
            id: disappear

            NumberAnimation {
                duration: Motion.popoverClose
                easing.type: Motion.popoverEasing
                property: "opacity"
                target: card
                to: 0
            }

            NumberAnimation {
                duration: Motion.popoverClose
                easing.type: Motion.popoverEasing
                property: "scale"
                target: card
                to: 0.95
            }
        }
    }
}
