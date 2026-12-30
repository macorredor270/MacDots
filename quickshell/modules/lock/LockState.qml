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
    readonly property size pixels: {
        let maxW = 0;
        let maxH = 0;
        for (const screen of Quickshell.screens) {
            const w = Math.round(screen.width * screen.devicePixelRatio);
            const h = Math.round(screen.height * screen.devicePixelRatio);
            if (w > maxW)
                maxW = w;
            if (h > maxH)
                maxH = h;
        }
        return maxW > 0 && maxH > 0 ? Qt.size(maxW, maxH) : Qt.size(1920, 1080);
    }
    readonly property bool pictured: early.status === Image.Ready || early.status === Image.Error
    readonly property real skyGlare: sky.colors[0]?.hslLightness ?? 0.6
    property bool skyReady

    // Waiting for a yes: "suspend", "reboot" or "poweroff".
    property string asking
    property string failedAction
    property var notes: []
    readonly property var validPowerActions: ["suspend", "reboot", "poweroff"]

    signal unlocked

    // An empty password is tried too: it is PAM who decides.
    function submit(): void {
        if (preview) {
            password = "";
            revealed = false;
            unlocked();
        } else if (!checking) {
            locked = 0;
            if (!pam.start()) {
                password = "";
                revealed = false;
                wrong = true;
            } else {
                wrong = false;
            }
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
        if (!validPowerActions.includes(action))
            return;
        failedAction = "";
        asking = action;
        forget.restart();
    }

    function confirm(): void {
        const action = asking;
        asking = "";
        if (!preview && validPowerActions.includes(action))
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

    ColorQuantizer {
        id: sky

        depth: 0
        rescaleSize: 32
        source: early.status === Image.Ready ? early.source : ""

        onColorsChanged: {
            if (colors.length > 0)
                root.skyReady = true;
        }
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
            root.revealed = false;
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
                if (!text)
                    return;
                try {
                    const parsed = JSON.parse(text);
                    root.capsLock = Array.isArray(parsed?.keyboards) && parsed.keyboards.some(keyboard => Boolean(keyboard?.capsLock));
                } catch (error) {
                    console.warn("devices:", error);
                }
            }
        }
    }

    // Written by the bar; there is none if it is not running.
    FileView {
        readonly property string runtimeDir: Quickshell.env("XDG_RUNTIME_DIR")

        path: runtimeDir ? `${runtimeDir}/macdots-notifications.json` : ""
        printErrors: false
        watchChanges: runtimeDir !== ""

        onFileChanged: reload()
        onLoaded: {
            // It may be caught half written; another change follows.
            try {
                const parsed = JSON.parse(text() || "[]");
                if (Array.isArray(parsed))
                    root.notes = parsed.filter(item => item && typeof item === "object");
            } catch (error) {
                console.warn("notifications:", error);
            }
        }
    }
}
