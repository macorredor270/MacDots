import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

ColumnLayout {
    spacing: Metrics.space3
    width: 300

    RowLayout {
        spacing: Metrics.space2
        visible: Audio.ready

        IconButton {
            active: !Audio.muted
            icon: "vol"
            label: I18n.tr("audio.mute")
            opacity: Audio.muted ? 0.4 : 1

            onClicked: Audio.toggleMute()
        }

        Slider {
            Layout.fillWidth: true
            label: I18n.tr("audio.volume")
            value: Audio.percent

            onMoved: value => Audio.setPercent(value)
        }

        Label {
            Layout.preferredWidth: 34
            color: Audio.muted ? Colors.textMuted : Colors.text
            font.pixelSize: Typography.small
            horizontalAlignment: Text.AlignRight
            text: `${Audio.percent}%`
        }
    }

    Separator {
        Layout.fillWidth: true
        visible: Audio.ready
    }

    WifiSection {
        Layout.fillWidth: true
    }

    // Under the list, which is what grows.
    RowLayout {
        spacing: Metrics.space4
        visible: Macd.metrics !== null

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: `${I18n.tr("tasks.perf.download")} ${Units.speed(Macd.metrics?.download_per_second ?? 0)}`
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: `${I18n.tr("tasks.perf.upload")} ${Units.speed(Macd.metrics?.upload_per_second ?? 0)}`
        }
    }

    Separator {
        Layout.fillWidth: true
        visible: BluetoothDevices.adapter !== null
    }

    BluetoothSection {
        Layout.fillWidth: true
    }
}
