pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Networking
import qs.services
import qs.theme

ColumnLayout {
    id: root

    property alias roomy: section.roomy
    property bool counted

    function syncViews(active: bool): void {
        if (active === counted)
            return;
        counted = active;
        Wifi.views = Math.max(0, Wifi.views + (active ? 1 : -1));
    }

    function updateListing(): void {
        syncViews(section.listing);
    }

    function status(): string {
        if (!Wifi.reachable)
            return I18n.tr("wifi.no_service");
        if (!Wifi.device)
            return I18n.tr("wifi.no_adapter");
        if (!Wifi.enabled)
            return I18n.tr("wifi.off");
        if (Wifi.active)
            return Wifi.active.name;
        if (section.listing && Wifi.networks.length === 0)
            return I18n.tr(patience.running ? "wifi.searching" : "wifi.none");
        return "";
    }

    spacing: Metrics.space3

    Component.onDestruction: {
        Wifi.cancel();
        syncViews(false);
    }

    // An empty list is only bad news after a whole search.
    Timer {
        id: patience

        interval: 10000
        running: section.listing
    }

    DeviceSection {
        id: section

        Layout.fillWidth: true
        expanded: true
        foldable: false
        icon: "wifi"
        items: Wifi.networks
        on: Wifi.enabled
        status: root.status()
        title: "Wi-Fi"
        usable: Wifi.device !== null

        onListingChanged: Qt.callLater(root.updateListing)
        onToggled: on => Wifi.setEnabled(on)

        row: Component {
            ListRow {
                required property WifiNetwork modelData

                ruled: root.roomy
                marked: modelData?.connected ?? false
                meta: modelData?.stateChanging ? I18n.tr("wifi.connecting") : modelData?.connected ? I18n.tr("bluetooth.connected") : ""
                text: modelData?.name ?? ""
                trailingIcons: [...(modelData && Wifi.needsPassword(modelData) ? ["lock"] : []), Wifi.signalIcon(modelData?.signalStrength ?? 0)]
                width: ListView.view?.width ?? 0

                onClicked: {
                    if (modelData)
                        Wifi.toggle(modelData);
                }
            }
        }
    }

    TextButton {
        text: I18n.tr("wifi.restart")
        visible: !Wifi.reachable

        onClicked: Quickshell.execDetached(["mac", "shell", "restart"])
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
        Layout.bottomMargin: root.roomy ? Metrics.space4 : 0
        Layout.fillWidth: true
        Layout.maximumWidth: 360
        active: Wifi.asking !== null
        visible: active

        Keys.onEscapePressed: Wifi.cancel()

        sourceComponent: ColumnLayout {
            function clearSecret(): void {
                password.text = "";
                password.revealed = false;
            }

            function submitSecret(): void {
                const value = password.text;
                if (!Wifi.acceptable(value) || (Wifi.asking?.stateChanging ?? false))
                    return;
                clearSecret();
                Wifi.submit(value);
            }

            spacing: Metrics.space2

            Component.onCompleted: password.focusInput()

            Connections {
                target: Wifi

                function onAskingChanged(): void {
                    clearSecret();
                    if (Wifi.asking)
                        password.focusInput();
                }

                function onErrorChanged(): void {
                    if (Wifi.error)
                        clearSecret();
                }
            }

            Label {
                Layout.fillWidth: true
                text: Wifi.asking?.name ?? ""
            }

            Field {
                id: password

                Layout.fillWidth: true
                placeholder: I18n.tr("wifi.password")
                secret: true

                onAccepted: submitSecret()
                onCancelled: {
                    clearSecret();
                    Wifi.cancel();
                }
            }

            RowLayout {
                Layout.alignment: Qt.AlignRight
                spacing: Metrics.space2

                TextButton {
                    text: I18n.tr("common.cancel")

                    onClicked: {
                        clearSecret();
                        Wifi.cancel();
                    }
                }

                TextButton {
                    enabled: Wifi.acceptable(password.text) && !(Wifi.asking?.stateChanging ?? false)
                    primary: true
                    text: I18n.tr(Wifi.asking?.stateChanging ? "wifi.connecting" : "wifi.connect")

                    onClicked: submitSecret()
                }
            }
        }
    }
}
