pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import qs.theme

// The only place that talks to the daemon.
Singleton {
    id: root

    // Folder of the project. The applications start from `apps/`, one level further down.
    readonly property bool app: Quickshell.shellDir.endsWith("/apps")
    readonly property string project: Quickshell.shellDir.replace(/\/[^/]*(\/apps)?$/, "")

    property var metrics: null
    // The last two minutes of each figure, one reading every two seconds, for the graphs.
    property var history: ({
            cpu: [],
            memory: [],
            download: [],
            upload: [],
            read: [],
            write: []
        })
    property var settings: ({})
    property string language: "en"
    // The settings have arrived: until then the language is not known.
    property bool configured
    // The same with the colours.
    property bool painted
    // Picture of the user, or nothing.
    property string face

    property var layouts: []
    property var monitors: []
    property var timezone: null
    property var networks: null
    property var equalizer: null
    // Only while the task manager is open.
    property var processes: null
    property var performance: null
    property var startup: null
    property var signalled: null
    property var admin: null
    property var checks: []
    property bool reports: true
    // `{ machines }` once asked; null inside if the server does not answer.
    property var machines: null
    property string version
    property var updates: null
    // The update that is running, or how the last one ended.
    property var updateProgress: null
    property var welcome: null
    property var system: null

    // Colours are in `Colors`; here, the image they come from.
    property string wallpaper
    // Screens that have a different one, by name.
    property var wallpaperScreens: ({})
    property var wallpapers: []
    property string wallpaperFit: "fill"
    property bool wallpaperSubfolders
    property var wallpaperFolders: []

    // What the lock screen shows behind.
    property string lockPicture

    signal brightness(percent: int)
    property int disconnects
    signal disconnected

    // Asked before the daemon is up; it would not hear it.
    property var early: []
    property bool settingsMutated
    property bool wallpaperMutated
    property int restartBackoff: 2000

    function send(type: string, fields: var): void {
        if (app) {
            if (type === "set_settings" || type === "reset_settings" || type === "set_face")
                settingsMutated = true;
            else if (type === "set_wallpaper" || type === "random_wallpaper" || type === "set_wallpaper_fit")
                wallpaperMutated = true;
        }
        const line = JSON.stringify(Object.assign({
            type
        }, fields)) + "\n";
        if (daemon.processId) {
            daemon.write(line);
        } else if (type !== "unlock_chat" && type !== "protect_chat" && type !== "join_hidden_network") {
            if (early.length >= 64)
                early.shift();
            early.push(line);
        }
    }

    function set(key: string, value: var): void {
        if (settings[key] !== value)
            send("set_settings", {
                settings: {
                    [key]: value
                }
            });
    }

    function receive(line: string): void {
        if (!line)
            return;
        let event;
        try {
            event = JSON.parse(line);
        } catch (error) {
            console.error("macd: invalid json:", error);
            return;
        }
        if (!event || typeof event !== "object")
            return;
        switch (event.type) {
        case "metrics":
            metrics = event;
            const latest = {
                cpu: event.cpu_percent,
                memory: event.memory_total > 0 ? 100 * event.memory_used / event.memory_total : 0,
                download: event.download_per_second,
                upload: event.upload_per_second,
                read: event.disk_read_per_second,
                write: event.disk_write_per_second
            };
            // A new object, so that the graphs notice the change.
            const nextHistory = {};
            for (const name of Object.keys(latest)) {
                const prev = history[name] ?? [];
                nextHistory[name] = prev.length >= 60 ? [...prev.slice(-59), latest[name]] : [...prev, latest[name]];
            }
            history = nextHistory;
            break;
        case "settings":
            const checkSettings = app && configured && settingsMutated;
            const before = checkSettings ? JSON.stringify([settings, language, face]) : "";
            settings = event.settings ?? {};
            language = event.language ?? "en";
            face = event.face ?? "";
            if (checkSettings) {
                settingsMutated = false;
                if (JSON.stringify([settings, language, face]) !== before && !telling.running)
                    telling.start();
            }
            Motion.reduced = Boolean(settings.reducedMotion);
            configured = true;
            break;
        case "brightness":
            if (event.percent !== null && event.percent !== undefined)
                brightness(event.percent);
            break;
        case "palette":
            const checkPalette = app && painted && wallpaperMutated;
            const old = checkPalette ? JSON.stringify([wallpaper, wallpaperScreens]) : "";
            wallpaper = event.wallpaper ?? "";
            wallpaperScreens = event.screens ?? {};
            if (checkPalette) {
                wallpaperMutated = false;
                if (JSON.stringify([wallpaper, wallpaperScreens]) !== old)
                    Quickshell.execDetached(["mac", "shell", "call", "wallpapers", "refresh"]);
            }
            painted = true;
            Colors.accent = event.monochrome ? Colors.text : event.accent;
            Colors.accentText = event.monochrome ? Colors.window : event.accent_text;
            break;
        case "lock_picture":
            lockPicture = event.path ?? "";
            break;
        case "wallpapers":
            wallpapers = event.paths;
            wallpaperFolders = event.folders;
            wallpaperFit = event.fit;
            wallpaperSubfolders = event.subfolders;
            break;
        case "keyboard_layouts":
            layouts = event.layouts;
            break;
        case "networks":
            networks = event;
            break;
        case "equalizer":
            equalizer = event;
            break;
        case "performance":
            performance = event;
            break;
        case "startup":
            startup = event;
            break;
        case "processes":
            processes = event;
            break;
        case "signalled":
            signalled = event;
            break;
        case "timezone":
            timezone = event;
            break;
        case "monitors":
            monitors = event.monitors;
            break;
        case "admin":
            admin = event;
            break;
        case "diagnostics":
            checks = event.checks;
            break;
        case "reports":
            reports = event.on;
            break;
        case "machines":
            machines = event;
            break;
        case "updates":
            updates = event;
            break;
        case "update_progress":
            updateProgress = event;
            break;
        case "welcome":
            welcome = event;
            break;
        case "system":
            system = event;
            break;
        case "pong":
            version = event.version;
            break;
        case "chat":
        case "chat_messages":
        case "chat_message":
        case "chat_removed":
        case "chat_typing":
        case "chat_done":
            Chat.receive(event);
            break;
        case "error":
            console.error("macd:", event.message);
            break;
        }
    }

    Process {
        id: daemon

        readonly property bool locking: !!Quickshell.env("MACDOTS_LOCK")

        command: [Quickshell.env("MACD_BIN") || "macd", ...(locking || root.app ? ["--quiet"] : []), ...(Quickshell.env("MACDOTS_METRICS") ? ["--metrics"] : [])]
        running: true
        stdinEnabled: true
        stdout: SplitParser {
            onRead: line => root.receive(line)
        }

        onStarted: {
            root.restartBackoff = 2000;
            root.send("get_settings", {});
            root.send("get_palette", {});
            if (locking)
                root.send("get_lock_picture", {});
            root.early.splice(0).forEach(line => write(line));
        }
        onRunningChanged: {
            if (!running) {
                root.metrics = null;
                Chat.lost();
                root.disconnects++;
                root.disconnected();
                restart.interval = root.restartBackoff;
                root.restartBackoff = Math.min(30000, root.restartBackoff * 2);
                restart.start();
            }
        }
    }

    // The bar has its own daemon and does not see what an application saves.
    Timer {
        id: telling

        interval: 100
        onTriggered: Quickshell.execDetached(["mac", "shell", "call", "settings", "refresh"])
    }

    Timer {
        id: restart

        interval: 2000
        onTriggered: daemon.running = true
    }

    // Live-reloads user animation timings from ~/.config/macdots/animations.json.
    FileView {
        id: animationsFile

        path: `${Quickshell.env("XDG_CONFIG_HOME") || `${Quickshell.env("HOME")}/.config`}/macdots/animations.json`
        printErrors: false
        watchChanges: true

        function loadMotion(): void {
            try {
                const raw = text();
                if (raw)
                    Motion.apply(JSON.parse(raw));
            } catch (error) {
                console.error("animations.json:", error);
            }
        }

        onFileChanged: reload()
        onLoaded: loadMotion()
    }
}
