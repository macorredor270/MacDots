pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

AppWindow {
    id: root

    // `{ id, icon }`, with room between the groups; the name of a page is the text `settings.id`.
    readonly property var groups: [[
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
        ], [
            {
                id: "sound",
                icon: "vol"
            },
            {
                id: "network",
                icon: "wifi"
            }
        ], [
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
                icon: "info"
            }
        ]]
    readonly property list<string> pages: [].concat(...groups).map(page => page.id)
    property string page: pages.includes(Quickshell.env("MACDOTS_PAGE")) ? Quickshell.env("MACDOTS_PAGE") : pages[0]

    // The page changes with the arrows, and the keyboard goes with it.
    property bool walking

    function move(steps: int): void {
        walking = true;
        page = pages[Math.max(0, Math.min(pages.length - 1, pages.indexOf(page) + steps))];
        walking = false;
    }

    // What has the keyboard, always in sight.
    function follow(item: Item): void {
        const view = [list, scroll].find(view => {
            let parent = item?.parent;
            while (parent && parent !== view.contentItem)
                parent = parent.parent;
            return parent;
        });
        if (!view)
            return;
        const top = item.mapToItem(view.contentItem, 0, 0).y;
        const margin = Metrics.space6;
        if (top - margin < view.contentY)
            view.contentY = Math.max(0, top - margin);
        else if (top + item.height + margin > view.contentY + view.height)
            view.contentY = Math.min(view.contentHeight - view.height, top + item.height + margin - view.height);
    }

    function turn(pages: real): void {
        scroll.contentY = Math.max(0, Math.min(scroll.contentHeight - scroll.height, scroll.contentY + pages * scroll.height));
    }

    appId: "dev.macorredor.MacDots.Settings"
    implicitHeight: 640
    implicitWidth: 920
    title: I18n.tr("settings.title")

    onAsked: page => {
        if (pages.includes(page))
            root.page = page;
        // The bar may have changed something meanwhile.
        Macd.send("get_settings", {});
    }
    onLeaving: {
        content.source = "";
        if (Displays.previous)
            Displays.revert();
    }

    FocusScope {
        id: keys

        readonly property Item focused: Window.activeFocusItem

        anchors.fill: parent
        focus: true

        // Nothing else has used them.
        Keys.onDownPressed: root.move(1)
        Keys.onPressed: event => {
            if (event.key === Qt.Key_PageDown)
                root.turn(0.9);
            else if (event.key === Qt.Key_PageUp)
                root.turn(-0.9);
            else
                return;
            event.accepted = true;
        }
        Keys.onUpPressed: root.move(-1)
        onFocusedChanged: root.follow(focused)

        Rectangle {
            id: sidebar

            color: Colors.sidebar
            height: parent.height
            width: 220

            // On a low window they do not all fit.
            Flickable {
                id: list

                anchors.fill: parent
                boundsBehavior: Flickable.StopAtBounds
                clip: true
                contentHeight: names.height + Metrics.space3 * 2
                interactive: contentHeight > height

                Column {
                    id: names

                    spacing: Metrics.space4
                    width: parent.width - Metrics.space2 * 2
                    x: Metrics.space2
                    y: Metrics.space3

                    Repeater {
                        model: root.groups

                        Column {
                            id: group

                            required property var modelData

                            width: names.width

                            Repeater {
                                model: group.modelData

                                ListRow {
                                    required property var modelData

                                    // One stop for all of them; the arrows go through the pages.
                                    Keys.forwardTo: [keys]
                                    activeFocusOnTab: selected || activeFocus
                                    icon: modelData.icon
                                    selected: root.page === modelData.id
                                    text: I18n.tr(`settings.${modelData.id}`)
                                    width: group.width

                                    onClicked: root.page = modelData.id
                                    onSelectedChanged: {
                                        if (selected && root.walking)
                                            forceActiveFocus(Qt.TabFocusReason);
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Rectangle {
                anchors.right: parent.right
                color: Colors.line
                height: parent.height
                width: 1
            }
        }

        Flickable {
            id: scroll

            boundsBehavior: Flickable.StopAtBounds
            clip: true
            contentHeight: content.height + Metrics.space6 * 2

            anchors {
                bottom: parent.bottom
                left: sidebar.right
                right: parent.right
                top: parent.top
            }

            Loader {
                id: content

                source: Qt.resolvedUrl(`${root.page[0].toUpperCase()}${root.page.slice(1)}Page.qml`)
                width: Math.min(600, scroll.width - Metrics.space6 * 2)
                x: Math.round((scroll.width - width) / 2)
                y: Metrics.space6

                Keys.onDownPressed: keys.focused.nextItemInFocusChain(true).forceActiveFocus(Qt.TabFocusReason)
                Keys.onUpPressed: keys.focused.nextItemInFocusChain(false).forceActiveFocus(Qt.BacktabFocusReason)
                onSourceChanged: scroll.contentY = 0
            }
        }

        // How much of the page is in sight.
        Rectangle {
            color: Colors.outline
            height: Math.max(Metrics.row, scroll.height * scroll.visibleArea.heightRatio)
            radius: width / 2
            visible: scroll.contentHeight > scroll.height
            width: 4
            y: (scroll.height - height) * scroll.contentY / Math.max(1, scroll.contentHeight - scroll.height)

            anchors {
                right: parent.right
                rightMargin: Metrics.space1
            }
        }
    }
}
