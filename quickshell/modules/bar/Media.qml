import QtQuick
import Quickshell.Services.Mpris
import qs.services
import qs.theme
import qs.widgets

// Middle click: play or pause. Wheel: previous or next.
Pill {
    id: root

    readonly property MprisPlayer player: Players.current

    acceptedButtons: Qt.MiddleButton
    leftPadding: Metrics.space2
    popover: "media"
    rightPadding: Metrics.space2
    spacing: Metrics.space2
    visible: Boolean(player?.trackTitle || player?.trackArtist) && (Macd.settings.showMediaChip ?? true)

    onClicked: {
        if (player?.canTogglePlaying)
            player.togglePlaying();
    }
    onScrolled: up => {
        if (up && player?.canGoPrevious)
            player.previous();
        else if (!up && player?.canGoNext)
            player.next();
    }

    Image {
        anchors.verticalCenter: parent.verticalCenter
        asynchronous: true
        fillMode: Image.PreserveAspectFit
        height: Metrics.icon
        opacity: root.player?.isPlaying ? 1 : 0.4
        source: root.visible ? (Players.icon || Qt.resolvedUrl("../../assets/icons/music.svg")) : ""
        sourceSize: Qt.size(Metrics.icon * 2, Metrics.icon * 2)
        width: Metrics.icon
    }

    Label {
        anchors.verticalCenter: parent.verticalCenter
        color: root.player?.isPlaying ? Colors.text : Colors.textMuted
        text: root.player?.trackTitle || root.player?.trackArtist || ""
        width: Math.min(implicitWidth, 180)
    }

    Label {
        anchors.verticalCenter: parent.verticalCenter
        color: Colors.textMuted
        text: root.player?.trackArtist ?? ""
        visible: text !== "" && Boolean(root.player?.trackTitle)
        width: Math.min(implicitWidth, 110)
    }
}
