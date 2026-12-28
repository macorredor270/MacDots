import QtQuick
import qs.services
import qs.theme
import qs.widgets

Item {
    id: root

    required property LockState session

    function focusInput(): void {
        input.forceActiveFocus();
    }

    implicitHeight: 40
    implicitWidth: 300

    TextInput {
        id: input

        Accessible.name: hint.text
        Accessible.passwordEdit: true
        Accessible.role: Accessible.EditableText
        activeFocusOnTab: true
        clip: true
        color: Colors.text
        echoMode: root.session.revealed ? TextInput.Normal : TextInput.Password
        focus: true
        font.family: Typography.family
        font.pixelSize: Typography.title
        inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
        opacity: root.session.checking ? 0.6 : 1
        readOnly: root.session.checking

        onAccepted: root.session.submit()
        onTextEdited: root.session.password = text

        anchors {
            left: parent.left
            right: buttons.left
            rightMargin: Metrics.space2
            verticalCenter: parent.verticalCenter
        }

        // Typing breaks the binding of `text`.
        Binding {
            property: "text"
            target: input
            value: root.session.password
        }

        Label {
            id: hint

            anchors.verticalCenter: parent.verticalCenter
            font.pixelSize: Typography.title
            text: I18n.tr("password.label")
            visible: input.text === ""
        }
    }

    Row {
        id: buttons

        // The icon ends with the line, not its button.
        anchors.right: parent.right
        anchors.rightMargin: -Metrics.space2
        anchors.verticalCenter: parent.verticalCenter

        IconButton {
            active: root.session.revealed
            icon: "eye"
            label: I18n.tr("password.show")
            visible: input.text !== ""

            onClicked: {
                root.session.revealed = !root.session.revealed;
                root.focusInput();
            }
        }

        IconButton {
            enabled: !root.session.checking
            icon: "chevron-right"
            label: I18n.tr("lock.unlock")

            onClicked: root.session.submit()
        }
    }

    Rectangle {
        color: root.session.wrong ? Colors.critical : input.activeFocus ? Colors.text : Colors.outline
        height: 1

        anchors {
            bottom: parent.bottom
            left: parent.left
            right: parent.right
        }
    }

    // In the margin, so nothing moves when there is something to say.
    Label {
        anchors.top: parent.bottom
        anchors.topMargin: Metrics.space2
        text: root.session.wrong ? I18n.tr("password.wrong") : root.session.capsLock ? I18n.tr("lock.caps") : ""
    }
}
