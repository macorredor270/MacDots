pragma ComponentBehavior: Bound
import QtQuick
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
    property string initialPage: ""
    property string page: pages.includes(initialPage) ? initialPage : pages.includes(Quickshell.env("MACDOTS_PAGE")) ? Quickshell.env("MACDOTS_PAGE") : pages[0]

    // The row of the page on show, and which way it was reached.
    property Item marked
    property int place: pages.indexOf(page)
    property int way: 1
    property int last: Math.max(0, pages.indexOf(page))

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
            view.contentY = Math.min(Math.max(0, view.contentHeight - view.height), top + item.height + margin - view.height);
    }

    function turn(pages: real): void {
        scroll.contentY = Math.max(0, Math.min(Math.max(0, scroll.contentHeight - scroll.height), scroll.contentY + pages * scroll.height));
    }

    appId: "dev.macorredor.MacDots.Settings"
    preferred: Qt.size(920, 640)
    title: I18n.tr("settings.title")

    onPlaceChanged: {
        way = place < last ? -1 : 1;
        last = place;
    }
    onAsked: page => {
        if (pages.includes(page))
            root.page = page;
    }
    onLeaving: {
        if (!hosted)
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

                Highlight {
                    across: names.width
                    extent: root.marked?.height ?? 0
                    place: names.y + (root.marked?.parent.y ?? 0) + (root.marked?.y ?? 0)
                    shift: names.x
                    vertical: true
                    visible: root.marked !== null
                }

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
                                    backdrop: false
                                    icon: modelData.icon
                                    selected: root.page === modelData.id
                                    text: I18n.tr(`settings.${modelData.id}`)
                                    width: group.width

                                    onClicked: root.page = modelData.id
                                    Component.onCompleted: {
                                        if (selected)
                                            root.marked = this;
                                    }
                                    onSelectedChanged: {
                                        if (selected)
                                            root.marked = this;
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

            Stage {
                id: content

                asynchronous: true
                way: root.way
                source: Qt.resolvedUrl(`${root.page[0].toUpperCase()}${root.page.slice(1)}Page.qml`)
                width: Math.min(600, scroll.width - Metrics.space6 * 2)
                x: Math.round((scroll.width - width) / 2)
                y: Metrics.space6

                Keys.onDownPressed: keys.focused?.nextItemInFocusChain(true)?.forceActiveFocus(Qt.TabFocusReason)
                Keys.onUpPressed: keys.focused?.nextItemInFocusChain(false)?.forceActiveFocus(Qt.BacktabFocusReason)
                onSourceChanged: scroll.contentY = 0
            }
        }

        ScrollMark {
            view: scroll
        }
    }
}
