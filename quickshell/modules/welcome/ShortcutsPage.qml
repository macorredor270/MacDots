pragma ComponentBehavior: Bound
import QtQuick
import qs.modules.settings
import qs.services
import qs.widgets

Page {
    title: I18n.tr("welcome.shortcuts")

    Repeater {
        model: [
            {
                title: "shortcuts.desktop",
                rows: [["Super + D / Alt + Space", "launcher"], ["Super + Return / Ctrl + Alt + T", "terminal"], ["Super + E", "files"], ["Super + ,", "settings"], ["Super + H", "help"], ["Ctrl + Shift + Esc", "tasks"], ["Ctrl + Alt + W", "wallpapers"], ["Super + L", "lock"]]
            },
            {
                title: "shortcuts.tools",
                rows: [["Super + W / B / A", "connections"], ["Super + Esc", "session"], ["Super + Shift + V", "clipboard"], ["Ctrl + Alt + ↑ / ↓", "volume"], ["Super + S / Shift + S", "screenshot"], ["Ctrl + Alt + P", "path"], ["Super + Shift + A / R / C", "capture"], ["Super + N", "notifications"], ["Super + M", "chat"], ["Super + Q / F / V", "windows"], ["Super + 1–0 / Shift + 1–0", "workspaces"]]
            }
        ]

        Group {
            id: group

            required property var modelData

            title: I18n.tr(modelData.title)

            Repeater {
                model: group.modelData.rows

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
