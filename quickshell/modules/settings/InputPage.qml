import qs.services

Page {
    title: I18n.tr("settings.input")

    Group {
        title: I18n.tr("settings.kbLayout")

        KeyboardPicker {}
    }

    Group {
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
