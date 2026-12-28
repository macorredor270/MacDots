import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

Step {
    id: root

    readonly property string active: Wifi.active?.name ?? ""

    function status(): string {
        if (active)
            return I18n.tr("setup.network.wifi", active);
        if (Macd.networks?.connection)
            return I18n.tr("setup.network.online");
        if (!Wifi.device)
            return I18n.tr("setup.network.cable");
        return I18n.tr(Wifi.enabled ? "setup.network.choose" : "setup.network.off");
    }

    about: I18n.tr("setup.network.about")
    title: I18n.tr("network.name")

    Component.onCompleted: Macd.send("get_networks", {})
    onActiveChanged: Macd.send("get_networks", {})

    Label {
        Layout.fillWidth: true
        color: root.active || Macd.networks?.connection ? Colors.positive : Colors.textMuted
        horizontalAlignment: Text.AlignHCenter
        text: root.status()
        wrapMode: Text.Wrap
    }

    Group {
        WifiSection {
            roomy: true
            Layout.fillWidth: true
        }
    }

    Group {
        visible: BluetoothDevices.adapter !== null

        BluetoothSection {
            Layout.fillWidth: true
            roomy: true
        }
    }
}
