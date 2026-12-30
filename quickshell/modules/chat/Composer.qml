import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

ColumnLayout {
    id: root

    readonly property var writers: Chat.writers(Chat.conversation)
    // What is written stays in its conversation: a private text never ends in the channel.
    property var drafts: ({})
    property string conversation: Chat.conversation
    property bool wasEditing
    readonly property int spare: Chat.maxText - input.length

    function focusInput(): void {
        input.forceActiveFocus();
    }

    function writing(): string {
        if (!writers.length)
            return "";
        const names = writers.map(uid => Chat.people[uid]?.nick ?? "anon");
        return I18n.tr(names.length > 2 ? "chat.typing.many" : names.length > 1 ? "chat.typing.two" : "chat.typing.one", ...names);
    }

    function hint(): string {
        if (Chat.notice)
            return Chat.notice;
        if (Chat.sending)
            return I18n.tr("chat.sending");
        if (Chat.connected && Chat.wait)
            return I18n.tr("chat.wait", Chat.wait);
        return writing();
    }

    function submit(): void {
        const text = input.text.trim();
        if (!text || !Chat.connected || spare < 0)
            return;
        Chat.send(text);
        input.clear();
    }

    function editLast(): void {
        const last = [...Chat.messages].reverse().find(message => Chat.conversationOf(message) === Chat.conversation && Chat.canEdit(message));
        if (last)
            Chat.editing = last;
    }

    spacing: 0

    Connections {
        function onEditingChanged(): void {
            if (Chat.editing) {
                if (!root.wasEditing)
                    root.drafts[root.conversation] = input.text;
                root.wasEditing = true;
                input.text = Chat.editing.text ?? "";
            } else if (root.wasEditing) {
                root.wasEditing = false;
                input.text = root.drafts[root.conversation] ?? "";
            }
            input.cursorPosition = input.length;
            root.focusInput();
        }

        function onNothingToPaste(): void {
            input.paste();
        }

        function onConversationChanged(): void {
            if (!root.wasEditing)
                root.drafts[root.conversation] = input.text;
            root.wasEditing = false;
            root.conversation = Chat.conversation;
            input.text = root.drafts[root.conversation] ?? "";
            input.cursorPosition = input.length;
        }

        // Whoever has already started another one does not lose it.
        function onUnsent(conversation: string, text: string): void {
            if (conversation !== root.conversation)
                root.drafts[conversation] = [root.drafts[conversation], text].filter(Boolean).join("\n");
            else
                input.insert(input.length, (input.length ? "\n" : "") + text);
        }

        target: Chat
    }

    // Always there, so that the messages do not jump.
    Row {
        Layout.leftMargin: Metrics.space6
        Layout.preferredHeight: Metrics.space6
        spacing: Metrics.space2

        TypingDots {
            anchors.verticalCenter: parent.verticalCenter
            visible: root.writers.length > 0 && note.text === root.writing()
        }

        Label {
            id: note

            anchors.verticalCenter: parent.verticalCenter
            color: Chat.notice && Chat.failed ? Colors.critical : Colors.textMuted
            elide: Text.ElideMiddle
            font.pixelSize: Typography.small
            text: root.hint()
            width: Math.min(implicitWidth, root.width - Metrics.space6 * 3)
        }
    }

    RowLayout {
        Layout.leftMargin: Metrics.space4
        Layout.rightMargin: Metrics.space3
        Layout.topMargin: Metrics.space2
        spacing: Metrics.space3
        visible: Chat.editing !== null

        Icon {
            name: "edit"
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: `${I18n.tr("chat.editing")}: ${Chat.editing?.text.replace(/\s+/g, " ") ?? ""}`
        }

        IconButton {
            icon: "close"
            label: I18n.tr("chat.editing.cancel")

            onClicked: Chat.editing = null
        }
    }

    Rectangle {
        Layout.bottomMargin: Metrics.space3
        Layout.fillWidth: true
        Layout.leftMargin: Metrics.space4
        Layout.preferredHeight: row.height
        Layout.rightMargin: Metrics.space4
        border.color: input.activeFocus ? Colors.outline : Colors.line
        color: Colors.raised
        radius: Metrics.radiusMenu

        Behavior on border.color {
            ColorAnimation {
                duration: Motion.fast
            }
        }

        RowLayout {
            id: row

            anchors.left: parent.left
            anchors.margins: 6
            anchors.right: parent.right
            spacing: Metrics.space2

            IconButton {
                Layout.alignment: Qt.AlignBottom
                Layout.bottomMargin: 6
                enabled: Chat.connected
                icon: "attach"
                label: I18n.tr("chat.attach")

                onClicked: Files.choose(I18n.tr("chat.attach.choose"), [], path => Chat.sendFile(path))
            }

            Flickable {
                id: scroll

                Layout.fillWidth: true
                Layout.preferredHeight: Math.min(input.height, 160)
                boundsBehavior: Flickable.StopAtBounds
                clip: true
                contentHeight: input.height

                TextEdit {
                    id: input

                    Accessible.name: hint.text
                    Accessible.role: Accessible.EditableText
                    bottomPadding: Metrics.space3
                    color: Colors.text
                    font.family: Typography.family
                    font.pixelSize: Typography.body
                    selectByMouse: true
                    selectionColor: Colors.accent
                    textFormat: TextEdit.PlainText
                    topPadding: Metrics.space3
                    width: scroll.width
                    wrapMode: TextEdit.Wrap

                    // Without this, Tab writes a tab and the keyboard never leaves.
                    Keys.onBacktabPressed: nextItemInFocusChain(false)?.forceActiveFocus(Qt.BacktabFocusReason)
                    Keys.onPressed: event => {
                        const enter = event.key === Qt.Key_Return || event.key === Qt.Key_Enter;
                        // Inside a block of code it starts another line.
                        const code = (text.slice(0, cursorPosition).match(/^```/gm)?.length ?? 0) % 2 === 1;
                        if (enter && !code && !(event.modifiers & Qt.ShiftModifier)) {
                            event.accepted = true;
                            root.submit();
                        } else if (event.key === Qt.Key_Up && !length) {
                            event.accepted = true;
                            root.editLast();
                        } else if (event.matches(StandardKey.Paste) && Chat.connected) {
                            // Files are copied as text too: the daemon looks at what they are.
                            const copied = Quickshell.clipboardText;
                            if (copied && !/^(file:\/\/|\/)/.test(copied))
                                return;
                            event.accepted = true;
                            Chat.paste();
                        }
                    }
                    Keys.onTabPressed: nextItemInFocusChain()?.forceActiveFocus(Qt.TabFocusReason)
                    onCursorRectangleChanged: {
                        if (cursorRectangle.y < scroll.contentY)
                            scroll.contentY = cursorRectangle.y;
                        else if (cursorRectangle.y + cursorRectangle.height > scroll.contentY + scroll.height)
                            scroll.contentY = cursorRectangle.y + cursorRectangle.height - scroll.height;
                    }
                    onTextChanged: {
                        if (length && !Chat.editing)
                            Chat.tellTyping();
                    }

                    Label {
                        id: hint

                        anchors.verticalCenter: parent.verticalCenter
                        color: Colors.textMuted
                        text: I18n.tr(Chat.editing ? "chat.edit.hint" : "chat.write")
                        visible: !input.length
                    }
                }
            }

            Label {
                color: root.spare < 0 ? Colors.critical : Colors.textMuted
                font.pixelSize: Typography.small
                text: root.spare
                visible: root.spare < 200
            }

            IconButton {
                Layout.alignment: Qt.AlignBottom
                Layout.bottomMargin: 6
                enabled: Chat.connected && input.text.trim() !== "" && root.spare >= 0
                filled: enabled
                icon: enabled ? Chat.editing ? "check-dark" : "send-dark" : "send"
                label: I18n.tr(Chat.editing ? "chat.edit.save" : "chat.send")

                onClicked: root.submit()
            }
        }
    }
}
