import QtQuick
import Quickshell
import qs.services

// The assistant the first time, the news after an update and the help when the computer starts.
Scope {
    id: root

    readonly property var welcome: Macd.welcome
    readonly property string current: Windows.current
    property bool settingUp

    onCurrentChanged: {
        if (settingUp && current !== "setup" && current !== "photo") {
            settingUp = false;
            Macd.send("mark_welcome", {
                setup: true
            });
        }
        settingUp = settingUp || current === "setup";
    }
    // The setup goes before anything else; the rest lets the desktop come first.
    onWelcomeChanged: {
        if (welcome?.open === "setup") {
            later.stop();
            Windows.show("setup");
        } else if (welcome?.open) {
            later.start();
        }
    }

    Component.onCompleted: Macd.send("get_welcome", {})

    function openHelp(): void {
        switch (welcome?.open) {
        case "news":
            Windows.openApp("help", "news");
            Macd.send("mark_welcome", {
                setup: false
            });
            break;
        case "help":
            Windows.openApp("help", "");
            break;
        }
    }

    Timer {
        id: later

        interval: 1200

        onTriggered: root.openHelp()
    }
}
