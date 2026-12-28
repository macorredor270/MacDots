pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// On the right: who is here, or the profile of one of them.
ColumnLayout {
    id: root

    readonly property string uid: Chat.panel?.uid ?? ""
    readonly property var person: Chat.people[uid]
    readonly property bool mine: uid !== "" && uid === Chat.me
    readonly property bool blocked: Chat.info.blocked.includes(uid)

    spacing: Metrics.space3

    IconButton {
        Layout.alignment: Qt.AlignRight
        icon: "close"
        label: I18n.tr("common.close")

        onClicked: Chat.panel = null
    }

    Label {
        color: Colors.textMuted
        font.pixelSize: Typography.small
        text: I18n.tr("chat.online", Chat.info.online.length)
        visible: root.uid === ""
    }

    ListView {
        id: members

        Layout.fillHeight: true
        Layout.fillWidth: true
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        spacing: 2
        visible: root.uid === ""

        delegate: PersonRow {
            required property string modelData

            uid: modelData
            width: members.width

            onClicked: Chat.panel = {
                uid
            }
        }
        model: ScriptModel {
            values: Chat.info.online
        }
    }

    ChatAvatar {
        Layout.alignment: Qt.AlignHCenter
        size: 88
        uid: root.uid
        visible: root.uid !== ""
    }

    ColumnLayout {
        spacing: 2
        visible: root.uid !== ""

        Label {
            Layout.fillWidth: true
            font.pixelSize: Typography.title
            font.weight: Font.DemiBold
            horizontalAlignment: Text.AlignHCenter
            text: Chat.name(root.uid)
        }

        Label {
            readonly property bool online: Chat.info.online.includes(root.uid)

            Layout.fillWidth: true
            color: online ? Colors.positive : Colors.textMuted
            font.pixelSize: Typography.small
            horizontalAlignment: Text.AlignHCenter
            text: I18n.tr(online ? "chat.here" : "chat.away")
        }
    }

    Loader {
        Layout.fillWidth: true
        active: root.mine
        sourceComponent: ColumnLayout {
            spacing: Metrics.space3

            ProfileFields {}

            RowLayout {
                Label {
                    Layout.fillWidth: true
                    text: I18n.tr("chat.notify")
                    wrapMode: Text.Wrap
                }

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

            TextButton {
                Layout.fillWidth: true
                text: I18n.tr("chat.protect.title")
                visible: !protection.visible

                onClicked: protection.visible = true
            }

            ChatPassword {
                id: protection

                visible: false
            }
        }
        visible: active
    }

    ColumnLayout {
        spacing: Metrics.space2
        visible: root.uid !== "" && !root.mine

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            horizontalAlignment: Text.AlignHCenter
            text: root.person?.phrase ?? ""
            visible: text !== ""
            wrapMode: Text.Wrap
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            horizontalAlignment: Text.AlignHCenter
            text: I18n.tr("chat.key", root.person?.key.slice(-8) ?? "")
            visible: !!root.person?.key
        }

        TextButton {
            Layout.fillWidth: true
            enabled: Chat.info.encryption
            primary: true
            text: I18n.tr("chat.message")

            onClicked: {
                Chat.open(root.uid);
                Chat.panel = null;
            }
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: I18n.tr("chat.notice.no_age")
            visible: !Chat.info.encryption
            wrapMode: Text.Wrap
        }

        TextButton {
            Layout.fillWidth: true
            text: I18n.tr(root.blocked ? "chat.unblock" : "chat.block")

            onClicked: Chat.block(root.uid, !root.blocked)
        }
    }

    Item {
        Layout.fillHeight: true
        visible: root.uid !== ""
    }
}
