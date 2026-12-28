pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// On the right: who is here, or the profile of one of them.
Item {
    id: root

    readonly property string uid: Chat.panel?.uid ?? ""
    readonly property var person: Chat.people[uid]
    readonly property bool mine: uid !== "" && uid === Chat.me
    readonly property bool blocked: Chat.info.blocked.includes(uid)

    Rectangle {
        color: Colors.line
        height: parent.height
        width: 1
    }

    ListView {
        id: members

        anchors.fill: parent
        anchors.margins: Metrics.space2
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        visible: root.uid === ""

        delegate: PersonRow {
            required property string modelData

            uid: modelData
            width: members.width

            onClicked: Chat.panel = {
                uid
            }
        }
        header: Label {
            color: Colors.textMuted
            font.pixelSize: Typography.small
            height: 32
            leftPadding: Metrics.space2
            text: I18n.tr("chat.count", Chat.info.online.length)
        }
        model: ScriptModel {
            values: Chat.info.online
        }
    }

    Flickable {
        anchors.fill: parent
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        contentHeight: profile.height + Metrics.space4 * 2
        visible: root.uid !== ""

        ColumnLayout {
            id: profile

            spacing: Metrics.space4
            width: parent.width - Metrics.space4 * 2
            x: Metrics.space4
            y: Metrics.space4

            ChatAvatar {
                size: 64
                uid: root.uid
            }

            ColumnLayout {
                spacing: Metrics.space1

                Label {
                    Layout.fillWidth: true
                    font.pixelSize: Typography.title
                    font.weight: Font.DemiBold
                    text: Chat.name(root.uid)
                }

                Label {
                    color: Colors.textMuted
                    text: I18n.tr(Chat.info.online.includes(root.uid) ? "chat.here" : "chat.away")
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

            Label {
                Layout.fillWidth: true
                text: root.person?.phrase ?? ""
                visible: !root.mine && text !== ""
                wrapMode: Text.Wrap
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                text: I18n.tr(Chat.info.encryption ? "chat.encrypted" : "chat.notice.no_age")
                visible: !root.mine
                wrapMode: Text.Wrap
            }

            // To compare it with the one the other person sees.
            Label {
                color: Colors.textMuted
                text: I18n.tr("chat.key", root.person?.key.slice(-8) ?? "")
                visible: !root.mine && !!root.person?.key
            }

            ColumnLayout {
                spacing: Metrics.space2
                visible: !root.mine

                TextButton {
                    Layout.fillWidth: true
                    enabled: Chat.info.encryption
                    text: I18n.tr("chat.message")
                    visible: Chat.conversation !== root.uid

                    onClicked: {
                        Chat.open(root.uid);
                        Chat.panel = null;
                    }
                }

                TextButton {
                    Layout.fillWidth: true
                    text: I18n.tr(root.blocked ? "chat.unblock" : "chat.block")

                    onClicked: Chat.block(root.uid, !root.blocked)
                }
            }
        }
    }
}
