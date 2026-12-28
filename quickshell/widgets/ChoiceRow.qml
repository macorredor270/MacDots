import QtQuick
import qs.services

// A setting with a few values: `{ value, text }`.
SettingRow {
    id: root

    required property string key
    required property var choices

    title: I18n.tr(`settings.${key}`)

    Select {
        label: root.title
        options: root.choices.map(({
                value,
                text
            }) => ({
                    value,
                    text: I18n.tr(text)
                }))
        value: Macd.settings[root.key]

        onPicked: value => Macd.set(root.key, value)
    }
}
