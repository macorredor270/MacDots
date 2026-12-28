import QtQuick
import qs.services

SettingRow {
    id: root

    readonly property var names: ({
            es: "Español",
            en: "English",
            pt: "Português",
            fr: "Français",
            de: "Deutsch",
            it: "Italiano",
            ru: "Русский",
            pl: "Polski",
            tr: "Türkçe",
            zh: "中文",
            ja: "日本語",
            ko: "한국어"
        })

    // For whoever does not understand the one it is in.
    about: Macd.language === "en" ? "" : "Language"
    title: I18n.tr("settings.language")

    Select {
        label: root.title
        options: Object.entries(root.names).map(([value, text]) => ({
                    value,
                    text
                }))
        value: Macd.language

        onPicked: language => Macd.send("set_language", {
                language
            })
    }
}
