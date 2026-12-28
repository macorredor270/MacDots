pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Networking

Singleton {
    id: root

    readonly property var device: Networking.devices.values.find(device => device.type === DeviceType.Wifi) ?? null
    readonly property bool enabled: Networking.wifiEnabled
    // Quickshell only looks for NetworkManager when it starts.
    readonly property bool reachable: Networking.backend !== NetworkBackendType.None
    // Lists on screen. The networks that are not saved only exist while one of them is scanning.
    property int views
    readonly property var networks: {
        // In steps, so rows do not jump with every small change of the signal.
        const rank = network => (network.connected ? 4 : 0) + (network.known ? 2 : 0) + Math.round(network.signalStrength * 4) / 4;
        return [...(device?.networks.values ?? [])].filter(network => network.name).sort((a, b) => rank(b) - rank(a));
    }
    readonly property var active: networks.find(network => network.connected) ?? null

    // Network whose password is being asked, and what went wrong last time.
    property var asking: null
    property var trying: null
    property string error: ""

    function setEnabled(on: bool): void {
        trying = null;
        cancel();
        Networking.wifiEnabled = on;
    }

    function needsPassword(network: var): bool {
        return network.security !== WifiSecurityType.Open && network.security !== WifiSecurityType.Owe;
    }

    function toggle(network: var): void {
        if (network.stateChanging)
            return;
        if (network.connected) {
            network.disconnect();
        } else if (network.known || !needsPassword(network)) {
            error = "";
            trying = network;
            network.connect();
        } else if (takesPassword(network)) {
            error = "";
            asking = network;
        } else {
            cancel();
            error = I18n.tr("wifi.failed");
        }
    }

    // Quickshell cannot join WEP nor company networks.
    function takesPassword(network: var): bool {
        return [WifiSecurityType.WpaPsk, WifiSecurityType.Wpa2Psk, WifiSecurityType.Sae].includes(network.security);
    }

    // NetworkManager refuses shorter ones, and Quickshell does not say so.
    function acceptable(password: string): bool {
        return password.length >= 8;
    }

    function submit(password: string): void {
        if (!asking || !acceptable(password) || asking.stateChanging)
            return;
        error = "";
        trying = asking;
        asking.connectWithPsk(password);
    }

    function fail(): void {
        error = I18n.tr(asking ? "wifi.wrong_password" : "wifi.failed");
        if (takesPassword(trying))
            asking = trying;
    }

    function cancel(): void {
        asking = null;
        error = "";
    }

    Binding {
        // The networks come back at once, in the middle of the view that asks for them being built.
        delayed: true
        property: "scannerEnabled"
        restoreMode: Binding.RestoreNone
        target: root.device
        value: root.views > 0
        when: root.device !== null
    }

    Connections {
        target: root.trying

        function onConnectionFailed(): void {
            root.fail();
        }

        // Some refusals do not come with the signal above.
        function onStateChangingChanged(): void {
            if (!root.trying.stateChanging && !root.trying.connected)
                root.fail();
        }

        function onConnectedChanged(): void {
            if (!root.trying.connected)
                return;
            root.trying = null;
            root.cancel();
        }
    }
}
