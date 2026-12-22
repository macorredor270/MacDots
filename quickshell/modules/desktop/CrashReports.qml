import QtQuick
import Quickshell

// `mac` reads the log, removes what identifies the user and respects the switch of Settings.
Scope {
    Timer {
        interval: 60 * 60 * 1000
        repeat: true
        running: true

        onTriggered: Quickshell.execDetached(["mac", "fallos", "enviar"])
    }
}
