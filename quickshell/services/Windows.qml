pragma Singleton
import Quickshell
import Quickshell.Wayland

// Large windows of the shell: only one at a time, on the screen in use.
Singleton {
    id: root

    property string current: ""
    property ShellScreen screen: null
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
            const opener = current;
            photo = path;
            show("photo");
            previous = opener;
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
        if (apps[name] || Macd.app && name !== "photo") {
            openApp(apps[name] ?? name, "");
            return;
        }
        if (name === "chat") {
            showChat("");
            return;
        }
        Popovers.close();
        screen = Screens.focused;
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
