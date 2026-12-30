import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import qs.modules.lock
import qs.services
import qs.theme

// Another process on purpose: if the bar fails, the screen stays locked.
// It only ends well when the password was right; otherwise `mac` starts hyprlock.
ShellRoot {
    id: root

    readonly property bool preview: Quickshell.env("MACDOTS_LOCK") === "preview"

    property bool xrayEnabled

    function close(): void {
        settling.stop();
        lock.locked = true;
    }

    function finishUnlock(): void {
        glassTimeout.stop();
        leave.stop();
        if (glass.running)
            glass.running = false;
        // First this: on leaving without it, the compositor keeps the screen locked.
        lock.locked = false;
        if (!root.preview && root.xrayEnabled)
            Quickshell.execDetached(["hyprctl", "eval", root.xray(false)]);
        Qt.quit();
    }

    function xray(on: bool): string {
        return `hl.config({ misc = { session_lock_xray = ${on} } })`;
    }

    Component.onCompleted: {
        // An update that arrives while it is locked must not touch it.
        Quickshell.watchFiles = false;
        if (!preview)
            settling.start();
    }

    // Locks with the picture ready, so that the first frame is not black; it does not wait for long.
    Timer {
        id: settling

        interval: 150

        onTriggered: root.close()
    }

    // With the right password, and not before, the windows are seen through the lock while it fades.
    Process {
        id: glass

        command: ["hyprctl", "eval", root.xray(true)]

        onExited: (code, status) => {
            glassTimeout.stop();
            root.xrayEnabled = code === 0;
            shared.seeThrough = code === 0;
            shared.leaving = true;
            leave.restart();
        }
    }

    Timer {
        id: glassTimeout

        interval: 250

        onTriggered: {
            if (glass.running)
                glass.running = false;
            shared.leaving = true;
            leave.restart();
        }
    }

    LockState {
        id: shared

        preview: root.preview

        onPicturedChanged: {
            if (pictured && settling.running)
                root.close();
        }
        onUnlocked: {
            if (root.preview || Motion.glide <= 0) {
                leaving = true;
                leave.restart();
            } else {
                glass.running = true;
                glassTimeout.restart();
            }
        }
    }

    // Whatever happens to the animation, it opens.
    Timer {
        id: leave

        interval: Motion.glide > 0 ? Motion.glide + 60 : 0

        onTriggered: root.finishUnlock()
    }

    WlSessionLock {
        id: lock

        WlSessionLockSurface {
            id: surface

            // `LockScreen` is what covers it.
            color: "transparent"

            LockScreen {
                anchors.fill: parent
                main: surface.screen === (Screens.focused ?? Quickshell.screens[0])
                session: shared
            }
        }
    }

    // Another program has the lock, or the compositor does not allow it.
    Timer {
        interval: 3000
        running: lock.locked

        onTriggered: {
            if (!lock.secure) {
                console.error("the screen could not be locked");
                lock.locked = false;
                Qt.exit(1);
            }
        }
    }

    LazyLoader {
        active: root.preview

        FloatingWindow {
            color: Colors.window
            implicitHeight: 900
            implicitWidth: 1600
            title: I18n.tr("lock.preview")

            onVisibleChanged: {
                if (!visible)
                    Qt.quit();
            }

            LockScreen {
                anchors.fill: parent
                main: true
                session: shared
            }
        }
    }
}
