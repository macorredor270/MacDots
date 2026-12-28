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
    onWelcomeChanged: {
        switch (welcome?.open) {
        case "setup":
            Windows.show("setup");
            break;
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
        interval: 1200
        running: true

        onTriggered: Macd.send("get_welcome", {})
    }
}
