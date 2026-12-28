pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import qs.services
import qs.theme

// The window of an application: hosted in-shell via LazyLoader when windowKey is set,
// or running as a standalone process otherwise.
HeaderWindow {
    id: root

    required property string appId
    // Non-empty when hosted inside shell.qml via a LazyLoader.
    property string windowKey: ""

    // Closed in the middle of something: the window stays until it ends.
    property bool busy

    readonly property bool hosted: windowKey !== ""
    readonly property bool front: hosted ? ToplevelManager.activeToplevel?.title === root.title && (ToplevelManager.activeToplevel?.appId ?? "").startsWith("dev.macorredor.MacDots") : ToplevelManager.activeToplevel?.appId === appId

    // Asked from outside while it was already open; the page may be empty.
    signal asked(page: string)
    // Last chance to save: the window unloads (or process ends) a moment later.
    signal leaving

    function activateWindow(): void {
        const match = hosted ? ToplevelManager.toplevels.values.find(window => window.title === root.title && window.appId.startsWith("dev.macorredor.MacDots")) : ToplevelManager.toplevels.values.find(window => window.appId === root.appId);
        match?.activate();
    }

    function scheduleClose(): void {
        if (hosted)
            unloading.restart();
        else
            ending.start();
    }

    Component.onDestruction: {
        if (hosted && visible)
            leaving();
    }

    // Another standalone application may have changed the language or colours meanwhile.
    onFrontChanged: {
        if (front && !hosted) {
            Macd.send("get_settings", {});
            Macd.send("get_palette", {});
        }
    }
    onVisibleChanged: {
        if (!visible) {
            leaving();
            if (!busy)
                scheduleClose();
        }
    }
    onBusyChanged: {
        if (!busy && !visible)
            scheduleClose();
    }

    Connections {
        enabled: root.hosted
        target: Windows

        function onWindowAsked(name: string, page: string): void {
            if (name !== root.windowKey)
                return;
            unloading.stop();
            if (!root.visible)
                root.visible = true;
            root.asked(page);
            root.activateWindow();
        }
    }

    // Defers LazyLoader destruction until after onVisibleChanged finishes.
    Timer {
        id: unloading

        interval: 16
        onTriggered: {
            if (!root.busy && !root.visible)
                Windows.closeWindow(root.windowKey);
        }
    }

    // Standalone fallback: what `leaving` has sent to the daemon takes this long.
    Timer {
        id: ending

        // Asked for again in that moment: the process starts over.
        property bool again

        interval: Motion.windowUnload
        onTriggered: {
            if (again)
                Quickshell.reload(true);
            else if (!root.busy && !root.visible)
                Qt.quit();
        }
    }

    LazyLoader {
        active: !root.hosted

        IpcHandler {
            function open(page: string): void {
                if (root.busy)
                    root.visible = true;
                else
                    ending.again = ending.running;
                root.asked(page);
                root.activateWindow();
            }

            target: "app"
        }
    }
}
