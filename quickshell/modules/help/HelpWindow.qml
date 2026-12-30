import QtQuick
import Quickshell
import qs.services
import qs.widgets

AppWindow {
    id: root

    readonly property list<string> tabs: ["shortcuts", "news"]
    property string initialPage: ""
    property string tab: tabs.includes(initialPage) ? initialPage : Quickshell.env("MACDOTS_PAGE") === "news" ? "news" : "shortcuts"

    appId: "dev.macorredor.MacDots.Help"
    preferred: Qt.size(660, 620)
    title: I18n.tr("help.title")

    leading: Tabs {
        current: root.tab
        tabs: root.tabs.map(id => ({
                    id,
                    text: I18n.tr(`help.${id}`)
                }))

        onChosen: id => {
            root.tab = id;
            search.text = "";
        }
    }
    trailing: Field {
        id: search

        placeholder: I18n.tr("common.search")
        width: 176

        // What is found is read, not chosen: the list moves without leaving the search.
        Keys.onDownPressed: root.tab === "shortcuts" ? shortcuts.scroll(1) : newsLoader.item?.scroll(1)
        Keys.onUpPressed: root.tab === "shortcuts" ? shortcuts.scroll(-1) : newsLoader.item?.scroll(-1)
        onCancelled: text = ""
    }

    Component.onCompleted: search.focusInput()
    onAsked: page => {
        if (tabs.includes(page))
            tab = page;
    }

    Shortcut {
        sequences: [StandardKey.Find]

        onActivated: search.focusInput()
    }

    ShortcutsView {
        id: shortcuts

        anchors.fill: parent
        filter: root.tab === "shortcuts" ? search.text : ""
        focus: root.tab === "shortcuts"
        visible: root.tab === "shortcuts"
    }

    Loader {
        id: newsLoader

        active: root.tab === "news"
        anchors.fill: parent
        focus: root.tab === "news"
        visible: root.tab === "news"

        sourceComponent: NewsView {
            filter: root.tab === "news" ? search.text : ""
        }
    }
}
