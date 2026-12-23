import QtQuick
import qs.services
import qs.theme
import qs.utils

// Volume and network. Middle click: mute. Wheel: volume.
Pill {
    acceptedButtons: Qt.MiddleButton
    popover: "connections"

    onClicked: Audio.toggleMute()
    onScrolled: up => Audio.step(up ? 5 : -5)

    Stat {
        color: Audio.muted ? Colors.textMuted : Colors.text
        dimmed: Audio.muted
        icon: "vol"
        widest: "100%"
        text: Audio.muted ? "mute" : `${Audio.percent}%`
        visible: Audio.ready
    }

    Stat {
        dimmed: !Wifi.enabled
        icon: "wifi"
        widest: "1023 KB/s"
        text: Units.speed(Macd.metrics?.download_per_second ?? 0)
        visible: Macd.metrics !== null && (Macd.settings.showNet ?? true)
    }
}
