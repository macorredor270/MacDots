import QtQuick
import qs.services
import qs.widgets

Page {
    resets: ["gapsIn", "gapsOut", "rounding", "borderSize", "blur", "blurSize", "blurPasses", "animations", "reducedMotion", "gameMode"]
    title: I18n.tr("settings.desktop")

    Group {
        LanguageRow {}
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
        title: I18n.tr("settings.effects")

        ToggleRow {
            key: "blur"
        }

        SliderRow {
            from: 1
            key: "blurSize"
            to: 16
            visible: Macd.settings.blur ?? false
        }

        SliderRow {
            format: value => value
            from: 1
            key: "blurPasses"
            to: 5
            visible: Macd.settings.blur ?? false
        }

        ToggleRow {
            key: "animations"
        }

        ToggleRow {
            key: "reducedMotion"
        }

        ToggleRow {
            key: "gameMode"
        }
    }
}
