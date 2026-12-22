import QtQuick
import qs.services
import qs.theme
import qs.widgets

Row {
    id: root

    required property LockState session

    spacing: Metrics.space2

    Label {
        anchors.verticalCenter: parent.verticalCenter
        color: root.session.failedAction ? Colors.critical : Colors.text
        text: {
            if (root.session.failedAction)
                return I18n.tr(`lock.${root.session.failedAction}.failed`);
            return root.session.asking ? I18n.tr(`lock.${root.session.asking}.ask`) : "";
        }
    }

    Row {
        spacing: Metrics.space2
        visible: root.session.asking !== ""

        TextButton {
            primary: true
            text: I18n.tr("common.yes")

            onClicked: root.session.confirm()
        }

        TextButton {
            text: I18n.tr("common.no")

            onClicked: root.session.asking = ""
        }
    }

    Repeater {
        model: root.session.asking ? [] : ["suspend", "reboot", "poweroff"]

        IconButton {
            required property string modelData

            icon: ({
                    suspend: "moon",
                    reboot: "refresh",
                    poweroff: "power"
                })[modelData]
            implicitHeight: 32
            label: I18n.tr(modelData === "poweroff" ? "session.off" : `session.${modelData}`)

            onClicked: root.session.ask(modelData)
        }
    }
}
