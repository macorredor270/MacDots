import QtQuick
import QtQuick.Layouts
import qs.services
import qs.widgets

Page {
    title: `${I18n.tr("settings.network")} · Bluetooth`

    Group {
        visible: Wifi.device !== null

        WifiSection {
            Layout.fillWidth: true
            unfolded: true
        }
    }

    Group {
        visible: BluetoothDevices.adapter !== null

        BluetoothSection {
            Layout.fillWidth: true
        }
    }
}
