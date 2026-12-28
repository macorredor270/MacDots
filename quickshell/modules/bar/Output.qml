import QtQuick
import qs.services
import qs.theme

// Network and volume; how much, in its popover and when it changes. Middle click: mute. Wheel: volume.
Pill {
    acceptedButtons: Qt.MiddleButton
    leftPadding: 6
    popover: "connections"
    rightPadding: 6
    spacing: 11
    tooltip: [Wifi.active?.name || (Wifi.connected ? I18n.tr("network.name") : ""), Audio.ready ? `${I18n.tr("audio.volume")} ${Audio.muted ? 0 : Audio.percent}%` : ""].filter(Boolean).join(" · ")

    onClicked: Audio.toggleMute()
    onScrolled: up => Audio.step(up ? 5 : -5)

    Stat {
        dimmed: !Wifi.connected
        icon: Wifi.icon
        iconSize: Metrics.icon
        visible: Macd.settings.showNet ?? true
    }

    Stat {
        dimmed: Audio.muted
        icon: "vol"
        iconSize: Metrics.icon
        visible: Audio.ready
    }
}
