pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

Item {
    id: root

    // Newest first: the list grows from below and stays there on its own.
    readonly property var entries: {
        const visible = Chat.messages.filter(message => Chat.conversationOf(message) === Chat.conversation);
        return visible.map((message, index) => {
            const previous = visible[index - 1];
            const day = !previous || new Date(previous.time * 1000).toDateString() !== new Date(message.time * 1000).toDateString();
            return {
                number: message.number,
                message,
                day,
                first: day || previous.from !== message.from || message.time - previous.time > 300
            };
        }).reverse();
    }

    ListView {
        id: list

        property bool atEnd: true

        anchors.fill: parent
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        verticalLayoutDirection: ListView.BottomToTop

        delegate: MessageRow {
            required property var modelData

            entry: modelData
            width: list.width
        }
        model: ScriptModel {
            objectProp: "number"
            values: root.entries
        }

        onContentYChanged: {
            if (moving)
                atEnd = atYEnd;
        }
        onCountChanged: {
            if (atEnd)
                Qt.callLater(positionViewAtBeginning);
        }
    }

    Connections {
        function onConversationChanged(): void {
            list.atEnd = true;
            Qt.callLater(list.positionViewAtBeginning);
        }

        target: Chat
    }

    Rectangle {
        anchors.bottom: parent.bottom
        anchors.margins: Metrics.space2
        anchors.right: parent.right
        border.color: Colors.border
        color: Colors.card
        height: width
        radius: width / 2
        visible: !list.atEnd
        width: 32

        IconButton {
            anchors.centerIn: parent
            icon: "chevron-down"
            label: I18n.tr("chat.last")

            onClicked: {
                list.atEnd = true;
                list.positionViewAtBeginning();
            }
        }
    }

    ColumnLayout {
        anchors.centerIn: parent
        spacing: Metrics.space3
        visible: list.count === 0
        width: Math.min(380, parent.width - Metrics.space4 * 2)

        Icon {
            Layout.alignment: Qt.AlignHCenter
            name: "chat"
            opacity: 0.5
            size: 32
        }

        Label {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            text: I18n.tr(Chat.enabled ? Chat.connected ? "chat.empty" : `chat.status.${Chat.info.status}` : "chat.disabled")
            wrapMode: Text.Wrap
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            font.weight: Font.Normal
            horizontalAlignment: Text.AlignHCenter
            text: Chat.enabled ? I18n.tr(Chat.conversation ? "chat.encrypted" : "chat.public") : I18n.tr("chat.rules.accept")
            wrapMode: Text.Wrap
        }

        TextButton {
            Layout.alignment: Qt.AlignHCenter
            primary: true
            text: I18n.tr("chat.enable")
            visible: !Chat.enabled

            onClicked: Macd.set("community", true)
        }
    }
}
