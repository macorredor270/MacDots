pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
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
        // The home folder says nothing and takes a whole line.
        return note.body.replace(/<[^>]*>/g, "").split(`${Quickshell.env("HOME")}/`).join("~/");
    }

    function dismiss(id: int): void {
        all.find(note => note.id === id)?.dismiss();
    }

    // What a click on it does: the application decides; for local file previews (e.g. screenshots), open them.
    function activate(note: Notification): void {
        const action = note.actions.find(action => action.identifier === "default");
        hidePopup(note.id);
        if (action) {
            Popovers.close();
            action.invoke();
            return;
        }
        for (const value of [note.image ?? "", note.appIcon ?? ""]) {
            const path = value.match(/^(?:image:\/\/icon\/|file:\/\/)?(\/.*)$/)?.[1];
            if (path) {
                Popovers.close();
                Quickshell.execDetached(["xdg-open", path]);
                return;
            }
        }
    }

    onAllChanged: shared.setText(JSON.stringify(all.map(note => ({
                id: note.id,
                app: note.appName || I18n.tr("notifications.system"),
                time: arrival(note),
                title: note.summary || note.appName,
                body: body(note)
            }))))
    onReadingChanged: {
        if (reading)
            popupIds = [];
    }

    // For the lock screen, which is another process. Only this user can enter that folder.
    FileView {
        id: shared

        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/macdots-notifications.json`
        printErrors: false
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
