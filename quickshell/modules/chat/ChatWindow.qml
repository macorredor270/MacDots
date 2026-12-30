import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Conversations and, next to them, the one that is open. It lives in the bar, which has the messages.
LazyLoader {
    active: Chat.shown

    HeaderWindow {
        id: window

        readonly property string conversation: Chat.conversation
        readonly property bool locked: Chat.info.status === "locked"
        // Said again when the list changes; one that expires is noticed on the next change.
        readonly property bool muted: Chat.info.mutes[conversation] !== undefined && Chat.muted(conversation)

        function state(): string {
            if (!Chat.connected)
                return I18n.tr(`chat.status.${Chat.info.status}`);
            if (!conversation)
                return I18n.tr("chat.count", Chat.info.online.length);
            return I18n.tr(Chat.writers(conversation).length ? "chat.typing" : Chat.info.online.includes(conversation) ? "chat.here" : "chat.away");
        }

        function back(): void {
            if (Chat.editing)
                Chat.editing = null;
            else if (fullscreen)
                fullscreen = false;
            else
                Chat.panel = null;
        }

        heading: locked ? title : Chat.name(conversation)
        preferred: Qt.size(1040, 680)
        subtitle: locked || !Chat.enabled ? "" : state()
        title: I18n.tr("chat.title")

        leading: Field {
            id: search

            placeholder: I18n.tr("common.search")
            visible: !window.locked
            // As wide as the list below.
            width: sidebar.width - Metrics.space2 * 2

            Keys.onDownPressed: sidebar.focusFirst()
            onAccepted: sidebar.focusFirst()
            onCancelled: {
                text = "";
                composer.focusInput();
            }
        }
        trailing: [
            IconButton {
                icon: window.muted ? "bell-off" : "bell"
                label: I18n.tr(window.muted ? "chat.unmute" : "chat.mute.this")
                visible: !window.locked

                onClicked: Chat.mute(window.conversation, window.muted ? null : 0)
            },
            IconButton {
                active: Chat.panel !== null
                icon: "panel"
                label: I18n.tr("chat.info")
                visible: !window.locked

                onClicked: Chat.panel = Chat.panel ? null : {
                    uid: window.conversation
                }
            }
        ]

        onVisibleChanged: {
            if (!visible)
                Qt.callLater(() => {
                    if (!window.visible)
                        Chat.close();
                });
        }

        Shortcut {
            enabled: !window.locked
            sequences: [StandardKey.Find]

            onActivated: search.focusInput()
        }

        FocusScope {
            id: content

            anchors.fill: parent
            focus: true

            Component.onCompleted: {
                if (!window.locked)
                    composer.focusInput();
            }
            Keys.onPressed: event => {
                if (event.key === Qt.Key_F11)
                    window.fullscreen = !window.fullscreen;
                else if (event.key === Qt.Key_Escape && !window.locked)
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

            Item {
                enabled: !window.locked
                visible: !window.locked

                anchors {
                    bottom: parent.bottom
                    left: sidebar.right
                    right: panel.left
                    top: parent.top
                }

                ServiceBanner {
                    id: banner

                    height: visible ? implicitHeight : 0
                    width: parent.width
                }

                MessageList {
                    anchors {
                        bottom: composer.top
                        left: parent.left
                        right: parent.right
                        top: banner.bottom
                    }
                }

                Composer {
                    id: composer

                    anchors.bottom: parent.bottom
                    width: parent.width
                }
            }

            Sidebar {
                id: sidebar

                enabled: !window.locked
                height: parent.height
                visible: !window.locked
                wanted: search.text.trim().toLowerCase()
                width: 280
            }

            InfoPanel {
                id: panel

                enabled: !window.locked && Chat.panel !== null
                height: parent.height
                visible: !window.locked && x < parent.width
                width: 280
                x: parent.width - (Chat.panel ? width : 0)

                Behavior on x {
                    Glide {}
                }
            }

            Unlock {
                anchors.fill: parent
                visible: window.locked
            }

            DropArea {
                id: drop

                anchors.fill: parent
                enabled: Chat.connected && !window.locked
                keys: ["text/uri-list"]

                onDropped: event => {
                    for (const url of event.urls) {
                        const address = url.toString();
                        if (address.startsWith("file:///")) {
                            try {
                                Chat.sendFile(decodeURIComponent(address.slice(7)));
                            } catch (error) {
                                console.warn("drop:", error);
                            }
                        }
                    }
                    event.accept(Qt.CopyAction);
                }

                Rectangle {
                    anchors.fill: parent
                    border.color: Colors.accent
                    border.width: 2
                    color: Qt.alpha(Colors.window, 0.92)
                    opacity: drop.containsDrag ? 1 : 0
                    radius: Metrics.radiusWindow

                    Behavior on opacity {
                        Glide {
                            duration: Motion.normal
                        }
                    }

                    Label {
                        anchors.centerIn: parent
                        font.pixelSize: Typography.title
                        font.weight: Font.DemiBold
                        text: I18n.tr("chat.drop")
                    }
                }
            }
        }
    }
}
