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
        popupIds = [];
        for (const note of all)
            note.dismiss();
    }

    function arrival(note: Notification): string {
        return arrivals[note.id] ?? "";
    }

    function body(note: Notification): string {
        // The home folder says nothing and takes a whole line.
        const cleaned = (note.body ?? "").replace(/<[^>]*>/g, "");
        const home = Quickshell.env("HOME");
        return home ? cleaned.split(`${home}/`).join("~/") : cleaned;
    }

    function dismiss(id: int): void {
        hidePopup(id);
        all.find(note => note.id === id)?.dismiss();
    }

    // What a click on it does: the application decides; for local image previews (e.g. screenshots), open them.
    function activate(note: Notification): void {
        if (!note)
            return;
        const action = note.actions.find(action => action.identifier === "default");
        hidePopup(note.id);
        if (action) {
            Popovers.close();
            action.invoke();
            return;
        }
        const image = note.image ?? "";
        const rawPath = image.match(/^(?:image:\/\/icon\/|file:\/\/)?(\/.*)$/)?.[1];
        if (!rawPath)
            return;
        let path = rawPath;
        try {
            if (image.startsWith("file://"))
                path = decodeURIComponent(rawPath);
        } catch (error) {
            return;
        }
        if (/\.(png|jpe?g|webp|gif|bmp|avif|tiff?)$/i.test(path) && !path.includes("..")) {
            Popovers.close();
            Quickshell.execDetached(["xdg-open", path]);
        }
    }

    onAllChanged: {
        const liveIds = new Set(all.map(note => note.id));
        const nextPopups = popupIds.filter(id => liveIds.has(id));
        if (nextPopups.length !== popupIds.length)
            popupIds = nextPopups;
        for (const key of Object.keys(arrivals)) {
            if (!liveIds.has(Number(key)))
                delete arrivals[key];
        }
        syncTimer.restart();
    }
    onReadingChanged: {
        if (reading)
            popupIds = [];
    }

    Timer {
        id: syncTimer

        interval: 50

        onTriggered: {
            if (!shared.path)
                return;
            shared.setText(JSON.stringify(root.all.map(note => ({
                        id: note.id,
                        app: note.appName || I18n.tr("notifications.system"),
                        time: root.arrival(note),
                        title: note.summary || note.appName,
                        body: root.body(note)
                    }))));
        }
    }

    // For the lock screen, which is another process. Only this user can enter that folder.
    FileView {
        id: shared

        readonly property string runtimeDir: Quickshell.env("XDG_RUNTIME_DIR")

        path: runtimeDir ? `${runtimeDir}/macdots-notifications.json` : ""
        printErrors: false
    }

    NotificationServer {
        id: server

        actionsSupported: true
        imageSupported: true

        onNotification: note => {
            // How long it stays is up to the person, not to each application.
            root.arrivals[note.id] = Qt.formatTime(new Date(), (Macd.settings.clock24h ?? true) ? "HH:mm" : "h:mm AP");
            note.tracked = true;
            const urgent = note.urgency === NotificationUrgency.Critical;
            if (!root.reading && (urgent || !Macd.settings.dnd))
                root.popupIds = [...root.popupIds.filter(id => id !== note.id), note.id];
            for (const old of root.all.slice(root.maxHistory))
                old.expire();
        }
    }
}
