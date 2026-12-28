import qs.services
import qs.widgets

Page {
    title: I18n.tr("settings.input")

    Group {
        KeyboardRow {}

        SliderRow {
            format: value => value.toFixed(2)
            from: -1
            key: "mouseSens"
            step: 0.05
            to: 1
        }

        ToggleRow {
            key: "naturalScroll"
        }
    }
}
