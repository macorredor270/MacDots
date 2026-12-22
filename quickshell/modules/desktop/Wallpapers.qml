import QtQuick
import Quickshell
import qs.services

// At the start and when a screen is plugged in, each one gets its wallpaper.
Scope {
    id: root

    readonly property string screens: Quickshell.screens.map(screen => screen.name).join()

    onScreensChanged: wait.restart()

    Timer {
        id: wait

        // Several screens come one after another.
        interval: 1000
        running: true

        onTriggered: Macd.send("restore_wallpapers", {})
    }
}
