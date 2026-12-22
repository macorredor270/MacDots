import QtQuick
import qs.services
import qs.theme
import qs.widgets

Row {
    id: root

    readonly property var player: Players.current

    spacing: Metrics.space2
    visible: player !== null

    IconButton {
        anchors.verticalCenter: parent.verticalCenter
        enabled: root.player?.canTogglePlaying ?? false
        filled: true
        icon: root.player?.isPlaying ? "pause-dark" : "play-dark"
        implicitHeight: 32
        label: I18n.tr(root.player?.isPlaying ? "media.pause" : "media.play")

        onClicked: root.player.togglePlaying()
    }

    Label {
        anchors.verticalCenter: parent.verticalCenter
        text: [root.player?.trackTitle, root.player?.trackArtist].filter(Boolean).join(" · ")
        width: Math.min(implicitWidth, 320)
    }
}
