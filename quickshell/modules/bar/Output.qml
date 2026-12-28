import QtQuick
import qs.services
import qs.theme

// Network and volume. Middle click: mute. Wheel: volume.
Pill {
    acceptedButtons: Qt.MiddleButton
    popover: "connections"

    onClicked: Audio.toggleMute()
    onScrolled: up => Audio.step(up ? 5 : -5)

    Stat {
        dimmed: !Wifi.connected
        icon: Wifi.icon
        visible: Macd.settings.showNet ?? true
    }

    Stat {
        color: Audio.muted ? Colors.textMuted : Colors.text
        dimmed: Audio.muted
        icon: "vol"
        widest: "100%"
        text: `${Audio.percent}%`
        visible: Audio.ready
    }
}
