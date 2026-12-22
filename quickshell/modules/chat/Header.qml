import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

RowLayout {
    id: root

    required property bool fullscreen
    readonly property string conversation: Chat.conversation
    // Said again when the list changes; one that expires is noticed on the next change.
    readonly property bool muted: Chat.info.mutes[conversation] !== undefined && Chat.muted(conversation)

    signal fullscreenToggled

    function detail(): string {
        if (!Chat.connected)
            return I18n.tr(`chat.status.${Chat.info.status}`);
        if (!conversation)
            return I18n.tr("chat.count", Chat.info.online.length);
        if (Chat.writers(conversation).length)
            return I18n.tr("chat.typing");
        return `${I18n.tr(Chat.info.online.includes(conversation) ? "chat.here" : "chat.away")} · ${I18n.tr("chat.encrypted")}`;
    }

    spacing: Metrics.space2

    ChatAvatar {
        size: 32
        uid: root.conversation
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: 1

        Label {
            Layout.fillWidth: true
            font.weight: Font.DemiBold
            text: Chat.name(root.conversation)
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            font.weight: Font.Normal
            text: root.detail()
        }
    }

    IconButton {
        icon: root.muted ? "bell-off" : "bell"
        label: I18n.tr(root.muted ? "chat.unmute" : "chat.mute.this")

        onClicked: Chat.mute(root.conversation, root.muted ? null : 0)
    }

    IconButton {
        active: Chat.panel !== null
        icon: "panel"
        label: I18n.tr("chat.info")

        onClicked: Chat.panel = Chat.panel ? null : {
            uid: root.conversation
        }
    }

    IconButton {
        active: root.fullscreen
        icon: "expand"
        label: I18n.tr("chat.fullscreen")

        onClicked: root.fullscreenToggled()
    }
}
