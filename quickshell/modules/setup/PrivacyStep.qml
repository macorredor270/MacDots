import QtQuick
import qs.services
import qs.widgets

Step {
    about: I18n.tr("setup.privacy.about")
    title: I18n.tr("setup.privacy")

    Group {
        ChoiceRow {
            choices: ["titulo", "todo", "numero", "nada"].map(value => ({
                        value,
                        text: `lock.notifs.${value}`
                    }))
            key: "lockNotifs"
        }
    }

    Group {
        title: I18n.tr("settings.idle")

        SliderRow {
            format: value => value ? `${value} min` : I18n.tr("settings.never")
            key: "idleLockMin"
            step: 5
            to: 120
        }

        SliderRow {
            format: value => value ? `${value} min` : I18n.tr("settings.never")
            key: "idleOffMin"
            step: 5
            to: 120
        }
    }
}
