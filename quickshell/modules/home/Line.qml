pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Where one types, and how to leave for whoever comes with the pointer.
FocusScope {
    id: root

    signal accepted
    signal moved(steps: int)

    implicitHeight: 52

    TextInput {
        id: input

        Accessible.name: hint.text
        Accessible.role: Accessible.EditableText
        clip: true
        color: Colors.text
        focus: true
        font.family: Typography.family
        font.pixelSize: Typography.title
        readOnly: Home.asking !== ""
        verticalAlignment: TextInput.AlignVCenter

        Keys.onBacktabPressed: root.moved(-1)
        Keys.onDownPressed: root.moved(1)
        Keys.onPressed: event => {
            if (event.key === Qt.Key_PageUp || event.key === Qt.Key_PageDown) {
                root.moved(event.key === Qt.Key_PageUp ? -7 : 7);
                event.accepted = true;
            }
        }
        Keys.onTabPressed: root.moved(1)
        Keys.onUpPressed: root.moved(-1)

        onAccepted: root.accepted()
        onTextEdited: Home.query = text

        anchors {
            bottom: parent.bottom
            left: parent.left
            leftMargin: Metrics.space4
            right: power.left
            rightMargin: Metrics.space3
            top: parent.top
        }

        // Typing breaks the binding of `text`.
        Binding {
            property: "text"
            target: input
            value: Home.query
        }

        Label {
            id: hint

            anchors.verticalCenter: parent.verticalCenter
            color: Home.asking ? Colors.text : Colors.textMuted
            font.pixelSize: Typography.title
            text: {
                if (Home.asking)
                    return I18n.tr(Home.asking === "exit" ? "session.exit.ask" : `lock.${Home.asking}.ask`);
                return I18n.tr({
                    windows: "shortcuts.switch",
                    clipboard: "shortcuts.clipboard"
                }[Home.mode] ?? "home.hint");
            }
            visible: input.text === ""
        }
    }

    Row {
        id: power

        visible: Home.mode === "" && !Home.asking

        anchors {
            right: parent.right
            rightMargin: Metrics.space3
            verticalCenter: parent.verticalCenter
        }

        IconButton {
            icon: "lock"
            label: I18n.tr("menu.lock")

            onClicked: {
                Home.close();
                Quickshell.execDetached(["mac", "shell", "lock"]);
            }
        }

        Repeater {
            model: [["suspend", "moon", "session.suspend"], ["reboot", "refresh", "session.reboot"], ["poweroff", "power", "session.off"]]

            IconButton {
                required property var modelData

                icon: modelData[1]
                label: I18n.tr(modelData[2])

                onClicked: Home.ask(modelData[0])
            }
        }
    }

    Separator {
        anchors.bottom: parent.bottom
        width: parent.width
    }
}
