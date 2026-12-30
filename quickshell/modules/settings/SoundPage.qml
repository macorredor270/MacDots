pragma ComponentBehavior: Bound
import QtQuick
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

    component DeviceRow: SettingRow {
        id: device

        required property var nodes
        required property PwNode current

        signal chosen(node: PwNode)

        title: I18n.tr("sound.device")
        visible: nodes.length > 0

        Select {
            label: device.title
            options: device.nodes.map(node => ({
                        value: node.id,
                        text: Audio.nameOf(node)
                    }))
            other: device.current ? Audio.nameOf(device.current) : "—"
            value: device.current?.id

            onPicked: value => {
                const found = device.nodes.find(node => node.id === value);
                if (found)
                    device.chosen(found);
            }
        }
    }

    component None: Label {
        color: Colors.textMuted
    }

    Group {
        title: I18n.tr("sound.output")

        DeviceRow {
            current: Audio.sink
            nodes: Audio.sinks

            onChosen: node => Pipewire.preferredDefaultAudioSink = node
        }

        VolumeRow {
            muted: Audio.muted
            percent: Audio.percent
            title: I18n.tr("audio.volume")
            visible: Audio.ready

            onMoved: percent => Audio.setPercent(percent)
            onToggled: Audio.toggleMute()
        }

        None {
            text: I18n.tr("sound.output.none")
            visible: Audio.sinks.length === 0
        }
    }

    Group {
        title: I18n.tr("sound.input")

        DeviceRow {
            current: Audio.source
            nodes: Audio.sources

            onChosen: node => Pipewire.preferredDefaultAudioSource = node
        }

        VolumeRow {
            icon: "mic"
            muted: Audio.micMuted
            percent: Audio.micPercent
            title: I18n.tr("audio.volume")
            visible: Audio.micReady

            onMoved: percent => Audio.setMicPercent(percent)
            onToggled: Audio.toggleMic()
        }

        None {
            text: I18n.tr("sound.input.none")
            visible: Audio.sources.length === 0
        }
    }

    Group {
        title: I18n.tr("sound.apps")

        None {
            text: I18n.tr("sound.apps.empty")
            visible: Audio.streams.length === 0
        }

        Repeater {
            model: ScriptModel {
                values: Audio.streams
            }

            VolumeRow {
                required property PwNode modelData

                muted: modelData?.audio?.muted ?? false
                percent: Units.volumeToPercent(modelData?.audio?.volume ?? 0)
                title: modelData?.properties["application.name"] || Audio.nameOf(modelData)

                onMoved: percent => {
                    if (modelData?.audio)
                        modelData.audio.volume = Units.percentToVolume(percent);
                }
                onToggled: {
                    if (modelData?.audio)
                        modelData.audio.muted = !modelData.audio.muted;
                }
            }
        }
    }

    EqualizerGroup {}
}
