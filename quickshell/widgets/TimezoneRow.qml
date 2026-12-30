import QtQuick
import qs.services

SettingRow {
    id: root

    property bool searching
    readonly property var found: Macd.timezone

    about: {
        if (searching)
            return I18n.tr("timezone.searching");
        if (found?.unknown)
            return I18n.tr("timezone.unknown");
        return I18n.tr("timezone.about", (found?.zone ?? "").replace(/_/g, " "));
    }
    title: I18n.tr("settings.autoTimezone")

    Component.onCompleted: Macd.send("get_timezone", {})
    onFoundChanged: searching = false

    Connections {
        function onDisconnected(): void {
            root.searching = false;
        }

        target: Macd
    }

    TextButton {
        enabled: !root.searching
        text: I18n.tr("timezone.detect")

        onClicked: {
            root.searching = true;
            Macd.send("sync_timezone", {
                manual: true
            });
        }
    }

    Switch {
        checked: Macd.settings.autoTimezone ?? false
        label: root.title

        onToggled: checked => Macd.set("autoTimezone", checked)
    }
}
