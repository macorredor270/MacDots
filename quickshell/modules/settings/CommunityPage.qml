import QtQuick
import QtQuick.Layouts
import qs.modules.chat
import qs.services
import qs.theme
import qs.widgets

Page {
    about: I18n.tr("settings.community.about")
    title: I18n.tr("settings.community")

    ServiceBanner {
        Layout.fillWidth: true
    }

    Group {
        title: I18n.tr("chat.title")

        SettingRow {
            about: I18n.tr("chat.join.about")
            title: I18n.tr("chat.join")

            Switch {
                checked: Chat.enabled
                label: I18n.tr("chat.join")

                onToggled: checked => Macd.set("community", checked)
            }
        }

        SettingRow {
            about: I18n.tr("chat.notify.about")
            title: I18n.tr("chat.notify")
            visible: Chat.enabled

            Switch {
                checked: !Chat.muted(Chat.all)
                label: I18n.tr("chat.notify")

                onToggled: checked => {
                    if (!checked) {
                        Chat.mute(Chat.all, 0);
                        return;
                    }
                    // Also those of a single conversation.
                    for (const conversation of Object.keys(Chat.info.mutes))
                        Chat.mute(conversation, null);
                }
            }
        }

        SettingRow {
            title: I18n.tr(Chat.connected ? "chat.people" : `chat.status.${Chat.info.status}`)
            visible: Chat.enabled

            Label {
                color: Colors.textMuted
                text: Chat.info.online.length
                visible: Chat.connected
            }

            TextButton {
                primary: true
                text: I18n.tr("chat.show")

                onClicked: Windows.show("chat")
            }
        }
    }

    Group {
        title: I18n.tr("chat.protect.title")
        visible: Chat.enabled

        ChatPassword {
            Layout.fillWidth: true
        }
    }

    Group {
        title: I18n.tr("chat.rules")

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: `${I18n.tr("chat.public")}\n${I18n.tr("chat.rules.accept")}`
            wrapMode: Text.Wrap
        }
    }

    Group {
        title: I18n.tr("chat.profile")
        visible: Chat.enabled

        ProfileFields {
            Layout.fillWidth: true
        }
    }
}
