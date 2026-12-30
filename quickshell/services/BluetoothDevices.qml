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
        if (views <= 0)
            return [];
        const rank = device => (device.connected ? 2 : 0) + (device.paired ? 1 : 0);
        // Strangers without a name only show their address: they are noise.
        return [...(adapter?.devices.values ?? [])].filter(device => device.paired || device.connected || device.deviceName).sort((a, b) => rank(b) - rank(a) || a.name.localeCompare(b.name));
    }
    readonly property var active: adapter?.devices.values.find(device => device.connected) ?? null
    property BluetoothDevice pairing: null
    // Lists on screen: it searches while there is one.
    property int views

    function setEnabled(on: bool): void {
        if (!adapter)
            return;
        if (!on)
            pairing = null;
        if (on && adapter.state === BluetoothAdapterState.Blocked)
            unblock.running = true;
        else
            adapter.enabled = on;
    }

    function toggle(device: BluetoothDevice): void {
        if (!device)
            return;
        if (device.connected) {
            device.disconnect();
        } else if (device.paired) {
            device.connect();
        } else {
            pairing = device;
            device.pair();
        }
    }

    Binding {
        property: "discovering"
        restoreMode: Binding.RestoreNone
        target: root.adapter
        value: root.views > 0
        when: root.enabled
    }

    Connections {
        target: root.pairing

        function onPairedChanged(): void {
            const device = root.pairing;
            if (!device?.paired)
                return;
            device.trusted = true;
            device.connect();
            root.pairing = null;
        }

        function onPairingChanged(): void {
            const device = root.pairing;
            if (device && !device.pairing && !device.paired)
                root.pairing = null;
        }
    }

    Process {
        id: unblock

        command: ["rfkill", "unblock", "bluetooth"]
        onExited: (code, status) => {
            if (code === 0 && root.adapter)
                root.adapter.enabled = true;
        }
    }
}
