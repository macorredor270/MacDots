pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Services.Notifications

Singleton {
    id: root

    readonly property int maxPopups: 4
    readonly property int maxHistory: 40
    // Newest first.
    readonly property var all: [...server.trackedNotifications.values].reverse()
    readonly property var popups: all.filter(note => popupIds.includes(note.id)).slice(0, maxPopups)
    property var popupIds: []
    readonly property bool reading: Popovers.current === "notifications"
    property var arrivals: ({})

    function hidePopup(id: int): void {
        popupIds = popupIds.filter(other => other !== id);
    }

    function clear(): void {
        for (const note of all)
            note.dismiss();
    }

    function arrival(note: Notification): string {
        return arrivals[note.id] ?? "";
    }

    function body(note: Notification): string {
        return note.body.replace(/<[^>]*>/g, "");
    }

    onReadingChanged: {
        if (reading)
            popupIds = [];
    }

    NotificationServer {
        id: server

        actionsSupported: true
        imageSupported: true

        onNotification: note => {
            // How long it stays is up to the person, not to each application.
            root.arrivals[note.id] = Qt.formatTime(new Date(), "HH:mm");
            note.tracked = true;
            const urgent = note.urgency === NotificationUrgency.Critical;
            if (!root.reading && (urgent || !Macd.settings.dnd))
                root.popupIds = [...root.popupIds.filter(id => id !== note.id), note.id];
            for (const old of root.all.slice(root.maxHistory))
                old.expire();
        }
    }
}
