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

    width: 260

    ListRow {
        focus: true
        icon: "desktop"
        text: I18n.tr("menu.apps")
        width: parent.width

        onClicked: root.launch(["rofi", "-show", "drun"])
    }

    ListRow {
        icon: "image"
        text: I18n.tr("wallpapers.title")
        width: parent.width

        onClicked: Windows.show("wallpapers")
    }

    ListRow {
        icon: "settings"
        text: I18n.tr("settings.title")
        width: parent.width

        onClicked: Windows.show("settings")
    }

    ListRow {
        icon: "pulse"
        text: I18n.tr("system.title")
        width: parent.width

        // In the same place: the bar may not have its own.
        onClicked: Popovers.current = "system"
    }

    ListRow {
        icon: "cpu"
        text: I18n.tr("tasks.title")
        width: parent.width

        onClicked: Windows.show("tasks")
    }

    ListRow {
        icon: "help"
        text: I18n.tr("help.title")
        width: parent.width

        onClicked: Windows.show("welcome")
    }

    ListRow {
        icon: "lock"
        text: I18n.tr("menu.lock")
        width: parent.width

        onClicked: root.launch(["mac", "shell", "lock"])
    }
}
