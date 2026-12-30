pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Conversations, and who else is there.
Rectangle {
    id: root

    required property string wanted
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

    function focusFirst(): void {
        (list.itemAtIndex(0) ?? footer?.children.find(row => row.visible && row.activeFocusOnTab))?.forceActiveFocus(Qt.TabFocusReason);
    }

    property Item footer: null

    color: Colors.sidebar

    ListView {
        id: list

        property Item chosen: null

        anchors.bottom: line.top
        anchors.left: parent.left
        anchors.margins: Metrics.space2
        anchors.right: parent.right
        anchors.top: parent.top
        boundsBehavior: Flickable.StopAtBounds
        clip: true

        displaced: Transition {
            Glide {
                property: "y"
            }
        }

        Highlight {
            across: list.width
            extent: list.chosen?.height ?? 0
            parent: list.contentItem
            place: list.chosen?.y ?? 0
            radius: Metrics.radiusMenu
            vertical: true
            visible: list.chosen?.selected ?? false
            z: -1
        }

        delegate: PersonRow {
            required property var modelData

            backdrop: false
            detail: root.detail(modelData.message)
            selected: Chat.conversation === uid
            time: modelData.message ? Chat.time(modelData.message.time) : ""
            uid: modelData.uid
            unread: Chat.info.unread[uid] ?? 0
            width: list.width

            Component.onCompleted: {
                if (selected)
                    list.chosen = this;
            }
            onClicked: Chat.open(uid)
            onSelectedChanged: {
                if (selected)
                    list.chosen = this;
            }
        }
        footer: Column {
            width: list.width

            Component.onCompleted: root.footer = this

            Label {
                bottomPadding: Metrics.space1
                color: Colors.textMuted
                font.pixelSize: Typography.small
                leftPadding: Metrics.space2
                text: root.wanted ? I18n.tr("chat.people") : I18n.tr("chat.count", root.others.length)
                topPadding: Metrics.space4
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
        id: line

        anchors.bottom: parent.bottom
        anchors.bottomMargin: Metrics.chatFoot
        width: parent.width
    }

    PersonRow {
        anchors.left: parent.left
        anchors.leftMargin: Metrics.space2
        anchors.right: parent.right
        anchors.rightMargin: Metrics.space2
        detail: I18n.tr(Chat.connected ? "chat.here" : "chat.away")
        uid: Chat.me
        visible: Chat.me !== ""
        y: parent.height - (Metrics.chatFoot + height) / 2

        onClicked: Chat.panel = {
            uid
        }
    }

    Rectangle {
        anchors.right: parent.right
        color: Colors.line
        height: parent.height
        width: 1
    }
}
