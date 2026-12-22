import QtQuick
import QtQuick.Layouts
import qs.modules.settings
import qs.services
import qs.theme
import qs.widgets

Page {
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
    title: I18n.tr("settings.network")

    Component.onCompleted: Macd.send("get_networks", {})
    onActiveChanged: Macd.send("get_networks", {})

    Label {
        Layout.fillWidth: true
        color: root.active || Macd.networks?.connection ? Colors.positive : Colors.textMuted
        text: root.status()
        wrapMode: Text.Wrap
    }

    Group {
        visible: Wifi.device !== null

        WifiSection {
            Layout.fillWidth: true
            unfolded: true
        }
    }
}
