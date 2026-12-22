import QtQuick
import Quickshell
import qs.services
import qs.widgets

Column {
    id: root

    function launch(command: list<string>): void {
        Popovers.close();
        Quickshell.execDetached(command);
    }

    width: 200

    ListRow {
        focus: true
        icon: "desktop"
        text: I18n.tr("menu.apps")
        width: parent.width

        onClicked: root.launch(["rofi", "-show", "drun"])
    }

    ListRow {
        icon: "lock"
        text: I18n.tr("menu.lock")
        width: parent.width

        onClicked: root.launch(["hyprlock"])
    }
}
