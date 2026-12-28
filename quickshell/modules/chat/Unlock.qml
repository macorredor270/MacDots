import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

// The keys of the chat are encrypted: without the password there is nothing to show.
Rectangle {
    id: root

    function submit(): void {
        if (!password.text || Chat.unlocking)
            return;
        Chat.unlock(password.text);
        password.text = "";
    }

    color: Colors.window

    onVisibleChanged: {
        if (visible)
            password.focusInput();
    }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
    }

    ColumnLayout {
        anchors.centerIn: parent
        spacing: Metrics.space3
        width: 300

        Icon {
            Layout.alignment: Qt.AlignHCenter
            name: "lock"
            size: 32
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            font.pixelSize: Typography.title
            font.weight: Font.DemiBold
            text: I18n.tr("chat.status.locked")
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            horizontalAlignment: Text.AlignHCenter
            text: I18n.tr("chat.unlock.about")
            wrapMode: Text.Wrap
        }

        Field {
            id: password

            Layout.fillWidth: true
            placeholder: I18n.tr("chat.password")
            secret: true

            onAccepted: root.submit()
            onCancelled: Chat.close()
        }

        Label {
            Layout.fillWidth: true
            color: Colors.critical
            font.pixelSize: Typography.small
            horizontalAlignment: Text.AlignHCenter
            text: Chat.failed ? Chat.notice : " "
            wrapMode: Text.Wrap
        }

        TextButton {
            Layout.fillWidth: true
            enabled: password.text !== "" && !Chat.unlocking
            primary: true
            text: I18n.tr("chat.unlock")

            onClicked: root.submit()
        }
    }
}
