import QtQuick
import Quickshell
import qs.services

// The assistant the first time, the news after an update and the help when the computer starts.
Scope {
    id: root

    readonly property var welcome: Macd.welcome
    readonly property string current: Windows.current
    property bool settingUp
    property bool reading

    onCurrentChanged: {
        if (settingUp && current !== "setup" && current !== "photo") {
            settingUp = false;
            Macd.send("mark_welcome", {
                setup: true
            });
        } else if (reading && current !== "welcome") {
            Macd.send("mark_welcome", {
                setup: false
            });
        }
        settingUp = settingUp || current === "setup";
        reading = current === "welcome";
    }
    onWelcomeChanged: {
        switch (welcome?.open) {
        case "setup":
            Windows.show("setup");
            break;
        case "news":
            Windows.showWelcome("news");
            break;
        case "help":
            Windows.showWelcome("home");
            break;
        }
    }

    Timer {
        interval: 1200
        running: true

        onTriggered: Macd.send("get_welcome", {})
    }
}
