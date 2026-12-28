import QtQuick
import qs.services
import qs.theme

Pill {
    leftPadding: 6
    popover: "notifications"
    rightPadding: 6
    tooltip: I18n.tr("notifications.title")

    Stat {
        icon: Macd.settings.dnd ? "bell-off" : "bell"
        iconSize: Metrics.icon

        // Something is waiting; how many, inside. A number would move the rest of the bar.
        Rectangle {
            anchors.right: parent.right
            anchors.top: parent.top
            border.color: Colors.window
            border.width: 1.5
            color: Colors.accent
            height: 8
            radius: 4
            visible: Notifications.all.length + Updates.pending > 0
            width: 8
        }
    }
}
