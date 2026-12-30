import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

// Encrypts what the chat leaves on this computer.
ColumnLayout {
    id: root

    readonly property bool on: Chat.info.protected
    readonly property bool valid: password.text.length >= 8 && password.text === again.text && (!on || current.text !== "")

    function clearFields(): void {
        for (const field of [current, password, again]) {
            field.text = "";
            field.revealed = false;
        }
    }

    function submit(next: string): void {
        const currentValue = current.text;
        clearFields();
        Chat.protect(currentValue, next);
    }

    spacing: Metrics.space2

    onVisibleChanged: {
        if (!visible)
            clearFields();
    }

    Label {
        Layout.fillWidth: true
        color: Colors.textMuted
        font.pixelSize: Typography.small
        text: I18n.tr(root.on ? "chat.protect.on" : "chat.protect.about")
        wrapMode: Text.Wrap
    }

    Field {
        id: current

        Layout.fillWidth: true
        placeholder: I18n.tr("chat.password.current")
        secret: true
        visible: root.on
    }

    Field {
        id: password

        Layout.fillWidth: true
        placeholder: I18n.tr("chat.password.new")
        secret: true
    }

    Field {
        id: again

        Layout.fillWidth: true
        placeholder: I18n.tr("chat.password.again")
        secret: true

        onAccepted: {
            if (root.valid && !Chat.unlocking)
                root.submit(password.text);
        }
    }

    Label {
        readonly property bool mismatch: again.text !== "" && again.text !== password.text

        Layout.fillWidth: true
        color: mismatch || Chat.failed ? Colors.critical : Colors.textMuted
        font.pixelSize: Typography.small
        text: mismatch ? I18n.tr("chat.password.different") : Chat.notice
        visible: text !== ""
        wrapMode: Text.Wrap
    }

    RowLayout {
        spacing: Metrics.space2

        TextButton {
            enabled: root.valid && !Chat.unlocking
            primary: true
            text: I18n.tr(root.on ? "chat.password.change" : "chat.protect")

            onClicked: root.submit(password.text)
        }

        TextButton {
            enabled: current.text !== "" && !Chat.unlocking
            text: I18n.tr("chat.protect.stop")
            visible: root.on

            onClicked: root.submit("")
        }
    }
}
