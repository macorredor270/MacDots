import QtQuick
import qs.services
import qs.theme

Rectangle {
    id: root

    property alias placeholder: hint.text
    property alias text: input.text
    property alias maximumLength: input.maximumLength
    property bool secret
    property bool revealed

    signal accepted
    signal cancelled

    function focusInput(): void {
        input.forceActiveFocus();
    }

    border.color: input.activeFocus ? Colors.accent : "transparent"
    border.width: 2
    color: Colors.control
    implicitHeight: Metrics.control
    implicitWidth: 220
    opacity: enabled ? 1 : 0.4
    radius: Metrics.radiusControl

    Behavior on border.color {
        ColorAnimation {
            duration: Motion.fast
        }
    }

    TextInput {
        id: input

        Accessible.name: hint.text
        Accessible.passwordEdit: root.secret
        Accessible.role: Accessible.EditableText
        activeFocusOnTab: true
        clip: true
        color: Colors.text
        echoMode: root.secret && !root.revealed ? TextInput.Password : TextInput.Normal
        font.family: Typography.family
        font.pixelSize: Typography.body
        inputMethodHints: root.secret ? Qt.ImhSensitiveData | Qt.ImhNoPredictiveText : Qt.ImhNone
        selectByMouse: true
        selectedTextColor: Colors.accentText
        selectionColor: Colors.accent
        verticalAlignment: TextInput.AlignVCenter

        Keys.onEscapePressed: root.cancelled()
        onAccepted: root.accepted()

        anchors {
            bottom: parent.bottom
            left: parent.left
            leftMargin: Metrics.space2
            right: root.secret ? eye.left : parent.right
            rightMargin: root.secret ? 0 : Metrics.space2
            top: parent.top
        }

        Label {
            id: hint

            anchors.verticalCenter: parent.verticalCenter
            color: Colors.textMuted
            visible: input.text === ""
            width: parent.width
        }
    }

    IconButton {
        id: eye

        active: root.revealed
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        icon: "eye"
        label: I18n.tr(root.revealed ? "lock.hide" : "password.show")
        visible: root.secret

        onClicked: {
            root.revealed = !root.revealed;
            root.focusInput();
        }
    }
}
