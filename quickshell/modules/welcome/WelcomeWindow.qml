import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.widgets

LazyLoader {
    active: Windows.current === "welcome"

    PagesModal {
        // Two of them are the ones of Settings.
        readonly property var files: ({
                home: "HomePage.qml",
                shortcuts: "ShortcutsPage.qml",
                diagnostics: "../settings/DiagnosticsPage.qml",
                news: "NewsPage.qml",
                about: "../settings/AboutPage.qml"
            })

        groups: [
            {
                pages: [
                    {
                        id: "home",
                        icon: "mac"
                    },
                    {
                        id: "shortcuts",
                        icon: "keyboard"
                    },
                    {
                        id: "diagnostics",
                        icon: "pulse"
                    },
                    {
                        id: "news",
                        icon: "refresh"
                    },
                    {
                        id: "about",
                        icon: "info"
                    }
                ]
            }
        ]
        page: Windows.welcomePage
        preferredHeight: 620
        preferredWidth: 1060
        prefix: "welcome"
        source: Qt.resolvedUrl(files[page])
        title: "MacDots"

        onChosen: page => Windows.welcomePage = page

        ListRow {
            Layout.fillWidth: true
            icon: "settings"
            text: I18n.tr("settings.title")

            onClicked: Windows.show("settings")
        }
    }
}
