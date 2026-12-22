pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell.Bluetooth
import Quickshell.Networking
import qs.services
import qs.theme
import qs.widgets

ColumnLayout {
    id: root

    spacing: Metrics.space3
    width: 300

    Component.onDestruction: Wifi.cancel()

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

    DeviceSection {
        icon: "wifi"
        items: Wifi.networks
        on: Wifi.enabled
        status: Wifi.enabled ? Wifi.active?.name ?? "" : I18n.tr("wifi.off")
        title: "Wi-Fi"
        visible: Wifi.device !== null

        onScan: on => Wifi.scan(on)
        onToggled: on => Wifi.setEnabled(on)

        row: Component {
            ListRow {
                required property WifiNetwork modelData

                marked: modelData.connected
                meta: modelData.stateChanging ? I18n.tr("wifi.connecting") : `${Math.round(modelData.signalStrength * 100)}%`
                text: modelData.name
                trailingIcon: Wifi.needsPassword(modelData) ? "lock" : ""
                width: ListView.view.width

                onClicked: Wifi.toggle(modelData)
            }
        }
    }

    Label {
        Layout.fillWidth: true
        color: Colors.critical
        font.pixelSize: Typography.small
        text: Wifi.error
        visible: text !== ""
        wrapMode: Text.Wrap
    }

    Loader {
        Layout.fillWidth: true
        active: Wifi.asking !== null
        visible: active

        sourceComponent: ColumnLayout {
            spacing: Metrics.space2

            Component.onCompleted: {
                Popovers.pinned = true;
                password.focusInput();
            }
            Component.onDestruction: Popovers.pinned = false

            Label {
                Layout.fillWidth: true
                text: Wifi.asking?.name ?? ""
            }

            PasswordField {
                id: password

                Layout.fillWidth: true
                placeholder: I18n.tr("wifi.password")

                onAccepted: Wifi.submit(text)
                onCancelled: Wifi.cancel()
            }

            RowLayout {
                Layout.alignment: Qt.AlignRight
                spacing: Metrics.space2

                TextButton {
                    text: I18n.tr("common.cancel")

                    onClicked: Wifi.cancel()
                }

                TextButton {
                    enabled: password.text !== "" && !(Wifi.asking?.stateChanging ?? false)
                    primary: true
                    text: I18n.tr(Wifi.asking?.stateChanging ? "wifi.connecting" : "wifi.connect")

                    onClicked: Wifi.submit(password.text)
                }
            }
        }
    }

    Separator {
        Layout.fillWidth: true
        visible: Wifi.device !== null && BluetoothDevices.adapter !== null
    }

    DeviceSection {
        icon: "bluetooth"
        items: BluetoothDevices.devices
        on: BluetoothDevices.enabled
        status: BluetoothDevices.active?.name ?? ""
        title: "Bluetooth"
        visible: BluetoothDevices.adapter !== null

        onScan: on => BluetoothDevices.scan(on)
        onToggled: on => BluetoothDevices.setEnabled(on)

        row: Component {
            ListRow {
                required property BluetoothDevice modelData
                readonly property bool busy: modelData.pairing || modelData.state === BluetoothDeviceState.Connecting

                marked: modelData.connected
                meta: busy ? I18n.tr("wifi.connecting") : modelData.connected ? I18n.tr("bluetooth.connected") : modelData.paired ? I18n.tr("bluetooth.saved") : ""
                text: modelData.name
                width: ListView.view.width

                onClicked: BluetoothDevices.toggle(modelData)
            }
        }
    }
}
