import QtQuick
import qs.services
import qs.widgets

Step {
    about: I18n.tr("setup.display.about")
    title: I18n.tr("setup.display")

    Component.onCompleted: Macd.send("get_monitors", {})

    MonitorQuestion {}

    Repeater {
        model: Macd.monitors

        MonitorGroup {}
    }

    Group {
        ToggleRow {
            key: "nightLight"
        }
    }
}
