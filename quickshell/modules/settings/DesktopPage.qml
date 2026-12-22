pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

Page {
    about: I18n.tr("settings.desktop.about")
    resets: ["gapsIn", "gapsOut", "rounding", "borderSize", "blur", "blurSize", "blurPasses", "animations", "gameMode"]
    title: I18n.tr("settings.desktop")

    onReset: Macd.send("reset_settings", {
        keys: resets
    })

    Group {
        title: Macd.language === "en" ? "Language" : `${I18n.tr("settings.language")} · Language`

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
    }

    Group {
        title: I18n.tr("settings.windows")

        SliderRow {
            key: "gapsIn"
            to: 20
        }

        SliderRow {
            key: "gapsOut"
            to: 28
        }

        SliderRow {
            key: "rounding"
            to: 20
        }

        SliderRow {
            key: "borderSize"
            to: 4
        }
    }

    Group {
        title: I18n.tr("settings.glass")

        ToggleRow {
            key: "blur"
        }

        SliderRow {
            explained: false
            from: 1
            key: "blurSize"
            to: 16
        }

        SliderRow {
            explained: false
            format: value => value
            from: 1
            key: "blurPasses"
            to: 5
        }

        ToggleRow {
            key: "animations"
        }

        ToggleRow {
            key: "gameMode"
        }
    }
}
