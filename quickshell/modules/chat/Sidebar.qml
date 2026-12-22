pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Conversations, and who else is there.
ColumnLayout {
    id: root

    readonly property string wanted: search.text.trim().toLowerCase()
    readonly property var conversations: Chat.latest.filter(entry => matches(entry.uid))
    readonly property var others: {
        const known = Chat.latest.map(entry => entry.uid);
        // Those who are away are only found by their name.
        const people = wanted ? Object.keys(Chat.people) : Chat.info.online;
        return people.filter(uid => uid !== Chat.me && !known.includes(uid) && matches(uid));
    }

    function matches(uid: string): bool {
        return !wanted || Chat.name(uid).toLowerCase().includes(wanted);
    }

    function detail(message: var): string {
        if (!message)
            return I18n.tr("chat.empty");
        const mine = message.from === Chat.me || message.to !== "";
        return mine ? Chat.preview(message) : `${Chat.people[message.from]?.nick ?? "anon"}: ${Chat.preview(message)}`;
    }

    spacing: Metrics.space2

    Field {
        id: search

        Layout.fillWidth: true
        placeholder: I18n.tr("chat.search")

        onCancelled: text = ""
    }

    ListView {
        id: list

        Layout.fillHeight: true
        Layout.fillWidth: true
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        spacing: 2

        delegate: PersonRow {
            required property var modelData

            detail: root.detail(modelData.message)
            selected: Chat.conversation === uid
            time: modelData.message ? Chat.time(modelData.message.time) : ""
            uid: modelData.uid
            unread: Chat.info.unread[uid] ?? 0
            width: list.width

            onClicked: Chat.open(uid)
        }
        footer: Column {
            width: list.width

            Label {
                bottomPadding: Metrics.space1
                color: Colors.textFaint
                font.pixelSize: Typography.caption
                leftPadding: Metrics.space2
                text: I18n.tr("chat.online", root.others.length)
                topPadding: Metrics.space3
                visible: root.others.length > 0
            }

            Repeater {
                model: ScriptModel {
                    values: root.others
                }

                PersonRow {
                    required property string modelData

                    uid: modelData
                    width: list.width

                    onClicked: Chat.panel = {
                        uid
                    }
                }
            }
        }
        model: ScriptModel {
            objectProp: "uid"
            values: root.conversations
        }
    }

    Separator {
        Layout.fillWidth: true
    }

    RowLayout {
        spacing: Metrics.space2
        visible: Chat.me !== ""

        PersonRow {
            Layout.fillWidth: true
            uid: Chat.me

            onClicked: Chat.panel = {
                uid
            }
        }
    }
}
