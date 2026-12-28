import QtQuick
import qs.services
import qs.theme
import qs.widgets

// What is playing; its name unfolds the whole player above it.
Item {
    id: root

    readonly property var player: Players.current
    // What the password and the power buttons leave.
    required property real room
    property bool unfolded

    implicitHeight: row.implicitHeight
    implicitWidth: row.implicitWidth
    visible: player !== null && room >= 120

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
            text: root.player?.trackTitle || (root.player?.identity ?? "")
            width: Math.min(implicitWidth, 200, root.room - 40)

            onClicked: root.unfolded = !root.unfolded
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            text: root.player?.trackArtist ?? ""
            visible: root.room >= 460 && text !== ""
            width: Math.min(implicitWidth, 200)
        }
    }

    Card {
        anchors.bottom: parent.top
        anchors.bottomMargin: Metrics.space3
        anchors.right: parent.right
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
