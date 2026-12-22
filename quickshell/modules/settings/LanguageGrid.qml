pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

GridLayout {
    id: languages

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

    Layout.fillWidth: true
    columnSpacing: Metrics.space2
    columns: 4
    rowSpacing: Metrics.space2
    uniformCellWidths: true

    Repeater {
        model: Object.keys(languages.names)

        TextButton {
            required property string modelData

            Layout.fillWidth: true
            primary: Macd.language === modelData
            text: languages.names[modelData]

            onClicked: Macd.send("set_language", {
                language: modelData
            })
        }
    }
}
