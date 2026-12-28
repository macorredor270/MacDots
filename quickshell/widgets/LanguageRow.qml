import QtQuick
import qs.services

SettingRow {
    id: root

    // For whoever does not understand the one it is in.
    about: Macd.language === "en" ? "" : "Language"
    title: I18n.tr("settings.language")

    Select {
        label: root.title
        options: I18n.languages.map(({
                id,
                name
            }) => ({
                    value: id,
                    text: name
                }))
        value: Macd.language

        onPicked: language => Macd.send("set_language", {
                language
            })
    }
}
