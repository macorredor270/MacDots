import QtQuick
import qs.services

Island {
    Pill {
        popover: "notifications"

        Stat {
            icon: "bell"
            text: Notifications.all.length + Updates.pending || ""
        }
    }
}
