pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell.Networking
import qs.services
import qs.theme

ColumnLayout {
    id: root

    property bool unfolded

    spacing: Metrics.space3
    visible: Wifi.device !== null

    Component.onDestruction: Wifi.cancel()

    DeviceSection {
        Layout.fillWidth: true
        icon: "wifi"
        items: Wifi.networks
        on: Wifi.enabled
        status: Wifi.enabled ? Wifi.active?.name ?? "" : I18n.tr("wifi.off")
        title: "Wi-Fi"
        expanded: root.unfolded

        onScan: on => Wifi.scan(on)
        onToggled: on => Wifi.setEnabled(on)

        row: Component {
            ListRow {
                required property WifiNetwork modelData

                marked: modelData?.connected ?? false
                meta: modelData?.stateChanging ? I18n.tr("wifi.connecting") : `${Math.round((modelData?.signalStrength ?? 0) * 100)}%`
                text: modelData?.name ?? ""
                trailingIcon: modelData && Wifi.needsPassword(modelData) ? "lock" : ""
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

            Field {
                id: password

                Layout.fillWidth: true
                placeholder: I18n.tr("wifi.password")
                secret: true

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
}
