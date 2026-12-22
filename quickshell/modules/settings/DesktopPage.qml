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

        LanguageGrid {}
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
