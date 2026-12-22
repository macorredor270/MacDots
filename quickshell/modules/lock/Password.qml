import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

Column {
    id: root

    required property LockState session
    required property string fontFamily
    required property int pictureSize
    readonly property string user: Quickshell.env("USER") ?? ""

    function focusInput(): void {
        input.forceActiveFocus();
    }

    spacing: Metrics.space3

    Avatar {
        anchors.horizontalCenter: parent.horizontalCenter
        name: root.user
        size: root.pictureSize
        source: Macd.face
    }

    Label {
        anchors.horizontalCenter: parent.horizontalCenter
        font.family: root.fontFamily
        font.pixelSize: Typography.title + 1
        text: root.user
    }

    Rectangle {
        id: box

        anchors.horizontalCenter: parent.horizontalCenter
        border.color: root.session.wrong ? Colors.critical : input.activeFocus ? "#66ffffff" : "#33ffffff"
        color: "#66000000"
        height: 44
        opacity: root.session.checking ? 0.7 : 1
        radius: height / 2
        width: 300

        transform: Translate {
            id: shift
        }

        SequentialAnimation {
            id: shake

            loops: 2

            NumberAnimation {
                duration: 45
                property: "x"
                target: shift
                to: 8
            }

            NumberAnimation {
                duration: 90
                property: "x"
                target: shift
                to: -8
            }

            NumberAnimation {
                duration: 45
                property: "x"
                target: shift
                to: 0
            }
        }

        Connections {
            function onWrongChanged(): void {
                if (root.session.wrong && !Motion.reduced)
                    shake.restart();
            }

            target: root.session
        }

        TextInput {
            id: input

            Accessible.name: hint.text
            Accessible.passwordEdit: true
            Accessible.role: Accessible.EditableText
            clip: true
            color: Colors.text
            echoMode: root.session.revealed ? TextInput.Normal : TextInput.Password
            focus: true
            font.family: Typography.family
            font.pixelSize: Typography.body + 1
            inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
            readOnly: root.session.checking

            onAccepted: root.session.submit()
            onTextEdited: root.session.password = text

            anchors {
                left: parent.left
                leftMargin: Metrics.space4
                right: buttons.left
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
                color: Colors.textMuted
                text: I18n.tr("password.label")
                visible: input.text === ""
            }
        }

        Row {
            id: buttons

            anchors.right: parent.right
            anchors.rightMargin: 6
            anchors.verticalCenter: parent.verticalCenter

            IconButton {
                active: root.session.revealed
                implicitHeight: 32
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
                implicitHeight: 32
                label: I18n.tr("lock.unlock")

                onClicked: root.session.submit()
            }
        }
    }

    // One line that only speaks when there is something to say.
    Label {
        anchors.horizontalCenter: parent.horizontalCenter
        color: root.session.wrong ? Colors.critical : Colors.text
        font.pixelSize: Typography.small
        height: 18
        text: root.session.wrong ? I18n.tr("password.wrong") : root.session.capsLock ? I18n.tr("lock.caps") : ""
    }
}
