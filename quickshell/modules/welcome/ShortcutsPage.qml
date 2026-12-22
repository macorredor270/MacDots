pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.modules.settings
import qs.services
import qs.theme
import qs.widgets

Page {
    id: root

    readonly property var groups: [
        {
            title: "shortcuts.desktop",
            rows: [["Super + D / Alt + Space", "launcher"], ["Super + Return / Ctrl + Alt + T", "terminal"], ["Super + E", "files"], ["Super + ,", "settings"], ["Super + H", "help"], ["Ctrl + Shift + Esc", "tasks"], ["Ctrl + Alt + W", "wallpapers"], ["Super + L", "lock"]]
        },
        {
            title: "shortcuts.tools",
            rows: [["Super + W / B / A", "connections"], ["Super + Esc", "session"], ["Super + Shift + V", "clipboard"], ["Ctrl + Alt + ↑ / ↓", "volume"], ["Super + S / Shift + S", "screenshot"], ["Ctrl + Alt + P", "path"], ["Super + Shift + A / R / C", "capture"], ["Super + N", "notifications"], ["Super + M", "chat"], ["Super + Q / F / V", "windows"], ["Super + 1–0 / Shift + 1–0", "workspaces"]]
        }
    ]

    function matching(rows: var): var {
        const wanted = search.text.trim().toLowerCase();
        return rows.filter(row => `${row[0]} ${I18n.tr(`shortcuts.${row[1]}`)}`.toLowerCase().includes(wanted));
    }

    title: I18n.tr("welcome.shortcuts")

    Field {
        id: search

        Layout.fillWidth: true
        placeholder: I18n.tr("shortcuts.search")

        onCancelled: text = ""
    }

    Label {
        color: Colors.textMuted
        text: I18n.tr("shortcuts.none")
        visible: root.groups.every(group => root.matching(group.rows).length === 0)
    }

    Repeater {
        model: root.groups

        Group {
            id: group

            required property var modelData
            readonly property var rows: root.matching(modelData.rows)

            title: I18n.tr(modelData.title)
            visible: rows.length > 0

            Repeater {
                model: group.rows

                SettingRow {
                    id: row

                    required property var modelData

                    title: I18n.tr(`shortcuts.${modelData[1]}`)

                    Keycap {
                        text: row.modelData[0]
                    }
                }
            }
        }
    }
}
