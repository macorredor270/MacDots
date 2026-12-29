import QtQuick
import Quickshell
import qs.services

// Follows the computer when it travels: looks at the start and in each new network.
Scope {
    id: root

    readonly property var timezone: Macd.timezone
    readonly property string network: Wifi.active?.name ?? ""

    onNetworkChanged: {
        if (network)
            wait.restart();
    }
    onTimezoneChanged: {
        if (!timezone?.previous)
            return;
        Date.timeZoneUpdated();
        Quickshell.execDetached(["notify-send", "-a", "MacDots", "-i", "preferences-system-time", I18n.tr("timezone.changed"), `${timezone.previous} → ${timezone.zone}`]);
    }

    Timer {
        id: wait

        // The network needs a moment before it answers.
        interval: 20000
        running: true

        // It may ask for the password, and not in the middle of the first start.
        onTriggered: {
            if (["setup", "photo", "tour"].includes(Windows.current))
                restart();
            else
                Macd.send("sync_timezone", {
                    manual: false
                });
        }
    }
}
