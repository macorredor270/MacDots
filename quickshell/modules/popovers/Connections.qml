import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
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
            color: Audio.muted ? Colors.textFaint : Colors.text
            font.family: Typography.mono
            font.pixelSize: Typography.small
            horizontalAlignment: Text.AlignRight
            text: `${Audio.percent}%`
        }
    }

    Separator {
        Layout.fillWidth: true
        visible: Audio.ready && (Wifi.device !== null || BluetoothDevices.adapter !== null)
    }

    WifiSection {
        Layout.fillWidth: true
    }

    Separator {
        Layout.fillWidth: true
        visible: Wifi.device !== null && BluetoothDevices.adapter !== null
    }

    BluetoothSection {
        Layout.fillWidth: true
    }
}
