import QtQuick
import Quickshell
import Quickshell.Io
import qs.services
import qs.theme
import qs.widgets

// What is happening now and is easy to forget. Nothing most of the time.
Row {
    id: root

    property bool recording

    height: parent.height

    // `mac grabar` leaves it while it records.
    FileView {
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/macdots-recording`
        printErrors: false
        watchChanges: true

        onFileChanged: reload()
        onLoadFailed: root.recording = false
        onLoaded: root.recording = true
    }

    Pill {
        acceptedButtons: Qt.LeftButton
        tooltip: I18n.tr("bar.recording")
        visible: root.recording

        onClicked: Quickshell.execDetached(["mac", "grabar"])

        Rectangle {
            anchors.verticalCenter: parent.verticalCenter
            color: Colors.critical
            height: 7
            radius: 3.5
            width: 7
        }
    }

    Pill {
        acceptedButtons: Qt.LeftButton
        tooltip: I18n.tr("bar.listening", Audio.listeners.join(", "))
        visible: Audio.listeners.length > 0

        onClicked: Audio.toggleMic()

        Stat {
            dimmed: Audio.micMuted
            icon: "mic"
            iconSize: Metrics.icon
        }
    }

    Pill {
        acceptedButtons: Qt.LeftButton
        tooltip: I18n.tr("settings.nightLight")
        visible: Macd.settings.nightLight ?? false

        onClicked: Macd.set("nightLight", false)

        Stat {
            icon: "moon"
            iconSize: Metrics.icon
        }
    }
}
