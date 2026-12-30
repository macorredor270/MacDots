pragma Singleton
import QtQuick
import Quickshell

// Changes that need an administrator, one at a time. The password has its own window.
Singleton {
    id: root

    readonly property var state: Macd.admin
    readonly property int disconnects: Macd.disconnects
    property string working: ""
    property string last: ""
    property bool refreshInFlight
    readonly property bool failed: state?.failed ?? false
    // What to tell about the last change of `name`.
    function result(name: string): string {
        if (working === name)
            return I18n.tr("admin.working");
        if (last !== name)
            return "";
        return I18n.tr(failed ? "admin.failed" : "admin.done");
    }

    function refresh(): void {
        last = "";
        if (!working) {
            refreshInFlight = true;
            Macd.send("get_admin", {});
        }
    }

    function run(name: string, type: string, fields: var): void {
        if (working)
            return;
        working = name;
        Macd.send(type, fields);
    }

    onDisconnectsChanged: {
        if (disconnects > 0) {
            refreshInFlight = false;
            working = "";
        }
    }
    onStateChanged: {
        if (refreshInFlight && working) {
            refreshInFlight = false;
            return;
        }
        refreshInFlight = false;
        last = working;
        working = "";
    }
}
