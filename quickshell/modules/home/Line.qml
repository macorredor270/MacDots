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

    // Lined up with the 24 px icons of the rows below.
    Item {
        id: glass

        anchors.verticalCenter: parent.verticalCenter
        height: 24
        visible: !Home.asking
        width: 24
        x: Metrics.space4

        Icon {
            anchors.centerIn: parent
            name: Home.mode === "clipboard" ? "copy" : Home.mode === "windows" ? "desktop" : "search"
            opacity: 0.65
        }
    }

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
            left: glass.visible ? glass.right : parent.left
            leftMargin: glass.visible ? Metrics.space3 : Metrics.space4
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
            hoverIcon: "lock-color"
            icon: "lock"
            label: I18n.tr("menu.lock")

            onClicked: {
                Home.close();
                Quickshell.execDetached(["mac", "shell", "lock"]);
            }
        }

        Repeater {
            model: [
                {
                    action: "suspend",
                    icon: "moon",
                    hoverIcon: "moon-color",
                    label: "session.suspend"
                },
                {
                    action: "reboot",
                    icon: "refresh",
                    hoverIcon: "refresh-color",
                    label: "session.reboot"
                },
                {
                    action: "poweroff",
                    icon: "power",
                    hoverIcon: "power-color",
                    label: "session.off"
                }
            ]

            IconButton {
                required property var modelData

                hoverIcon: modelData.hoverIcon
                icon: modelData.icon
                label: I18n.tr(modelData.label)

                onClicked: Home.ask(modelData.action)
            }
        }
    }

    Separator {
        anchors.bottom: parent.bottom
        width: parent.width
    }
}
