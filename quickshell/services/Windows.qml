pragma Singleton
import Quickshell
import Quickshell.Wayland

// The windows of the shell itself, and the way to the applications.
Singleton {
    id: root

    property string current: ""
    property int setupStep
    // In-shell hosted application windows currently open (`{ settings: true, ... }`).
    property var openWindows: ({})
    // Last requested initial page per hosted application.
    property var pages: ({})

    // The names of 1.x, still used by the shortcuts of those who changed them.
    readonly property var apps: ({
            help: "help",
            settings: "settings",
            tasks: "tasks",
            updater: "updates",
            updates: "updates",
            wallpapers: "wallpapers",
            welcome: "help"
        })

    // Hosted inside shell.qml via LazyLoader so opening skips process/daemon cold start.
    // `updates` stays standalone so self-updates can safely restart the bar.
    readonly property var hostedApps: ({
            help: true,
            settings: true,
            tasks: true,
            wallpapers: true
        })

    property string photo
    property string previous

    // Emitted when a hosted window that is already open is asked to focus or switch page.
    signal windowAsked(name: string, page: string)

    readonly property var validPages: ({
            help: ["shortcuts", "news"],
            settings: ["desktop", "bar", "displays", "input", "lock", "terminal", "sound", "network", "session", "security", "community", "diagnostics", "about"],
            tasks: ["processes", "performance", "startup"],
            updates: [],
            wallpapers: []
        })
    readonly property var shellWindows: ({
            photo: true,
            setup: true,
            tour: true
        })

    function canonicalApp(name: string): string {
        return apps[name] ?? "";
    }

    function sanitizePage(key: string, page: string): string {
        if (!page)
            return "";
        const allowed = validPages[key];
        return allowed && allowed.includes(page) ? page : "";
    }

    function isHosted(name: string): bool {
        const key = canonicalApp(name);
        return !Macd.app && Boolean(hostedApps[key]);
    }

    function openInShell(name: string, page: string): void {
        if (name === "chat") {
            showChat("");
            return;
        }
        const key = canonicalApp(name);
        if (!key)
            return;
        const safePage = sanitizePage(key, page);
        if (!isHosted(key)) {
            openApp(key, safePage);
            return;
        }
        Popovers.close();
        const nextPages = Object.assign({}, pages);
        if (safePage || !openWindows[key])
            nextPages[key] = safePage;
        pages = nextPages;
        if (openWindows[key]) {
            windowAsked(key, safePage);
            return;
        }
        const nextOpen = Object.assign({}, openWindows);
        nextOpen[key] = true;
        openWindows = nextOpen;
    }

    function closeWindow(name: string): void {
        const key = canonicalApp(name);
        if (!openWindows[key])
            return;
        const nextOpen = Object.assign({}, openWindows);
        delete nextOpen[key];
        openWindows = nextOpen;
    }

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
        ToplevelManager.toplevels.values.find(window => window.title === I18n.tr("chat.title") && (window.appId ?? "").startsWith("dev.macorredor.MacDots"))?.activate();
    }

    // Those that are an application of their own (or hosted inside the bar shell).
    function openApp(name: string, page: string): void {
        if (name === "chat") {
            if (!Macd.app)
                showChat("");
            else
                Quickshell.execDetached(["mac", "app", "chat"]);
            return;
        }
        const key = canonicalApp(name);
        if (!key)
            return;
        const safePage = sanitizePage(key, page);
        if (isHosted(key)) {
            openInShell(key, safePage);
            return;
        }
        Popovers.close();
        Quickshell.execDetached(["mac", "app", key, ...(safePage ? [safePage] : [])]);
    }

    function show(name: string): void {
        if (apps[name] || (Macd.app && name === "chat")) {
            openApp(name, "");
            return;
        }
        if (name === "chat") {
            showChat("");
            return;
        }
        if (!shellWindows[name])
            return;
        Popovers.close();
        previous = "";
        current = name;
    }

    function close(): void {
        current = "";
    }

    function toggle(name: string): void {
        const key = canonicalApp(name);
        if (name === "chat" && Chat.shown)
            Chat.close();
        else if (isHosted(key) && openWindows[key])
            closeWindow(key);
        else if (current === name)
            close();
        else
            show(name);
    }
}
