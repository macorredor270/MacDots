pragma Singleton
import QtQuick
import Quickshell

// The community. The channel is the conversation "", the others are the `uid` of a person.
Singleton {
    id: root

    readonly property string all: "*"
    readonly property int maxText: 2000
    // Seconds after which the server no longer accepts changes.
    readonly property int editable: 7200

    property bool shown
    // Its window has the keyboard.
    property bool active
    property string conversation
    property var editing: null
    // `{ uid }` of the side panel; "" is the list of members.
    property var panel: null
    readonly property var viewing: shown && active ? conversation : null

    property var info: ({
            status: "off",
            me: null,
            people: [],
            online: [],
            blocked: [],
            announcement: null,
            outdated: false,
            unread: {},
            mutes: {},
            encryption: false,
            protected: false
        })
    property var messages: []
    // `{ uid: { to, until } }`
    property var typing: ({})
    // Seconds that a new account still has to wait.
    property int wait
    property string notice
    property bool failed
    property int sending
    // Number of the message whose file is on its way.
    property int downloading
    property bool opening
    // Working out the key from the password takes a moment.
    property bool unlocking

    readonly property bool enabled: Macd.settings.community ?? false
    readonly property bool connected: info.status === "connected"
    readonly property string me: info.me ?? ""
    readonly property var people: {
        const map = Object.create(null);
        for (const person of info.people ?? [])
            map[person.uid] = person;
        return map;
    }
    readonly property int unread: Object.values(info.unread ?? {}).reduce((sum, count) => sum + count, 0)
    readonly property bool broken: info.status === "down"
    // Last message of each conversation, newest first.
    readonly property var latest: {
        if (!shown)
            return [];
        const found = {
            "": null
        };
        for (const message of messages)
            found[conversationOf(message)] = message;
        if (!(conversation in found))
            found[conversation] = null;
        return Object.entries(found).map(([uid, message]) => ({
                    uid,
                    message
                })).sort((a, b) => (a.uid ? 1 : 0) - (b.uid ? 1 : 0) || (b.message?.time ?? Infinity) - (a.message?.time ?? Infinity));
    }

    signal arrived(message: var)
    signal unsent(conversation: string, text: string)
    signal nothingToPaste

    function conversationOf(message: var): string {
        return message.to === "" ? "" : message.from === me ? message.to : message.from;
    }

    function nick(uid: string): string {
        return uid ? people[uid]?.nick ?? "anon" : "general";
    }

    // Two people can have the same name.
    function tag(uid: string): string {
        return uid ? `#${uid.slice(0, 4)}` : "";
    }

    function name(uid: string): string {
        return nick(uid) + tag(uid);
    }

    function picture(uid: string): string {
        return people[uid]?.avatar ?? "";
    }

    function time(seconds: real): string {
        return Qt.formatTime(new Date(seconds * 1000), (Macd.settings.clock24h ?? true) ? "HH:mm" : "h:mm AP");
    }

    function preview(message: var): string {
        if (message.unreadable)
            return I18n.tr("chat.unreadable");
        if (message.file)
            return message.file.name;
        const symbols = {
            lt: "<",
            gt: ">",
            quot: "\"",
            nbsp: " ",
            amp: "&"
        };
        const text = (message.blocks ?? []).map(block => (block.html ?? block.rows?.[0]?.join(" ") ?? "").replace(/<br>/g, " ").replace(/<[^>]*>/g, "").replace(/&(\w+);/g, (match, name) => Object.hasOwn(symbols, name) ? symbols[name] : match) || (block.text ?? "")).join(" ");
        return text.replace(/\s+/g, " ").trim();
    }

    function muted(conversation: string): bool {
        const until = info.mutes[conversation];
        return until === 0 || until > Date.now() / 1000;
    }

    // `seconds`: 0 is for ever and null takes it off.
    function mute(conversation: string, seconds: var): void {
        const until = seconds ? Math.floor(Date.now() / 1000) + seconds : seconds;
        Macd.send("mute_chat", {
            conversation,
            until
        });
    }

    function open(uid: string): void {
        editing = null;
        conversation = uid;
        shown = true;
    }

    function close(): void {
        shown = false;
        active = false;
        editing = null;
        panel = null;
    }

    function send(text: string): void {
        if (editing)
            Macd.send("edit_chat", {
                number: editing.number,
                text
            });
        else
            Macd.send("send_chat", {
                to: conversation,
                text
            });
        sent.push({
            conversation,
            text
        });
        editing = null;
    }

    function sendFile(path: string): void {
        sending++;
        Macd.send("send_chat_file", {
            to: conversation,
            path
        });
    }

    function paste(): void {
        sending++;
        Macd.send("paste_chat", {
            to: conversation
        });
    }

    function unlock(password: string): void {
        unlocking = true;
        Macd.send("unlock_chat", {
            password
        });
    }

    // Without a new password it is no longer encrypted.
    function protect(current: string, password: string): void {
        unlocking = true;
        Macd.send("protect_chat", {
            current,
            password
        });
    }

    function tellTyping(): void {
        if (!connected || telling.running)
            return;
        telling.start();
        Macd.send("typing_chat", {
            to: conversation
        });
    }

    function canEdit(message: var): bool {
        return message.from === me && !message.file && !message.unreadable && Date.now() / 1000 - message.time < editable;
    }

    // One at a time: the answer does not say which one it is.
    function download(message: var, open: bool): void {
        if (downloading)
            return;
        downloading = message.number;
        // Only what the server has checked, and never by a name that runs.
        opening = open && canOpen(message);
        Macd.send("download_chat", {
            number: message.number
        });
    }

    function canOpen(message: var): bool {
        return Boolean(message?.file) && message.to === "" && Boolean(message.file.image) && /\.(png|jpe?g|webp|gif)$/i.test(message.file.name ?? "");
    }

    function block(uid: string, on: bool): void {
        Macd.send("block_chat", {
            uid,
            on
        });
    }

    function report(number: int): void {
        Macd.send("report_chat", {
            number
        });
    }

    function tell(text: string, bad: bool): void {
        notice = text;
        failed = bad;
        forget.restart();
    }

    function finished(event: var): void {
        if (event.action === "file" || event.action === "paste")
            sending = Math.max(0, sending - 1);
        if (event.action === "download") {
            const shouldOpen = opening;
            downloading = 0;
            opening = false;
            if (event.ok && shouldOpen && event.path)
                Quickshell.execDetached(["xdg-open", event.path]);
            else if (event.ok && event.path)
                tell(I18n.tr("chat.saved", event.path), false);
        }
        if (event.action === "unlock" || event.action === "protect")
            unlocking = false;
        // The daemon answers them in the order they were sent.
        const text = event.action === "send" || event.action === "edit" ? sent.shift() : null;
        if (event.ok) {
            if (event.action === "report")
                tell(I18n.tr("chat.reported"), false);
            else if (event.action === "protect")
                tell(I18n.tr("chat.protect.done"), false);
            else if (event.action === "unlock")
                notice = "";
            return;
        }
        if (event.notice)
            tell(I18n.tr(`chat.notice.${event.notice.text}`, ...(event.notice.values ?? [])), true);
        if (text)
            unsent(text.conversation, text.text);
        else if (event.action === "paste" && !event.notice)
            nothingToPaste();
    }

    function receive(event: var): void {
        switch (event.type) {
        case "chat":
            info = event;
            wait = event.wait ?? 0;
            break;
        case "chat_messages":
            messages = event.messages;
            break;
        case "chat_message":
            receiveMessage(event.message, event.new);
            break;
        case "chat_removed":
            messages = messages.filter(message => !event.numbers.includes(message.number));
            break;
        case "chat_typing":
            typing = Object.assign({}, typing, {
                [event.uid]: {
                    to: event.to,
                    until: Date.now() + 5000
                }
            });
            break;
        case "chat_done":
            finished(event);
            break;
        }
    }

    function receiveMessage(message: var, isNew: bool): void {
        if (!isNew) {
            messages = messages.map(other => other.number === message.number ? message : other);
            return;
        }
        messages = [...messages, message].slice(-400);
        const others = Object.assign({}, typing);
        delete others[message.from];
        typing = others;
        if (message.from !== me)
            arrived(message);
    }

    // Who writes in a conversation.
    function writers(conversation: string): var {
        return Object.keys(typing).filter(uid => uid !== me && (typing[uid].to === "" ? "" : uid) === conversation);
    }

    // Written and not answered yet.
    property var sent: []

    // The daemon stopped: nothing that was waiting will be answered.
    function lost(): void {
        for (const {
            conversation,
            text
        } of sent.splice(0))
            unsent(conversation, text);
        sending = 0;
        downloading = 0;
        opening = false;
        unlocking = false;
    }

    onViewingChanged: Macd.send("view_chat", {
        conversation: viewing
    })
    onEnabledChanged: {
        if (!enabled) {
            messages = [];
            typing = {};
        }
    }

    Timer {
        id: telling

        interval: 3000
    }

    Timer {
        id: forget

        interval: 6000

        onTriggered: root.notice = ""
    }

    Timer {
        interval: 1000
        repeat: true
        running: root.wait > 0

        onTriggered: root.wait--
    }

    Timer {
        interval: 1000
        repeat: true
        running: Object.keys(root.typing).length > 0

        onTriggered: {
            const now = Date.now();
            let removed = false;
            const next = {};
            for (const uid in root.typing) {
                if (root.typing[uid].until <= now)
                    removed = true;
                else
                    next[uid] = root.typing[uid];
            }
            if (removed)
                root.typing = next;
        }
    }
}
