import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

Page {
    readonly property bool on: Macd.settings.community ?? false

    title: I18n.tr("settings.community")

    Group {
        SettingRow {
            about: I18n.tr("chat.join.about")
            title: I18n.tr("chat.join")

            TextButton {
                text: I18n.tr("chat.show")
                visible: on

                onClicked: Quickshell.execDetached(["mac", "app", "chat"])
            }

            Switch {
                checked: on
                label: I18n.tr("chat.join")

                onToggled: checked => Macd.set("community", checked)
            }
        }
    }

    Group {
        title: I18n.tr("chat.profile")
        visible: on

        FieldRow {
            key: "nick"
            limit: 16
            title: I18n.tr("chat.nick")
        }

        FieldRow {
            key: "frase"
            limit: 80
            title: I18n.tr("chat.phrase")
        }
    }

    Group {
        title: I18n.tr("chat.rules")

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            text: `${I18n.tr("chat.public")} ${I18n.tr("chat.rules.accept")}`
            wrapMode: Text.Wrap
        }
    }
}
