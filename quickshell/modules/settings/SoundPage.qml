pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.Pipewire
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Page {
    title: I18n.tr("settings.sound")

    PwObjectTracker {
        objects: Audio.streams
    }

    component Devices: Repeater {
        id: devices

        property PwNode current

        signal chosen(node: PwNode)

        ListRow {
            required property PwNode modelData

            Layout.fillWidth: true
            marked: modelData === devices.current
            text: Audio.nameOf(modelData)

            onClicked: devices.chosen(modelData)
        }
    }

    Group {
        title: I18n.tr("sound.apps")

        Label {
            color: Colors.textMuted
            text: I18n.tr("sound.apps.empty")
            visible: Audio.streams.length === 0
        }

        Repeater {
            model: ScriptModel {
                values: Audio.streams
            }

            VolumeRow {
                required property PwNode modelData

                muted: modelData.audio.muted
                name: modelData.properties["application.name"] || Audio.nameOf(modelData)
                percent: Units.volumeToPercent(modelData.audio.volume)

                onMoved: percent => modelData.audio.volume = Units.percentToVolume(percent)
                onToggled: modelData.audio.muted = !modelData.audio.muted
            }
        }
    }

    Group {
        title: I18n.tr("sound.output")

        VolumeRow {
            muted: Audio.muted
            name: ""
            percent: Audio.percent
            visible: Audio.ready

            onMoved: percent => Audio.setPercent(percent)
            onToggled: Audio.toggleMute()
        }

        Devices {
            current: Audio.sink
            model: Audio.sinks

            onChosen: node => Pipewire.preferredDefaultAudioSink = node
        }
    }

    EqualizerGroup {}

    Group {
        title: I18n.tr("sound.input")

        VolumeRow {
            icon: "mic"
            muted: Audio.micMuted
            name: ""
            percent: Audio.micPercent
            visible: Audio.micReady

            onMoved: percent => Audio.setMicPercent(percent)
            onToggled: Audio.toggleMic()
        }

        Devices {
            current: Audio.source
            model: Audio.sources

            onChosen: node => Pipewire.preferredDefaultAudioSource = node
        }
    }
}
