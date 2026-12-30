pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.services
import qs.theme
import qs.widgets

// What an application in the background offers, drawn like the rest of the shell.
Column {
    id: root

    readonly property var item: Popovers.trayItem
    // Openers of the submenus above and on show. They all stay open: closing a menu deletes its entries, submenus included.
    property var path: []
    // Its window, if it has one: matched by the names it gives itself.
    readonly property Toplevel window: {
        const names = [item?.id, item?.title, item?.tooltipTitle].map(name => (name ?? "").toLowerCase()).filter(name => name.length > 2);
        return ToplevelManager.toplevels.values.find(toplevel => {
            const app = (toplevel.appId ?? "").toLowerCase();
            return app.length > 2 && names.some(name => name.includes(app) || app.includes(name));
        }) ?? null;
    }
    readonly property bool inFront: window?.activated ?? false

    spacing: 2
    width: 240

    onItemChanged: {
        path.forEach(submenu => submenu.destroy());
        path = [];
    }

    QsMenuOpener {
        id: top

        menu: root.item?.menu ?? null
    }

    Component {
        id: submenu

        QsMenuOpener {}
    }

    Label {
        bottomPadding: Metrics.space2
        font.weight: Font.DemiBold
        text: root.item?.tooltipTitle || root.item?.title || root.item?.id || ""
        width: parent.width
    }

    ListRow {
        focus: true
        markable: false
        enabled: !root.inFront
        icon: "desktop"
        opacity: enabled ? 1 : 0.5
        text: I18n.tr(root.inFront ? "tray.front" : "common.open")
        visible: root.path.length === 0
        width: parent.width

        onClicked: {
            if (root.window)
                root.window.activate();
            else
                root.item?.activate();
            Popovers.close();
        }
    }

    ListRow {
        id: backRow

        icon: "chevron-left"
        text: I18n.tr("tray.back")
        visible: root.path.length > 0
        width: parent.width

        onClicked: {
            const left = root.path[root.path.length - 1];
            root.path = root.path.slice(0, -1);
            left.destroy();
        }
    }

    Flickable {
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        contentHeight: entriesCol.implicitHeight
        height: Math.min(entriesCol.implicitHeight, Popovers.screen ? Math.round(Popovers.screen.height * 0.65) : 460)
        width: root.width

        Column {
            id: entriesCol

            spacing: 2
            width: root.width

            Repeater {
                model: (root.path[root.path.length - 1] ?? top).children

                Item {
                    id: entry

                    required property QsMenuEntry modelData

                    height: modelData?.isSeparator ? Metrics.space2 + 1 : row.implicitHeight
                    width: root.width

                    Separator {
                        anchors.verticalCenter: parent.verticalCenter
                        visible: entry.modelData?.isSeparator ?? false
                        width: parent.width
                    }

                    ListRow {
                        id: row

                        markable: false
                        enabled: entry.modelData?.enabled ?? false
                        marked: entry.modelData?.checkState === Qt.Checked
                        opacity: enabled ? 1 : 0.5
                        text: (entry.modelData?.text ?? "").replace(/_(.)/g, "$1")
                        trailingIcons: entry.modelData?.hasChildren ? ["chevron-right"] : []
                        visible: !(entry.modelData?.isSeparator ?? true)
                        width: parent.width

                        onClicked: {
                            if (!entry.modelData)
                                return;
                            if (entry.modelData.hasChildren) {
                                root.path = [...root.path, submenu.createObject(root, {
                                        menu: entry.modelData
                                    })];
                                backRow.forceActiveFocus();
                            } else {
                                entry.modelData.triggered();
                                Popovers.close();
                            }
                        }
                    }
                }
            }
        }
    }
}
