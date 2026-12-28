import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import qs.services

// The window of an application, whose process lives as long as it does.
HeaderWindow {
    id: root

    required property string appId

    // Closed in the middle of something: the process stays until it ends.
    property bool busy

    readonly property bool front: ToplevelManager.activeToplevel?.appId === appId

    // Asked from outside while it was already open; the page may be empty.
    signal asked(page: string)
    // Last chance to save: the process ends a moment later.
    signal leaving

    // Another application may have changed the language or the colours meanwhile.
    onFrontChanged: {
        if (front) {
            Macd.send("get_settings", {});
            Macd.send("get_palette", {});
        }
    }
    onVisibleChanged: {
        if (!visible) {
            leaving();
            if (!busy)
                ending.start();
        }
    }
    onBusyChanged: {
        if (!busy && !visible)
            ending.start();
    }

    // What `leaving` has sent to the daemon and to the bar takes this long.
    Timer {
        id: ending

        // Asked for again in that moment: the process starts over.
        property bool again

        interval: 600
        onTriggered: {
            if (again)
                Quickshell.reload(true);
            else if (!root.busy && !root.visible)
                Qt.quit();
        }
    }

    IpcHandler {
        function open(page: string): void {
            if (root.busy)
                root.visible = true;
            else
                ending.again = ending.running;
            root.asked(page);
            ToplevelManager.toplevels.values.find(window => window.appId === root.appId)?.activate();
        }

        target: "app"
    }
}
