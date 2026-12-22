pragma ComponentBehavior: Bound
import QtQuick
import qs.modules.settings
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Page {
    id: root

    readonly property var system: Macd.system

    about: I18n.tr("welcome.about.text")
    title: I18n.tr("welcome.title")

    Component.onCompleted: Macd.send("get_system", {})

    Group {
        Repeater {
            model: [
                {
                    window: "settings",
                    title: "settings.title",
                    about: "welcome.settings",
                    keys: "Super + ,"
                },
                {
                    window: "wallpapers",
                    title: "wallpapers.title",
                    about: "welcome.wallpapers",
                    keys: "Ctrl + Alt + W"
                },
                {
                    window: "tasks",
                    title: "tasks.title",
                    about: "welcome.tasks",
                    keys: "Ctrl + Shift + Esc"
                }
            ]

            SettingRow {
                id: entry

                required property var modelData

                about: I18n.tr(modelData.about)
                title: I18n.tr(modelData.title)

                Keycap {
                    text: entry.modelData.keys
                }

                TextButton {
                    text: I18n.tr("common.open")

                    onClicked: Windows.show(entry.modelData.window)
                }
            }
        }
    }

    Group {
        title: I18n.tr("welcome.system")
        visible: root.system !== null

        Repeater {
            model: root.system ? [["welcome.system.os", root.system.os], ["Kernel", root.system.kernel], ["welcome.system.compositor", root.system.compositor], ["CPU", root.system.processor], ["GPU", root.system.graphics], ["system.memory", Units.size(root.system.memory)]].filter(row => row[1]) : []

            SettingRow {
                id: detail

                required property var modelData

                title: I18n.tr(modelData[0])

                Label {
                    color: Colors.textMuted
                    text: detail.modelData[1]
                }
            }
        }
    }

    Group {
        ToggleRow {
            key: "welcomeOnBoot"
        }
    }
}
