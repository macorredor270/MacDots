import QtQuick
import qs.services

Page {
    about: I18n.tr("settings.bar.about")
    title: I18n.tr("settings.bar")

    Group {
        title: I18n.tr("settings.modules")

        ToggleRow {
            key: "showMediaChip"
        }

        ToggleRow {
            key: "showCpu"
        }

        ToggleRow {
            key: "showTemp"
        }

        ToggleRow {
            key: "showMem"
        }

        ToggleRow {
            key: "showNet"
        }

        ToggleRow {
            key: "clock24h"
        }
    }

    Group {
        title: I18n.tr("settings.legibility")

        ToggleRow {
            key: "highOpacity"
        }

        ToggleRow {
            key: "reducedMotion"
        }

        ToggleRow {
            key: "osdEnabled"
        }
    }
}
