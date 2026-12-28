pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// For whoever comes with the pointer: the applications of the desktop and how to leave.
Column {
    id: root

    readonly property var links: [["menu.apps", () => Home.mode = "apps"], ["wallpapers.title", () => Windows.show("wallpapers")], ["settings.title", () => Windows.show("settings")], ["tasks.title", () => Windows.show("tasks")], ["chat.title", () => Windows.show("chat")], ["help.title", () => Windows.show("welcome")]]

    spacing: Metrics.space6

    Column {
        anchors.right: parent.right

        Repeater {
            model: root.links

            Item {
                id: link

                required property var modelData

                Accessible.name: name.text
                Accessible.role: Accessible.Button
                Accessible.onPressAction: open()
                activeFocusOnTab: true
                anchors.right: parent?.right
                height: 36
                width: name.width

                Keys.onReturnPressed: open()

                function open(): void {
                    if (modelData[0] !== "menu.apps")
                        Home.close();
                    modelData[1]();
                }

                Label {
                    id: name

                    anchors.verticalCenter: parent.verticalCenter
                    font.pixelSize: Typography.lockDate
                    text: I18n.tr(link.modelData[0])
                }

                // The same line as the field.
                Rectangle {
                    anchors.bottom: parent.bottom
                    color: Colors.text
                    height: 1
                    transformOrigin: Item.Right
                    width: mouse.containsMouse || link.activeFocus ? parent.width : 0

                    anchors.right: parent.right

                    Behavior on width {
                        NumberAnimation {
                            duration: Motion.normal
                            easing.type: Motion.easing
                        }
                    }
                }

                MouseArea {
                    id: mouse

                    anchors.fill: parent
                    hoverEnabled: true

                    onClicked: link.open()
                }
            }
        }
    }

    Row {
        anchors.right: parent.right
        // The icon ends at the margin, not its button.
        anchors.rightMargin: -Metrics.space2
        spacing: Metrics.space2

        IconButton {
            icon: "lock"
            implicitHeight: 32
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
                implicitHeight: 32
                label: I18n.tr(modelData[2])

                onClicked: Home.ask(modelData[0])
            }
        }
    }
}
