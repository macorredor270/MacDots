import QtQuick
import qs.services
import qs.theme
import qs.widgets

// What is playing.
Rectangle {
    id: root

    readonly property var player: Players.current

    border.color: Colors.line
    color: Qt.alpha(Colors.raised, 0.86)
    height: 72
    radius: Metrics.radiusMenu
    visible: player !== null && width >= 260

    // Clicks on the card stay in it.
    MouseArea {
        anchors.fill: parent
    }

    Rectangle {
        id: cover

        anchors.verticalCenter: parent.verticalCenter
        clip: true
        color: Colors.control
        height: 48
        radius: Metrics.radiusControl
        width: 48
        x: Metrics.space3

        Icon {
            anchors.centerIn: parent
            name: "music"
            opacity: 0.6
            size: 20
            visible: art.status !== Image.Ready
        }

        Image {
            id: art

            anchors.fill: parent
            asynchronous: true
            fillMode: Image.PreserveAspectCrop
            source: root.player?.trackArtUrl || Players.icon
            sourceSize: Qt.size(96, 96)
        }
    }

    Column {
        anchors.left: cover.right
        anchors.leftMargin: Metrics.space3
        anchors.right: buttons.left
        anchors.rightMargin: Metrics.space2
        anchors.verticalCenter: parent.verticalCenter

        Label {
            font.pixelSize: Typography.title
            font.weight: Font.DemiBold
            text: root.player?.trackTitle || (root.player?.identity ?? "")
            width: parent.width
        }

        Label {
            color: Colors.textMuted
            text: root.player?.trackArtist ?? ""
            visible: text !== ""
            width: parent.width
        }
    }

    Row {
        id: buttons

        anchors.right: parent.right
        anchors.rightMargin: Metrics.space2
        anchors.verticalCenter: parent.verticalCenter

        IconButton {
            enabled: root.player?.canGoPrevious ?? false
            icon: "previous"
            implicitHeight: 36
            label: I18n.tr("media.previous")

            onClicked: root.player.previous()
        }

        IconButton {
            enabled: root.player?.canTogglePlaying ?? false
            icon: root.player?.isPlaying ? "pause" : "play"
            implicitHeight: 36
            label: I18n.tr(root.player?.isPlaying ? "media.pause" : "media.play")

            onClicked: root.player.togglePlaying()
        }

        IconButton {
            enabled: root.player?.canGoNext ?? false
            icon: "next"
            implicitHeight: 36
            label: I18n.tr("media.next")

            onClicked: root.player.next()
        }
    }
}
