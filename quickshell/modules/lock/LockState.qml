import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Pam
import qs.services

// Shared by all the screens: what is typed on one is on the others.
Scope {
    id: root

    required property bool preview

    property string password
    property bool revealed
    property bool wrong
    readonly property bool checking: pam.active
    property bool capsLock

    // Waiting for a yes: "suspend", "reboot" or "poweroff".
    property string asking
    property string failedAction
    property var notes: []

    signal unlocked

    // An empty password is tried too: it is PAM who decides.
    function submit(): void {
        if (preview)
            unlocked();
        else if (!checking)
            wrong = !pam.start();
    }

    function clear(): void {
        password = "";
        revealed = false;
        wrong = false;
        failedAction = "";
        asking = "";
    }

    function ask(action: string): void {
        failedAction = "";
        asking = action;
        forget.restart();
    }

    function confirm(): void {
        const action = asking;
        asking = "";
        if (!preview)
            power.exec(["systemctl", action]);
    }

    function checkCapsLock(): void {
        devices.running = true;
    }

    onPasswordChanged: {
        if (password)
            wrong = false;
    }
    Component.onCompleted: checkCapsLock()

    PamContext {
        id: pam

        config: "system-auth"

        onPamMessage: {
            if (responseRequired)
                respond(root.password);
        }
        onCompleted: result => {
            root.password = "";
            if (result === PamResult.Success)
                root.unlocked();
            else
                root.wrong = true;
        }
    }

    Process {
        id: power

        // Suspended with the lock on, so it is still there on waking up.
        onExited: code => {
            if (code !== 0)
                root.failedAction = command[1];
        }
    }

    Timer {
        id: forget

        interval: 10000

        onTriggered: root.asking = ""
    }

    Process {
        id: devices

        command: ["hyprctl", "devices", "-j"]
        stdout: StdioCollector {
            onStreamFinished: {
                if (text)
                    root.capsLock = JSON.parse(text).keyboards.some(keyboard => keyboard.capsLock);
            }
        }
    }

    // Written by the bar; there is none if it is not running.
    FileView {
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/macdots-notifications.json`
        printErrors: false
        watchChanges: true

        onFileChanged: reload()
        onLoaded: {
            // It may be caught half written; another change follows.
            try {
                root.notes = JSON.parse(text());
            } catch (error) {
                console.warn("notifications:", error);
            }
        }
    }
}
