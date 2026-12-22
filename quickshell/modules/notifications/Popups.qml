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
    implicitHeight: Math.max(1, list.implicitHeight)
    implicitWidth: 340
    screen: Screens.focused
    visible: Notifications.popups.length > 0

    anchors {
        right: true
        top: true
    }

    margins {
        right: Metrics.space2
        top: Metrics.space2
    }

    Column {
        id: list

        spacing: Metrics.space2
        width: parent.width

        Repeater {
            // Keeps the cards that stay, and with them their timers.
            model: ScriptModel {
                values: Notifications.popups
            }

            NotificationCard {
                id: card

                required property Notification modelData

                note: modelData
                width: list.width

                HoverHandler {
                    id: pointer
                }

                Timer {
                    interval: 6000
                    running: !card.critical && !pointer.hovered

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
