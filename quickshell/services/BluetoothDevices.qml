pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Bluetooth
import Quickshell.Io

Singleton {
    id: root

    readonly property BluetoothAdapter adapter: Bluetooth.defaultAdapter
    readonly property bool enabled: adapter?.enabled ?? false
    readonly property var devices: {
        const rank = device => (device.connected ? 2 : 0) + (device.paired ? 1 : 0);
        // Strangers without a name only show their address: they are noise.
        return (adapter?.devices.values ?? []).filter(device => device.paired || device.connected || device.deviceName).sort((a, b) => rank(b) - rank(a) || a.name.localeCompare(b.name));
    }
    readonly property var active: devices.find(device => device.connected) ?? null
    property BluetoothDevice pairing: null

    function setEnabled(on: bool): void {
        if (!adapter)
            return;
        if (on && adapter.state === BluetoothAdapterState.Blocked)
            unblock.running = true;
        else
            adapter.enabled = on;
    }

    function scan(on: bool): void {
        if (enabled)
            adapter.discovering = on;
    }

    function toggle(device: BluetoothDevice): void {
        if (device.connected) {
            device.disconnect();
        } else if (device.paired) {
            device.connect();
        } else {
            pairing = device;
            device.pair();
        }
    }

    Connections {
        target: root.pairing

        function onPairedChanged(): void {
            const device = root.pairing;
            if (!device.paired)
                return;
            device.trusted = true;
            device.connect();
            root.pairing = null;
        }
    }

    Process {
        id: unblock

        command: ["rfkill", "unblock", "bluetooth"]
        onExited: root.adapter.enabled = true
    }
}
