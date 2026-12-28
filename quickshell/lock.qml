import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.modules.lock
import qs.services
import qs.theme

// Another process on purpose: if the bar fails, the screen stays locked.
// It only ends well when the password was right; otherwise `mac` starts hyprlock.
ShellRoot {
    id: root

    readonly property bool preview: Quickshell.env("MACDOTS_LOCK") === "preview"

    Component.onCompleted: {
        // An update that arrives while it is locked must not touch it.
        Quickshell.watchFiles = false;
        if (!preview)
            lock.locked = true;
    }

    LockState {
        id: shared

        preview: root.preview

        onUnlocked: {
            // First this: on leaving without it, the compositor keeps the screen locked.
            lock.locked = false;
            Qt.quit();
        }
    }

    WlSessionLock {
        id: lock

        WlSessionLockSurface {
            id: surface

            color: Colors.window

            LockScreen {
                anchors.fill: parent
                main: surface.screen === Quickshell.screens[0]
                session: shared
            }
        }
    }

    // Another program has the lock, or the compositor does not allow it.
    Timer {
        interval: 3000
        running: !root.preview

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
