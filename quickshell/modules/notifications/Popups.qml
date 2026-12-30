pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Services.Notifications
import Quickshell.Wayland
import qs.services
import qs.theme
import qs.widgets

PanelWindow {
    id: root

    property bool showing
    // On the screen since the first of these came: before, they would come in with nobody looking.
    property bool ready

    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "macdots-notifications"
    color: "transparent"
    exclusiveZone: 0
    // Tall and fixed: a card that comes or goes does not resize the surface on every frame.
    implicitHeight: Math.round((Screens.focused?.height ?? 1080) * 0.7)
    implicitWidth: list.width + Metrics.space4 * 2
    mask: Region {
        height: list.contentHeight
        width: list.width
        x: list.x
        y: list.y
    }
    screen: Screens.focused
    // An open popover takes their place: they wait instead of covering it.
    visible: showing && Popovers.current === ""

    anchors {
        right: true
        top: true
    }

    margins.right: Metrics.space2 - Metrics.space4

    // The last one is still on its way out.
    Timer {
        id: leaving

        interval: Motion.notificationIn

        onTriggered: {
            root.showing = false;
            root.ready = false;
        }
    }

    FirstFrame {
        shown: root.visible

        onDrawnChanged: {
            if (drawn)
                root.ready = true;
        }
    }

    Connections {
        function onPopupsChanged(): void {
            if (Notifications.popups.length > 0) {
                leaving.stop();
                root.showing = true;
            } else {
                leaving.restart();
            }
        }

        target: Notifications
    }

    ListView {
        id: list

        height: parent.height - y
        interactive: false
        spacing: Metrics.space2
        width: 340
        x: Metrics.space4
        y: Metrics.space2

        add: Transition {
            NumberAnimation {
                duration: Motion.normal
                easing.type: Motion.easing
                from: 0
                property: "opacity"
                to: 1
            }

            NumberAnimation {
                duration: Motion.notificationIn
                easing.type: Motion.easing
                from: 80
                property: "x"
                to: 0
            }
        }
        displaced: Transition {
            NumberAnimation {
                duration: Motion.notificationIn
                easing.type: Motion.easing
                property: "y"
            }

            // One that was still coming in when another pushed it.
            NumberAnimation {
                duration: Motion.normal
                property: "opacity"
                to: 1
            }

            NumberAnimation {
                duration: Motion.notificationIn
                easing.type: Motion.easing
                property: "x"
                to: 0
            }
        }
        // Keeps the cards that stay, and with them their timers.
        model: ScriptModel {
            values: root.ready ? Notifications.popups : []
        }
        remove: Transition {
            NumberAnimation {
                duration: Motion.popoverClose
                property: "opacity"
                to: 0
            }

            NumberAnimation {
                duration: Motion.notificationIn
                easing.type: Motion.easing
                property: "x"
                to: 80
            }
        }

        delegate: Card {
            id: card

            required property Notification modelData

            implicitHeight: content.implicitHeight
            width: list.width

            NotificationCard {
                id: content

                note: card.modelData
                width: parent.width
            }

            // Dismissed, it keeps what it says until it is out.
            RetainableLock {
                locked: true
                object: card.modelData
            }

            HoverHandler {
                id: pointer
            }

            Timer {
                interval: Motion.notificationAutoHide
                running: !content.critical && !pointer.hovered && Popovers.current === ""

                onTriggered: {
                    if (card.modelData)
                        Notifications.hidePopup(card.modelData.id);
                }
            }
        }
    }
}
