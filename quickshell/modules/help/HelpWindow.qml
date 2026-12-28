import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

AppWindow {
    id: root

    readonly property list<string> tabs: ["shortcuts", "news"]
    property string tab: Quickshell.env("MACDOTS_PAGE") === "news" ? "news" : "shortcuts"

    appId: "dev.macorredor.MacDots.Help"
    preferred: Qt.size(640, 600)
    title: I18n.tr("help.title")

    leading: Tabs {
        current: root.tab
        tabs: root.tabs.map(id => ({
                    id,
                    text: I18n.tr(`help.${id}`)
                }))

        onChosen: id => root.tab = id
    }
    trailing: Field {
        id: search

        placeholder: I18n.tr("common.search")
        visible: root.tab === "shortcuts"
        width: 160

        // What is found is read, not chosen: the list moves without leaving the search.
        Keys.onDownPressed: shortcuts.scroll(1)
        Keys.onUpPressed: shortcuts.scroll(-1)
        onCancelled: text = ""
    }

    Component.onCompleted: search.focusInput()
    onAsked: page => {
        if (tabs.includes(page))
            tab = page;
    }

    Shortcut {
        sequences: [StandardKey.Find]

        onActivated: {
            root.tab = "shortcuts";
            search.focusInput();
        }
    }

    ShortcutsView {
        id: shortcuts

        anchors.fill: parent
        filter: search.text
        focus: root.tab === "shortcuts"
        visible: focus
    }

    NewsView {
        anchors.fill: parent
        focus: root.tab === "news"
        visible: focus
    }
}
