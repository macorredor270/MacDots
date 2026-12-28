import QtQuick
import qs.services
import qs.widgets

Page {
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
    }

    Group {
        title: I18n.tr("settings.time")

        ToggleRow {
            key: "clock24h"
        }
    }

    Group {
        title: I18n.tr("notifications.title")

        ToggleRow {
            key: "dnd"
        }

        ToggleRow {
            key: "osdEnabled"
        }
    }
}
