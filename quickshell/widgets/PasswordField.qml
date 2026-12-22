import QtQuick
import qs.services
import qs.theme

Rectangle {
    id: root

    property alias placeholder: hint.text
    property alias text: input.text
    // Some questions are not a secret and must be shown.
    property bool secret: true
    property bool revealed

    signal accepted
    signal cancelled

    function focusInput(): void {
        input.forceActiveFocus();
    }

    border.color: input.activeFocus ? Colors.borderStrong : Colors.border
    color: Colors.field
    implicitHeight: 34
    radius: Metrics.radiusSmall

    TextInput {
        id: input

        Accessible.name: hint.text
        Accessible.passwordEdit: root.secret
        Accessible.role: Accessible.EditableText
        clip: true
        color: Colors.text
        echoMode: root.secret && !root.revealed ? TextInput.Password : TextInput.Normal
        font.family: Typography.family
        font.pixelSize: Typography.body
        inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
        selectionColor: Colors.accent

        Keys.onEscapePressed: root.cancelled()
        onAccepted: root.accepted()

        anchors {
            left: parent.left
            leftMargin: Metrics.space3
            right: eye.left
            verticalCenter: parent.verticalCenter
        }

        Label {
            id: hint

            anchors.verticalCenter: parent.verticalCenter
            color: Colors.textFaint
            visible: input.text === ""
        }
    }

    IconButton {
        id: eye

        active: root.revealed
        anchors.right: parent.right
        anchors.rightMargin: Metrics.space1
        anchors.verticalCenter: parent.verticalCenter
        icon: "eye"
        label: I18n.tr("password.show")
        visible: root.secret

        onClicked: {
            root.revealed = !root.revealed;
            root.focusInput();
        }
    }
}
