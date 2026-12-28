pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Services.Notifications
import Quickshell.Wayland
import qs.services
import qs.theme
import qs.widgets

PanelWindow {
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "macdots-notifications"
    color: "transparent"
    exclusiveZone: 0
    // With room around for the shadow.
    implicitHeight: list.implicitHeight + Metrics.space2 + Metrics.space4
    implicitWidth: list.width + Metrics.space4 * 2
    mask: Region {
        item: list
    }
    screen: Screens.focused
    // An open popover takes their place: they wait instead of covering it.
    visible: Notifications.popups.length > 0 && Popovers.current === ""

    anchors {
        right: true
        top: true
    }

    margins.right: Metrics.space2 - Metrics.space4

    Column {
        id: list

        spacing: Metrics.space2
        width: 340
        x: Metrics.space4
        y: Metrics.space2

        Repeater {
            // Keeps the cards that stay, and with them their timers.
            model: ScriptModel {
                values: Notifications.popups
            }

            Card {
                id: card

                required property Notification modelData

                implicitHeight: content.implicitHeight
                width: list.width

                NotificationCard {
                    id: content

                    note: card.modelData
                    width: parent.width
                }

                HoverHandler {
                    id: pointer
                }

                Timer {
                    interval: 6000
                    running: !content.critical && !pointer.hovered && Popovers.current === ""

                    onTriggered: Notifications.hidePopup(card.modelData.id)
                }

                NumberAnimation on opacity {
                    duration: Motion.normal
                    from: 0
                    to: 1
                }
            }
        }
    }
}
