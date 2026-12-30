pragma ComponentBehavior: Bound
import QtQuick
import Quickshell.Bluetooth
import qs.services

DeviceSection {
    id: root

    property bool counted

    function syncViews(active: bool): void {
        if (active === counted)
            return;
        counted = active;
        BluetoothDevices.views = Math.max(0, BluetoothDevices.views + (active ? 1 : -1));
    }

    icon: "bluetooth"
    items: BluetoothDevices.devices
    on: BluetoothDevices.enabled
    status: BluetoothDevices.active?.name ?? ""
    title: "Bluetooth"
    visible: BluetoothDevices.adapter !== null

    Component.onDestruction: syncViews(false)
    onListingChanged: syncViews(listing)
    onToggled: on => BluetoothDevices.setEnabled(on)

    row: Component {
        ListRow {
            required property BluetoothDevice modelData
            readonly property bool busy: Boolean(modelData?.pairing || modelData?.state === BluetoothDeviceState.Connecting)

            ruled: root.roomy
            marked: modelData?.connected ?? false
            meta: busy ? I18n.tr("wifi.connecting") : modelData?.connected ? I18n.tr("bluetooth.connected") : modelData?.paired ? I18n.tr("bluetooth.saved") : ""
            text: modelData?.name ?? ""
            width: ListView.view?.width ?? 0

            onClicked: {
                if (modelData)
                    BluetoothDevices.toggle(modelData);
            }
        }
    }
}
