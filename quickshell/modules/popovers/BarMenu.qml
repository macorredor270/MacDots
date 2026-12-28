import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Windows-taskbar-style quick menu opened from empty space on the bar.
Column {
    id: root

    spacing: 2
    width: 244

    ListRow {
        focus: true
        icon: "cpu"
        markable: false
        text: I18n.tr("tasks.title")
        width: parent.width

        onClicked: {
            Popovers.close();
            Windows.show("tasks");
        }
    }

    ListRow {
        icon: "download"
        markable: false
        text: I18n.tr("updates.title")
        width: parent.width

        onClicked: {
            Popovers.close();
            Windows.show("updater");
        }
    }

    ListRow {
        icon: "help"
        markable: false
        text: I18n.tr("help.title")
        width: parent.width

        onClicked: {
            Popovers.close();
            Windows.show("welcome");
        }
    }

    Item {
        height: Metrics.space2 + 1
        width: parent.width

        Separator {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width
        }
    }

    ListRow {
        icon: "settings"
        markable: false
        text: I18n.tr("settings.title")
        width: parent.width

        onClicked: {
            Popovers.close();
            Windows.show("settings");
        }
    }

    ListRow {
        icon: "bar"
        markable: false
        text: I18n.tr("settings.bar")
        width: parent.width

        onClicked: {
            Popovers.close();
            Windows.openApp("settings", "bar");
        }
    }

    ListRow {
        icon: "image"
        markable: false
        text: I18n.tr("wallpapers.title")
        width: parent.width

        onClicked: {
            Popovers.close();
            Windows.show("wallpapers");
        }
    }

    ListRow {
        icon: "display"
        markable: false
        text: I18n.tr("shortcuts.region")
        width: parent.width

        onClicked: {
            Popovers.close();
            Quickshell.execDetached(["sh", "-c", "sleep 0.18 && exec mac screenshot region"]);
        }
    }

    Item {
        height: Metrics.space2 + 1
        width: parent.width

        Separator {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width
        }
    }

    ListRow {
        icon: "lock"
        markable: false
        text: I18n.tr("menu.lock")
        width: parent.width

        onClicked: {
            Popovers.close();
            Quickshell.execDetached(["mac", "shell", "lock"]);
        }
    }
}
