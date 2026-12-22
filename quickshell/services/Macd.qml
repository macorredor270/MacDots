pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import qs.theme

// The only place that talks to the daemon.
Singleton {
    id: root

    property var metrics: null
    property var settings: ({})
    property string language: "en"

    property var layouts: []
    property var monitors: []
    property var timezone: null
    property string version

    // Colours are in `Colors`; here, the image they come from.
    property string wallpaper
    property var wallpapers: []
    property var wallpaperFolders: []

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
            break;
        case "settings":
            settings = event.settings;
            language = event.language;
            Colors.opaque = settings.highOpacity || !settings.blur;
            Motion.reduced = settings.reducedMotion;
            break;
        case "brightness":
            if (event.percent !== null)
                brightness(event.percent);
            break;
        case "palette":
            wallpaper = event.wallpaper ?? "";
            Colors.tint = event.surface;
            Colors.accent = event.accent;
            Colors.accentText = event.accent_text;
            Colors.monochrome = event.monochrome;
            break;
        case "wallpapers":
            wallpapers = event.paths;
            wallpaperFolders = event.folders;
            break;
        case "keyboard_layouts":
            layouts = event.layouts;
            break;
        case "timezone":
            timezone = event;
            break;
        case "monitors":
            monitors = event.monitors;
            break;
        case "pong":
            version = event.version;
            break;
        case "error":
            console.error("macd:", event.message);
            break;
        }
    }

    Process {
        id: daemon

        command: [Quickshell.env("MACD_BIN") || "macd"]
        running: true
        stdinEnabled: true
        stdout: SplitParser {
            onRead: line => root.receive(line)
        }

        onStarted: {
            root.send("get_settings", {});
            root.send("get_palette", {});
        }
        onRunningChanged: {
            if (!running) {
                root.metrics = null;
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
