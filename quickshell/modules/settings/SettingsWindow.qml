import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.widgets

LazyLoader {
    active: Windows.current === "settings"

    PagesModal {
        groups: [
            {
                title: "settings.group.environment",
                pages: [
                    {
                        id: "desktop",
                        icon: "desktop"
                    },
                    {
                        id: "bar",
                        icon: "bar"
                    },
                    {
                        id: "displays",
                        icon: "display"
                    },
                    {
                        id: "input",
                        icon: "keyboard"
                    },
                    {
                        id: "lock",
                        icon: "lock"
                    },
                    {
                        id: "terminal",
                        icon: "terminal"
                    }
                ]
            },
            {
                title: "settings.group.devices",
                pages: [
                    {
                        id: "sound",
                        icon: "vol"
                    },
                    {
                        id: "network",
                        icon: "wifi"
                    }
                ]
            },
            {
                title: "settings.group.computer",
                pages: [
                    {
                        id: "session",
                        icon: "power"
                    },
                    {
                        id: "security",
                        icon: "shield"
                    },
                    {
                        id: "community",
                        icon: "chat"
                    },
                    {
                        id: "diagnostics",
                        icon: "pulse"
                    },
                    {
                        id: "about",
                        icon: "mac"
                    }
                ]
            }
        ]
        page: Windows.settingsPage
        preferredHeight: 680
        prefix: "settings"
        source: Qt.resolvedUrl(`${page[0].toUpperCase()}${page.slice(1)}Page.qml`)
        title: I18n.tr("settings.title")

        onChosen: page => Windows.settingsPage = page

        ListRow {
            Layout.fillWidth: true
            icon: "image"
            text: I18n.tr("wallpapers.title")

            onClicked: Windows.show("wallpapers")
        }

        ListRow {
            Layout.fillWidth: true
            icon: "help"
            text: I18n.tr("welcome.entry")

            onClicked: Windows.showWelcome("home")
        }

        ListRow {
            Layout.fillWidth: true
            icon: "refresh"
            text: I18n.tr("updates.title")

            onClicked: Windows.show("updater")
        }
    }
}
