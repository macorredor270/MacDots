import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

Page {
    id: root

    readonly property var mitigations: Admin.state?.layers?.mitigations

    about: I18n.tr("settings.security.about")
    title: I18n.tr("settings.security")

    Component.onCompleted: Admin.refresh()

    Group {
        title: I18n.tr("security.access")

        LayerRow {
            name: "firewall"
        }

        LayerRow {
            name: "ssh"
        }
    }

    Group {
        title: I18n.tr("security.system")

        LayerRow {
            name: "kernel"
        }

        LayerRow {
            name: "keyring"
        }

        LayerRow {
            name: "mitigations"
        }

        Label {
            Layout.fillWidth: true
            color: Colors.warning
            Layout.topMargin: Metrics.space1
            text: I18n.tr("security.mitigations.cost")
            visible: root.mitigations === true
            wrapMode: Text.Wrap
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            Layout.topMargin: Metrics.space1
            text: I18n.tr("security.mitigations.restart")
            visible: typeof root.mitigations === "boolean" && root.mitigations !== (Admin.state?.mitigations_now ?? root.mitigations)
            wrapMode: Text.Wrap
        }
    }
}
