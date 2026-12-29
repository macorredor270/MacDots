import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Pam
import qs.services
import qs.utils

// Shared by all the screens: what is typed on one is on the others.
Scope {
    id: root

    required property bool preview

    property string password
    property bool revealed
    property bool wrong
    // Minutes until PAM takes a password again, after too many wrong ones.
    property int locked
    readonly property bool checking: pam.active
    property bool capsLock
    // The password was right and the screen is about to go.
    property bool leaving
    // The compositor shows the windows where the lock is transparent.
    property bool seeThrough

    // The picture, loaded before there is any screen to show it on: they find it ready.
    readonly property size pixels: Quickshell.screens.reduce((most, screen) => {
        const width = screen.width * screen.devicePixelRatio;
        return width > most.width ? Qt.size(width, screen.height * screen.devicePixelRatio) : most;
    }, Qt.size(1, 1))
    readonly property bool pictured: early.status === Image.Ready || early.status === Image.Error

    // Waiting for a yes: "suspend", "reboot" or "poweroff".
    property string asking
    property string failedAction
    property var notes: []

    signal unlocked

    // An empty password is tried too: it is PAM who decides.
    function submit(): void {
        if (preview)
            unlocked();
        else if (!checking) {
            locked = 0;
            wrong = !pam.start();
        }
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

    Image {
        id: early

        asynchronous: true
        fillMode: Image.PreserveAspectCrop
        source: Units.address(Macd.lockPicture)
        sourceSize: root.pixels
    }

    PamContext {
        id: pam

        config: "system-auth"

        onPamMessage: {
            if (responseRequired)
                respond(root.password);
            else
                root.locked = Units.minutesLocked(message) || root.locked;
        }
        onCompleted: result => {
            root.password = "";
            if (result === PamResult.Success)
                root.unlocked();
            else
                root.wrong = true;
        }
    }

    // Counts down, and takes the notice away when it is time to try again.
    Timer {
        interval: 60000
        repeat: true
        running: root.locked > 0

        onTriggered: {
            root.locked--;
            if (!root.locked)
                root.wrong = false;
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
