pragma ComponentBehavior: Bound
import QtQuick
import qs.modules.settings
import qs.services
import qs.widgets

Page {
    about: I18n.tr("setup.done.about")
    title: I18n.tr("setup.done")

    Group {
        Repeater {
            model: [["Super + D", "setup.done.launcher"], ["Super + ,", "settings.title"], ["Super + H", "welcome.entry"]]

            SettingRow {
                id: row

                required property var modelData

                title: I18n.tr(modelData[1])

                Keycap {
                    text: row.modelData[0]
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
