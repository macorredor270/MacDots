pragma Singleton
import Quickshell
import Quickshell.Wayland

// The windows of the shell itself, one at a time, and the way to the applications.
Singleton {
    id: root

    property string current: ""
    property int setupStep

    // The names of 1.x, still used by the shortcuts of those who changed them.
    readonly property var apps: ({
            settings: "settings",
            tasks: "tasks",
            updater: "updates",
            wallpapers: "wallpapers",
            welcome: "help"
        })

    property string photo
    property string previous

    function choosePhoto(): void {
        Files.choose(I18n.tr("lock.face.choose"), Files.images, path => {
            Popovers.close();
            photo = path;
            previous = current;
            current = "photo";
        });
    }

    // To the window that opened this one.
    function back(): void {
        current = previous;
        previous = "";
    }

    // A window like those of the applications: the others have to leave.
    function showChat(conversation: string): void {
        Popovers.close();
        close();
        Chat.open(conversation);
        // If it was already open, somewhere else.
        ToplevelManager.toplevels.values.find(window => window.title === I18n.tr("chat.title") && window.appId.startsWith("dev.macorredor.MacDots"))?.activate();
    }

    // Those that are an application of their own.
    function openApp(name: string, page: string): void {
        Popovers.close();
        Quickshell.execDetached(["mac", "app", name, ...(page ? [page] : [])]);
    }

    function show(name: string): void {
        if (apps[name] || Macd.app) {
            openApp(apps[name] ?? name, "");
            return;
        }
        if (name === "chat") {
            showChat("");
            return;
        }
        Popovers.close();
        previous = "";
        current = name;
    }

    function close(): void {
        current = "";
    }

    function toggle(name: string): void {
        if (name === "chat" && Chat.shown)
            Chat.close();
        else if (current === name)
            close();
        else
            show(name);
    }
}
