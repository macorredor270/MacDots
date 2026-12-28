pragma Singleton
import Quickshell

// Large windows of the shell: only one at a time, on the screen in use.
Singleton {
    id: root

    property string current: ""
    property ShellScreen screen: null
    property string welcomePage: "home"
    property int setupStep

    // The names of 1.x, still used by the shortcuts of those who changed them.
    readonly property var apps: ({
            settings: "settings",
            tasks: "tasks",
            updater: "updates",
            wallpapers: "wallpapers"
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

    function showWelcome(page: string): void {
        welcomePage = page;
        show("welcome");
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
