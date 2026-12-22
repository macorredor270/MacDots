import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// A normal window, not a layer: it can be moved, made larger and files can be dropped on it.
LazyLoader {
    active: Chat.shown

    FloatingWindow {
        id: window

        function back(): void {
            if (Chat.editing)
                Chat.editing = null;
            else if (fullscreen)
                fullscreen = false;
            else if (Chat.panel)
                Chat.panel = null;
            else
                Chat.close();
        }

        color: Colors.card
        implicitHeight: 680
        implicitWidth: 1040
        minimumSize: Qt.size(720, 420)
        title: "MacDots Chat"

        onClosed: Chat.close()

        FocusScope {
            id: content

            anchors.fill: parent
            focus: true

            Component.onCompleted: composer.focusInput()
            Keys.onPressed: event => {
                if (event.key === Qt.Key_F11)
                    window.fullscreen = !window.fullscreen;
                else if (event.key === Qt.Key_Escape)
                    window.back();
                else
                    return;
                event.accepted = true;
            }

            Binding {
                property: "active"
                target: Chat
                value: content.Window.active
            }

            RowLayout {
                anchors.fill: parent
                spacing: 0

                Sidebar {
                    Layout.fillHeight: true
                    Layout.margins: Metrics.space3
                    Layout.maximumWidth: 260
                    Layout.minimumWidth: 260
                }

                Rectangle {
                    Layout.fillHeight: true
                    Layout.preferredWidth: 1
                    color: Colors.border
                }

                ColumnLayout {
                    Layout.margins: Metrics.space3
                    spacing: Metrics.space2

                    Header {
                        Layout.fillWidth: true
                        fullscreen: window.fullscreen

                        onFullscreenToggled: window.fullscreen = !window.fullscreen
                    }

                    Separator {
                        Layout.fillWidth: true
                    }

                    ServiceBanner {
                        Layout.fillWidth: true
                    }

                    MessageList {
                        Layout.fillHeight: true
                        Layout.fillWidth: true
                    }

                    Composer {
                        id: composer

                        Layout.fillWidth: true
                    }
                }

                Rectangle {
                    Layout.fillHeight: true
                    Layout.preferredWidth: 1
                    color: Colors.border
                    visible: Chat.panel !== null
                }

                InfoPanel {
                    Layout.fillHeight: true
                    Layout.margins: Metrics.space3
                    Layout.maximumWidth: 230
                    Layout.minimumWidth: 230
                    visible: Chat.panel !== null
                }
            }

            Unlock {
                anchors.fill: parent
                visible: Chat.info.status === "locked"
            }

            DropArea {
                id: drop

                anchors.fill: parent
                enabled: Chat.connected
                keys: ["text/uri-list"]

                onDropped: event => {
                    for (const url of event.urls) {
                        const address = url.toString();
                        if (address.startsWith("file:///"))
                            Chat.sendFile(decodeURIComponent(address.slice(7)));
                    }
                    event.accept(Qt.CopyAction);
                }

                Rectangle {
                    anchors.fill: parent
                    color: Colors.scrim
                    visible: drop.containsDrag

                    ColumnLayout {
                        anchors.centerIn: parent
                        spacing: Metrics.space3

                        Icon {
                            Layout.alignment: Qt.AlignHCenter
                            name: "attach"
                            size: 40
                        }

                        Label {
                            text: I18n.tr("chat.drop")
                        }
                    }
                }
            }
        }
    }
}
