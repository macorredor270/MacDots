pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell.Services.Mpris
import Quickshell.Services.Pipewire
import qs.services
import qs.theme
import qs.utils

ColumnLayout {
    id: root

    readonly property MprisPlayer player: Players.current
    readonly property bool timed: (player?.lengthSupported && player.positionSupported && player.length > 0) ?? false

    // Some browsers do not let MPRIS touch the volume, but PipeWire has their sound.
    readonly property PwNode stream: {
        const name = (player?.desktopEntry || player?.identity || "").toLowerCase();
        if (!name || player?.volumeSupported)
            return null;
        return Audio.streams.find(stream => {
            const own = (stream?.name ?? "").toLowerCase();
            return own && (own.includes(name) || name.includes(own));
        }) ?? null;
    }

    spacing: Metrics.space3
    width: 320

    PwObjectTracker {
        objects: root.stream ? [root.stream] : []
    }

    // MPRIS does not announce the position while it advances.
    Timer {
        interval: 1000
        repeat: true
        running: root.visible && (root.player?.isPlaying ?? false)

        onTriggered: root.player?.positionChanged()
    }

    Label {
        color: Colors.textMuted
        text: I18n.tr("media.nothing")
        visible: root.player === null
    }

    Flow {
        Layout.fillWidth: true
        spacing: Metrics.space1
        visible: Players.all.length > 1

        Repeater {
            model: Players.all

            TextButton {
                required property MprisPlayer modelData

                primary: modelData === root.player
                text: modelData.identity

                onClicked: Players.chosen = modelData
            }
        }
    }

    RowLayout {
        spacing: Metrics.space3
        visible: root.player !== null

        Rectangle {
            Layout.preferredHeight: 64
            Layout.preferredWidth: 64
            border.color: Colors.line
            color: Colors.control
            radius: Metrics.radiusControl

            Icon {
                anchors.centerIn: parent
                name: "music"
                opacity: 0.5
                size: 24
                visible: art.status !== Image.Ready
            }

            Image {
                id: art

                // The picture of the track; otherwise HTTPS favicon of the web that plays it, or the app icon.
                readonly property string site: !Players.inBrowser ? "" : String(root.player?.metadata?.["xesam:url"] ?? "").match(/^https:\/\/[^\/?#@]+(?=[\/?#]|$)/i)?.[0] ?? ""
                readonly property var sources: [root.player?.trackArtUrl ?? "", ...(site ? [`${site}/apple-touch-icon.png`, `${site}/favicon.ico`] : []), Players.icon].filter(source => source)
                readonly property string wanted: sources.join("\n")
                property int attempt

                anchors.fill: parent
                anchors.margins: 1
                asynchronous: true
                fillMode: Image.PreserveAspectCrop
                source: sources[attempt] ?? ""
                sourceSize: Qt.size(128, 128)

                onStatusChanged: {
                    if (status === Image.Error)
                        Qt.callLater(() => attempt++);
                }
                onWantedChanged: attempt = 0
            }
        }

        ColumnLayout {
            spacing: Metrics.space1

            Label {
                Layout.fillWidth: true
                font.pixelSize: Typography.title
                font.weight: Font.DemiBold
                text: root.player?.trackTitle || I18n.tr("media.nothing")
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: root.player?.trackArtist ?? ""
                visible: text !== ""
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: root.player?.identity ?? ""
            }
        }
    }

    RowLayout {
        spacing: Metrics.space2
        visible: root.timed

        Label {
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: Units.duration(root.player?.position ?? 0)
        }

        Slider {
            Layout.fillWidth: true
            enabled: root.player?.canSeek ?? false
            label: root.player?.trackTitle ?? ""
            to: root.player?.length ?? 1
            value: root.player?.position ?? 0

            onMoved: value => {
                if (root.player)
                    root.player.position = value;
            }
        }

        Label {
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: Units.duration(root.player?.length ?? 0)
        }
    }

    RowLayout {
        Layout.alignment: Qt.AlignHCenter
        spacing: Metrics.space2
        visible: root.player !== null

        IconButton {
            active: root.player?.shuffle ?? false
            enabled: root.player?.shuffleSupported ?? false
            icon: "shuffle"
            label: I18n.tr("media.shuffle")

            onClicked: {
                if (root.player)
                    root.player.shuffle = !root.player.shuffle;
            }
        }

        IconButton {
            icon: "chevron-left"
            label: I18n.tr("media.back")
            visible: !root.timed && (root.player?.canSeek ?? false)

            onClicked: root.player?.seek(-10)
        }

        IconButton {
            enabled: root.player?.canGoPrevious ?? false
            icon: "previous"
            label: I18n.tr("media.previous")

            onClicked: root.player?.previous()
        }

        IconButton {
            enabled: root.player?.canTogglePlaying ?? false
            filled: true
            icon: root.player?.isPlaying ? "pause-dark" : "play-dark"
            implicitHeight: 36
            label: I18n.tr(root.player?.isPlaying ? "media.pause" : "media.play")

            onClicked: root.player?.togglePlaying()
        }

        IconButton {
            enabled: root.player?.canGoNext ?? false
            icon: "next"
            label: I18n.tr("media.next")

            onClicked: root.player?.next()
        }

        IconButton {
            icon: "chevron-right"
            label: I18n.tr("media.forward")
            visible: !root.timed && (root.player?.canSeek ?? false)

            onClicked: root.player?.seek(10)
        }

        IconButton {
            id: loop

            readonly property int mode: root.player?.loopState ?? MprisLoopState.None

            active: mode !== MprisLoopState.None
            enabled: root.player?.loopSupported ?? false
            icon: "repeat"
            label: I18n.tr(mode === MprisLoopState.Track ? "media.repeat.track" : mode === MprisLoopState.Playlist ? "media.repeat.list" : "media.repeat.none")

            onClicked: {
                if (!root.player)
                    return;
                const next = {
                    [MprisLoopState.None]: MprisLoopState.Playlist,
                    [MprisLoopState.Playlist]: MprisLoopState.Track,
                    [MprisLoopState.Track]: MprisLoopState.None
                };
                root.player.loopState = next[mode];
            }

            Label {
                anchors.bottom: parent.bottom
                anchors.right: parent.right
                font.pixelSize: Typography.small
                text: "1"
                visible: loop.mode === MprisLoopState.Track
            }
        }
    }

    RowLayout {
        spacing: Metrics.space2
        visible: (root.player?.volumeSupported ?? false) || (root.stream?.ready ?? false)

        Icon {
            name: "vol"
            opacity: 0.65
        }

        Slider {
            Layout.fillWidth: true
            enabled: root.stream !== null || (root.player?.canControl ?? false)
            label: I18n.tr("audio.volume")
            value: root.stream ? Units.volumeToPercent(root.stream.audio?.volume ?? 0) : (root.player?.volume ?? 0) * 100

            onMoved: value => {
                if (root.stream?.audio)
                    root.stream.audio.volume = Units.percentToVolume(value);
                else if (root.player)
                    root.player.volume = value / 100;
            }
        }
    }
}
