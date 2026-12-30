pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Io
import qs.services

// Tells about the messages that are not on screen: one notification per conversation.
Scope {
    id: root

    property var current: ({})
    readonly property var viewing: Chat.viewing

    function tell(message: var): void {
        const conversation = Chat.conversationOf(message);
        if (Chat.muted(Chat.all) || Chat.muted(conversation) || Chat.viewing === conversation)
            return;
        const old = current[conversation];
        const nick = (Chat.people[message.from]?.nick ?? "anon").replace(/[\x00-\x1f\x7f]/g, "");
        const command = ["notify-send", "--app-name=MacDots Chat", `--icon=${Quickshell.shellPath("assets/icons/chat.svg")}`, "--print-id"];
        if (old?.number)
            command.push(`--replace-id=${old.number}`);
        for (const [action, text] of [["default", "chat.show"], ["open", "chat.show"], ["hour", "chat.mute.hour"], ["always", "chat.mute"]])
            command.push(`--action=${action}=${I18n.tr(text)}`);
        // From someone else: nothing in it can be read as markup.
        // It is left in the history of notifications, which is not encrypted.
        const text = conversation && Chat.info.protected ? I18n.tr("chat.direct.new") : Chat.preview(message);
        const body = text.replace(/[\x00-\x1f\x7f]/g, " ").replace(/</g, "‹").replace(/>/g, "›");
        command.push("--", conversation ? nick : `${nick} (general)`, body);
        old?.stop();
        current[conversation] = waiting.createObject(root, {
            conversation,
            command,
            running: true
        });
    }

    onViewingChanged: {
        const number = viewing === null ? 0 : current[viewing]?.number ?? 0;
        if (number)
            Notifications.dismiss(number);
    }

    Connections {
        function onArrived(message: var): void {
            root.tell(message);
        }

        target: Chat
    }

    Component {
        id: waiting

        // Lives as long as its notification.
        Process {
            id: process

            required property string conversation
            property int number

            // Without a chance to close the notification, which the next one replaces.
            function stop(): void {
                signal(9);
            }

            stdout: SplitParser {
                onRead: line => {
                    if (/^\d+$/.test(line))
                        process.number = Number(line);
                    else if (line === "hour" || line === "always")
                        Chat.mute(process.conversation, line === "hour" ? 3600 : 0);
                    else if (line)
                        Windows.showChat(process.conversation);
                }
            }

            onExited: {
                if (root.current[conversation] === process)
                    delete root.current[conversation];
                process.destroy();
            }
        }
    }
}
