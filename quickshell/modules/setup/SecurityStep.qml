import QtQuick
import qs.widgets
import qs.services

Step {
    about: I18n.tr("settings.security.about")
    title: I18n.tr("settings.security")

    Component.onCompleted: Admin.refresh()

    Group {
        LayerRow {
            name: "firewall"
        }

        LayerRow {
            name: "kernel"
        }

        LayerRow {
            name: "keyring"
        }
    }
}
