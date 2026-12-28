pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import qs.theme

// The only place that talks to the daemon.
Singleton {
    id: root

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

    function send(type: string, fields: var): void {
        daemon.write(JSON.stringify(Object.assign({
            type
        }, fields)) + "\n");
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
        const event = JSON.parse(line);
        switch (event.type) {
        case "metrics":
            metrics = event;
            const latest = {
                cpu: event.cpu_percent,
                memory: 100 * event.memory_used / event.memory_total,
                download: event.download_per_second,
                upload: event.upload_per_second,
                read: event.disk_read_per_second,
                write: event.disk_write_per_second
            };
            // A new object, so that the graphs notice the change.
            history = Object.keys(latest).reduce((all, name) => {
                all[name] = [...history[name], latest[name]].slice(-60);
                return all;
            }, {});
            break;
        case "settings":
            settings = event.settings;
            language = event.language;
            face = event.face ?? "";
            Colors.opaque = settings.highOpacity || !settings.blur;
            Motion.reduced = settings.reducedMotion;
            configured = true;
            break;
        case "brightness":
            if (event.percent !== null)
                brightness(event.percent);
            break;
        case "palette":
            wallpaper = event.wallpaper ?? "";
            wallpaperScreens = event.screens;
            Colors.tint = event.surface;
            Colors.accent = event.accent;
            Colors.accentText = event.accent_text;
            Colors.monochrome = event.monochrome;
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

        command: [Quickshell.env("MACD_BIN") || "macd", ...(locking ? ["--quiet"] : [])]
        running: true
        stdinEnabled: true
        stdout: SplitParser {
            onRead: line => root.receive(line)
        }

        onStarted: {
            root.send("get_settings", {});
            root.send("get_palette", {});
            if (locking)
                root.send("get_lock_picture", {});
        }
        onRunningChanged: {
            if (!running) {
                root.metrics = null;
                Chat.lost();
                restart.start();
            }
        }
    }

    Timer {
        id: restart

        interval: 2000
        onTriggered: daemon.running = true
    }
}
