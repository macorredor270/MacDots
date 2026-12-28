import QtQuick
import qs.services
import qs.theme
import qs.widgets

// The line of the password, in large.
FocusScope {
    id: root

    required property string fontFamily

    signal accepted
    signal moved(steps: int)

    implicitHeight: 56

    TextInput {
        id: input

        Accessible.name: hint.text
        Accessible.role: Accessible.EditableText
        clip: true
        color: Colors.text
        focus: true
        font.family: root.fontFamily
        font.pixelSize: Typography.display
        readOnly: Home.asking !== ""
        verticalAlignment: TextInput.AlignVCenter

        cursorDelegate: Rectangle {
            id: caret

            color: Colors.accent
            visible: input.activeFocus && !input.readOnly
            width: 2

            SequentialAnimation on opacity {
                loops: Animation.Infinite
                running: caret.visible && !Motion.reduced

                PropertyAction {
                    value: 1
                }

                PauseAnimation {
                    duration: 530
                }

                PropertyAction {
                    value: 0
                }

                PauseAnimation {
                    duration: 530
                }
            }
        }

        Keys.onDownPressed: root.moved(-1)
        Keys.onTabPressed: root.moved(1)
        Keys.onBacktabPressed: root.moved(-1)
        Keys.onUpPressed: root.moved(1)
        Keys.onPressed: event => {
            if (event.key === Qt.Key_PageUp || event.key === Qt.Key_PageDown) {
                root.moved(event.key === Qt.Key_PageUp ? 8 : -8);
                event.accepted = true;
            }
        }

        onAccepted: root.accepted()
        onTextEdited: Home.query = text

        anchors.fill: parent

        // Typing breaks the binding of `text`.
        Binding {
            property: "text"
            target: input
            value: Home.query
        }

        Label {
            id: hint

            anchors.verticalCenter: parent.verticalCenter
            font.family: root.fontFamily
            font.pixelSize: Typography.display
            text: {
                if (Home.asking)
                    return I18n.tr(Home.asking === "exit" ? "session.exit.ask" : `lock.${Home.asking}.ask`);
                return I18n.tr({
                    windows: "shortcuts.switch",
                    clipboard: "shortcuts.clipboard",
                    apps: "menu.apps"
                }[Home.mode] ?? "home.hint");
            }
            visible: input.text === ""
        }
    }

    Rectangle {
        anchors.bottom: parent.bottom
        color: Colors.text
        height: 1
        width: parent.width
    }
}
