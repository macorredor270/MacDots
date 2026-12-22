import QtQuick
import qs.services

Page {
    id: root

    about: I18n.tr("settings.terminal.about")
    resets: ["terminalColors", "terminalOpacity", "terminalFontSize", "terminalGreeting", "terminalAnimation"]
    title: I18n.tr("settings.terminal")

    onReset: Macd.send("reset_settings", {
        keys: root.resets
    })

    Group {
        title: I18n.tr("settings.terminal.look")

        ToggleRow {
            key: "terminalColors"
        }

        SliderRow {
            explained: false
            format: value => `${Math.round(value * 100)} %`
            from: 0.3
            key: "terminalOpacity"
            step: 0.05
            to: 1
        }

        SliderRow {
            explained: false
            format: value => `${value} pt`
            from: 8
            key: "terminalFontSize"
            step: 0.5
            to: 24
        }
    }

    Group {
        title: I18n.tr("settings.terminal.start")

        ToggleRow {
            key: "terminalGreeting"
        }

        ToggleRow {
            key: "terminalAnimation"
            visible: (Macd.settings.terminalGreeting && Macd.settings.terminalColors) ?? false
        }
    }
}
