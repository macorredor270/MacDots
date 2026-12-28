import QtQuick
import qs.services
import qs.theme

Pill {
    popover: "notifications"

    Stat {
        icon: Macd.settings.dnd ? "bell-off" : "bell"

        // Something is waiting; how many, inside. A number would move the rest of the bar.
        Rectangle {
            anchors.right: parent.right
            anchors.top: parent.top
            border.color: Colors.window
            border.width: 1
            color: Colors.text
            height: 8
            radius: 4
            visible: Notifications.all.length + Updates.pending > 0
            width: 8
        }
    }
}
