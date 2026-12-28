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
                first: day || !together(previous, message),
                last: !visible[index + 1] || !together(message, visible[index + 1])
            };
        }).reverse();
    }

    // Of the same person, the same day and not long apart: they are drawn as one block.
    function together(one: var, next: var): bool {
        return one.from === next.from && next.time - one.time <= 300 && new Date(one.time * 1000).toDateString() === new Date(next.time * 1000).toDateString();
    }

    ListView {
        id: list

        property bool atEnd: true
        // Only a message that arrives moves the others, not a change of conversation.
        property string settled: Chat.conversation
        readonly property bool turning: settled !== Chat.conversation
        property real away

        activeFocusOnTab: count > 0
        anchors.fill: parent
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        currentIndex: -1
        verticalLayoutDirection: ListView.BottomToTop

        transform: Shift {
            along: list.away
        }

        add: Transition {
            enabled: !list.turning

            NumberAnimation {
                duration: Motion.normal
                from: 0
                property: "opacity"
                to: 1
            }

            Glide {
                from: 0.94
                property: "scale"
                to: 1
            }
        }
        displaced: Transition {
            enabled: !list.turning

            Glide {
                property: "y"
            }

            NumberAnimation {
                duration: Motion.normal
                properties: "opacity,scale"
                to: 1
            }
        }

        delegate: MessageRow {
            required property int index
            required property var modelData

            current: menu.visible ? menu.message?.number === message.number : ListView.isCurrentItem
            entry: modelData
            width: list.width

            onAsked: place => menu.show(this, place)
        }
        model: ScriptModel {
            objectProp: "number"
            values: root.entries
        }

        // With the keyboard, the newest one first.
        Keys.onDownPressed: decrementCurrentIndex()
        Keys.onMenuPressed: currentItem?.ask()
        Keys.onReturnPressed: currentItem?.ask()
        Keys.onSpacePressed: currentItem?.ask()
        Keys.onUpPressed: incrementCurrentIndex()
        onActiveFocusChanged: {
            if (!menu.visible)
                currentIndex = activeFocus ? 0 : -1;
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

    Timer {
        id: turned

        interval: 60

        onTriggered: list.settled = Chat.conversation
    }

    ParallelAnimation {
        id: arrive

        NumberAnimation {
            duration: Motion.pageSwitch
            easing.type: Motion.pageEasing
            from: 0
            property: "opacity"
            target: list
            to: 1
        }

        NumberAnimation {
            duration: Motion.pageSwitch
            easing.type: Motion.pageEasing
            from: Motion.pageSlideY
            property: "away"
            target: list
            to: 0
        }
    }

    ScrollMark {
        view: list
    }

    Connections {
        function onConversationChanged(): void {
            list.atEnd = true;
            turned.restart();
            Qt.callLater(() => {
                list.positionViewAtBeginning();
                arrive.restart();
            });
        }

        target: Chat
    }

    Menu {
        id: menu

        property var message: null
        readonly property var actions: !message ? [] : [["chat.copy", message.text !== "", () => Quickshell.clipboardText = message.text], ["chat.edit", Chat.canEdit(message), () => Chat.editing = message], ["common.open", message.file && Chat.canOpen(message), () => Chat.download(message, true)], ["chat.download", !!message.file, () => Chat.download(message, false)], ["chat.report", message.from !== Chat.me && message.to === "", () => Chat.report(message.number)]].filter(action => action[1])

        function show(row: Item, place: point): void {
            message = row.message;
            openAt(row.mapToItem(root, place.x, place.y));
        }

        width: 200

        onClosed: {
            if (!list.activeFocus)
                list.currentIndex = -1;
        }

        Repeater {
            model: menu.actions

            ListRow {
                required property var modelData

                markable: false
                text: I18n.tr(modelData[0])
                width: parent?.width ?? 0

                onClicked: {
                    const act = modelData[2];
                    menu.close();
                    act();
                }
            }
        }
    }

    Rectangle {
        anchors.bottom: parent.bottom
        anchors.margins: Metrics.space4
        anchors.right: parent.right
        border.color: Colors.line
        color: Colors.raised
        height: width
        opacity: list.atEnd ? 0 : 1
        radius: width / 2
        scale: list.atEnd ? 0.8 : 1
        visible: opacity > 0
        width: 36

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.normal
            }
        }

        Behavior on scale {
            Glide {}
        }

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

    // Where the first message will be.
    ColumnLayout {
        spacing: Metrics.space1
        visible: list.count === 0

        anchors {
            bottom: parent.bottom
            left: parent.left
            margins: Metrics.space4
            right: parent.right
        }

        Label {
            Layout.fillWidth: true
            font.pixelSize: Typography.title
            font.weight: Font.DemiBold
            text: I18n.tr(!Chat.enabled ? "chat.disabled" : Chat.connected || Chat.broken ? "chat.empty" : `chat.status.${Chat.info.status}`)
            wrapMode: Text.Wrap
        }

        Label {
            Layout.fillWidth: true
            Layout.maximumWidth: 480
            color: Colors.textMuted
            text: Chat.enabled ? I18n.tr(Chat.conversation ? "chat.encrypted" : "chat.public") : I18n.tr("chat.rules.accept")
            wrapMode: Text.Wrap
        }

        TextButton {
            Layout.topMargin: Metrics.space2
            primary: true
            text: I18n.tr("chat.enable")
            visible: !Chat.enabled

            onClicked: Macd.set("community", true)
        }
    }
}
