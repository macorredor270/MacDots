import QtQuick
import qs.services
import qs.widgets

Page {
    resets: ["terminalColors", "terminalOpacity", "terminalFontSize", "terminalGreeting"]
    title: I18n.tr("settings.terminal")

    Group {
        title: I18n.tr("settings.terminal.look")

        ToggleRow {
            key: "terminalColors"
        }

        SliderRow {
            format: value => `${Math.round(value * 100)} %`
            from: 0.3
            key: "terminalOpacity"
            step: 0.05
            to: 1
        }

        SliderRow {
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
    }
}
