import QtQuick
import qs.services
import qs.theme
import qs.widgets

// What is playing; its name unfolds the whole player above it.
Item {
    id: root

    readonly property var player: Players.current
    property bool unfolded

    implicitHeight: row.implicitHeight
    implicitWidth: row.implicitWidth
    visible: player !== null

    Row {
        id: row

        anchors.verticalCenter: parent.verticalCenter
        spacing: Metrics.space2

        IconButton {
            anchors.verticalCenter: parent.verticalCenter
            enabled: root.player?.canTogglePlaying ?? false
            filled: true
            icon: root.player?.isPlaying ? "pause-dark" : "play-dark"
            implicitHeight: 32
            label: I18n.tr(root.player?.isPlaying ? "media.pause" : "media.play")

            onClicked: root.player.togglePlaying()
        }

        TextButton {
            anchors.verticalCenter: parent.verticalCenter
            text: [root.player?.trackTitle, root.player?.trackArtist].filter(Boolean).join(" · ")
            width: Math.min(implicitWidth, 320)

            onClicked: root.unfolded = !root.unfolded
        }
    }

    Card {
        anchors.bottom: parent.top
        anchors.bottomMargin: Metrics.space3
        height: media.height + Metrics.space4 * 2
        visible: root.unfolded
        width: media.width + Metrics.space4 * 2

        // Clicks on the card stay in it.
        MouseArea {
            anchors.fill: parent
        }

        MediaCard {
            id: media

            x: Metrics.space4
            y: Metrics.space4
        }
    }
}
