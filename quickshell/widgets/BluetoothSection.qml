pragma ComponentBehavior: Bound
import QtQuick
import Quickshell.Bluetooth
import qs.services

DeviceSection {
    id: root

    icon: "bluetooth"
    items: BluetoothDevices.devices
    on: BluetoothDevices.enabled
    status: BluetoothDevices.active?.name ?? ""
    title: "Bluetooth"
    visible: BluetoothDevices.adapter !== null

    Component.onDestruction: {
        if (listing)
            BluetoothDevices.views--;
    }
    onListingChanged: BluetoothDevices.views += listing ? 1 : -1
    onToggled: on => BluetoothDevices.setEnabled(on)

    row: Component {
        ListRow {
            required property BluetoothDevice modelData
            readonly property bool busy: modelData.pairing || modelData.state === BluetoothDeviceState.Connecting

            ruled: root.roomy
            marked: modelData.connected
            meta: busy ? I18n.tr("wifi.connecting") : modelData.connected ? I18n.tr("bluetooth.connected") : modelData.paired ? I18n.tr("bluetooth.saved") : ""
            text: modelData.name
            width: ListView.view.width

            onClicked: BluetoothDevices.toggle(modelData)
        }
    }
}
