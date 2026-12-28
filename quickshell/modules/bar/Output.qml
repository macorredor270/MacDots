import QtQuick
import qs.services
import qs.theme

// Network and volume; how much, in its popover and when it changes. Middle click: mute. Wheel: volume.
Pill {
    acceptedButtons: Qt.MiddleButton
    popover: "connections"
    spacing: Metrics.space4

    onClicked: Audio.toggleMute()
    onScrolled: up => Audio.step(up ? 5 : -5)

    Stat {
        dimmed: !Wifi.connected
        icon: Wifi.icon
        visible: Macd.settings.showNet ?? true
    }

    Stat {
        dimmed: Audio.muted
        icon: "vol"
        visible: Audio.ready
    }
}
