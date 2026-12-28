import QtQuick
import qs.services
import qs.widgets

SettingRow {
    id: root

    required property string key

    // Only the settings whose name is not enough have one.
    about: I18n.tr(`settings.${key}.about`) === `settings.${key}.about` ? "" : I18n.tr(`settings.${key}.about`)
    title: I18n.tr(`settings.${key}`)

    Switch {
        checked: Macd.settings[root.key] ?? false
        label: root.title

        onToggled: checked => Macd.set(root.key, checked)
    }
}
