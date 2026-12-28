import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.widgets

LazyLoader {
    active: Windows.current === "welcome"

    PagesModal {
        readonly property var files: ({
                home: "HomePage.qml",
                shortcuts: "ShortcutsPage.qml",
                news: "NewsPage.qml"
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
                        id: "news",
                        icon: "refresh"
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
