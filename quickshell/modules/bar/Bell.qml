import QtQuick
import qs.services

Island {
    Pill {
        popover: "notifications"

        Stat {
            icon: Macd.settings.dnd ? "bell-off" : "bell"
            text: Notifications.all.length + Updates.pending || ""
        }
    }
}
