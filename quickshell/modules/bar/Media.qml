import QtQuick
import Quickshell.Services.Mpris
import qs.services
import qs.theme
import qs.widgets

// Middle click: play or pause. Wheel: previous or next.
Pill {
    id: root

    readonly property MprisPlayer player: Players.current
    readonly property string title: [player?.trackTitle, player?.trackArtist].filter(text => text).join(" · ")

    acceptedButtons: Qt.MiddleButton
    popover: "media"
    spacing: Metrics.space2
    visible: title !== "" && (Macd.settings.showMediaChip ?? true)

    onClicked: {
        if (player.canTogglePlaying)
            player.togglePlaying();
    }
    onScrolled: up => {
        if (up && player.canGoPrevious)
            player.previous();
        else if (!up && player.canGoNext)
            player.next();
    }

    Image {
        anchors.verticalCenter: parent.verticalCenter
        height: Metrics.icon
        opacity: root.player?.isPlaying ? 1 : 0.5
        source: Players.icon || Qt.resolvedUrl("../../assets/icons/music.svg")
        sourceSize: Qt.size(Metrics.icon * 2, Metrics.icon * 2)
        width: Metrics.icon
    }

    Label {
        anchors.verticalCenter: parent.verticalCenter
        color: root.player?.isPlaying ? Colors.text : Colors.textMuted
        text: root.title
        width: Math.min(implicitWidth, 190)
    }
}
