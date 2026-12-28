import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

Step {
    id: root

    readonly property bool chatting: Macd.settings.community ?? false

    about: I18n.tr("setup.profile.about")
    title: I18n.tr("setup.profile")

    ColumnLayout {
        Layout.alignment: Qt.AlignHCenter
        Layout.fillWidth: false
        spacing: Metrics.space3

        Avatar {
            Layout.alignment: Qt.AlignHCenter
            name: Quickshell.env("USER") ?? ""
            size: 120
            source: Macd.face
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            font.pixelSize: Typography.page
            font.weight: Font.DemiBold
            text: Quickshell.env("USER") ?? ""
        }

        TextButton {
            Layout.alignment: Qt.AlignHCenter
            text: I18n.tr(Macd.face ? "lock.face.change" : "lock.face.choose")

            onClicked: Windows.choosePhoto()
        }
    }

    Group {
        SettingRow {
            about: I18n.tr("chat.join.about")
            title: I18n.tr("chat.join")

            Switch {
                checked: root.chatting
                label: I18n.tr("chat.join")

                onToggled: checked => Macd.set("community", checked)
            }
        }

        FieldRow {
            key: "nick"
            limit: 16
            title: I18n.tr("chat.nick")
            visible: root.chatting
        }

        FieldRow {
            key: "frase"
            limit: 80
            title: I18n.tr("chat.phrase")
            visible: root.chatting
        }

        Label {
            Layout.fillWidth: true
            Layout.topMargin: Metrics.space2
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: `${I18n.tr("chat.public")} ${I18n.tr("chat.rules.accept")}`
            visible: root.chatting
            wrapMode: Text.Wrap
        }
    }
}
