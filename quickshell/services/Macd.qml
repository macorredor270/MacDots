pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

// The only place that talks to the daemon.
Singleton {
    id: root

    property var metrics: null
    property var settings: ({})
    property string language: "en"

    signal brightness(percent: int)

    function send(type: string): void {
        daemon.write(JSON.stringify({
            type
        }) + "\n");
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
            break;
        case "brightness":
            if (event.percent !== null)
                brightness(event.percent);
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

        onStarted: root.send("get_settings")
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
