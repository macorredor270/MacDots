import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Item {
    id: root

    // `{ message, day, first }`: `day` starts one, `first` starts a group of the same person.
    required property var entry
    readonly property var message: entry.message
    readonly property var file: message.file
    readonly property bool mine: message.from === Chat.me
    readonly property int most: Math.min(560, width * 0.72)

    function day(): string {
        const date = new Date(message.time * 1000);
        const days = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(date).setHours(0, 0, 0, 0)) / 86400000);
        if (days < 2)
            return I18n.tr(days < 1 ? "calendar.today" : "chat.yesterday");
        return date.toLocaleDateString(Qt.locale(Macd.language), "ddd d MMM");
    }

    implicitHeight: column.implicitHeight + (entry.first ? Metrics.space2 + 2 : 3)

    HoverHandler {
        id: hover
    }

    ColumnLayout {
        id: column

        spacing: Metrics.space2

        anchors {
            bottom: parent.bottom
            left: parent.left
            right: parent.right
        }

        RowLayout {
            Layout.topMargin: Metrics.space2
            spacing: Metrics.space3
            visible: root.entry.day

            Separator {
                Layout.fillWidth: true
            }

            Label {
                color: Colors.textFaint
                font.pixelSize: Typography.small
                text: root.day()
            }

            Separator {
                Layout.fillWidth: true
            }
        }

        RowLayout {
            Layout.fillWidth: true
            layoutDirection: root.mine ? Qt.RightToLeft : Qt.LeftToRight
            spacing: Metrics.space2

            Item {
                Layout.alignment: Qt.AlignTop
                Layout.preferredHeight: 1
                Layout.preferredWidth: 28
                visible: !root.mine

                ChatAvatar {
                    size: 28
                    uid: root.message.from
                    visible: root.entry.first

                    TapHandler {
                        onTapped: Chat.panel = {
                            uid: root.message.from
                        }
                    }
                }
            }

            Rectangle {
                id: bubble

                Layout.preferredHeight: content.implicitHeight + Metrics.space2 * 2
                Layout.preferredWidth: content.implicitWidth + Metrics.space3 * 2
                border.color: root.mine ? Colors.borderStrong : Colors.border
                color: root.mine ? Colors.pressed : Colors.subtle
                radius: Metrics.radius

                ColumnLayout {
                    id: content

                    anchors.centerIn: parent
                    spacing: Metrics.space1

                    Label {
                        // Always the same for the same person.
                        color: Qt.hsla(parseInt(root.message.from.slice(0, 4), 16) / 65536, 0.6, 0.76, 1)
                        font.pixelSize: Typography.small
                        font.weight: Font.DemiBold
                        text: Chat.name(root.message.from)
                        visible: root.entry.first && !root.mine
                    }

                    Label {
                        Layout.maximumWidth: root.most
                        color: root.message.unreadable ? Colors.textFaint : Colors.text
                        elide: Text.ElideNone
                        font.weight: Font.Normal
                        text: root.message.unreadable ? I18n.tr("chat.unreadable") : root.message.text
                        visible: text !== "" && !root.file
                        wrapMode: Text.Wrap
                    }

                    Image {
                        id: thumbnail

                        readonly property real ratio: Math.min(1, 320 / Math.max(1, implicitWidth), 200 / Math.max(1, implicitHeight))

                        Layout.preferredHeight: implicitHeight * ratio
                        Layout.preferredWidth: implicitWidth * ratio
                        asynchronous: true
                        source: Units.address(root.file?.thumbnail ?? "")
                        visible: status === Image.Ready

                        MouseArea {
                            id: picture

                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            hoverEnabled: true

                            onDoubleClicked: Chat.download(root.message, true)
                        }
                    }

                    RowLayout {
                        spacing: Metrics.space2 + 2
                        visible: root.file !== null

                        Icon {
                            name: root.file?.image ? "image" : "file"
                            size: 20
                        }

                        ColumnLayout {
                            spacing: 1

                            Label {
                                Layout.maximumWidth: 260
                                elide: Text.ElideMiddle
                                text: root.file?.name ?? ""
                            }

                            Label {
                                color: Colors.textMuted
                                font.pixelSize: Typography.caption
                                text: picture.containsMouse ? I18n.tr("chat.open") : Units.size(root.file?.size ?? 0)
                            }
                        }

                        IconButton {
                            enabled: !Chat.downloading
                            icon: "download"
                            label: I18n.tr("chat.download")

                            onClicked: Chat.download(root.message, false)
                        }
                    }

                    Label {
                        Layout.maximumWidth: 320
                        color: Colors.warning
                        font.pixelSize: Typography.small
                        text: I18n.tr("chat.program")
                        visible: root.file?.program ?? false
                        wrapMode: Text.Wrap
                    }

                    Label {
                        Layout.alignment: Qt.AlignRight
                        color: Colors.textFaint
                        font.pixelSize: Typography.caption
                        text: root.message.edited ? `${I18n.tr("chat.edited")} · ${Chat.time(root.message.time)}` : Chat.time(root.message.time)
                    }
                }
            }

            Row {
                Layout.alignment: Qt.AlignVCenter
                // It keeps its place: the bubble must not move.
                opacity: hover.hovered ? 1 : 0

                IconButton {
                    enabled: hover.hovered
                    icon: "copy"
                    label: I18n.tr("chat.copy")
                    visible: root.message.text !== ""

                    onClicked: Quickshell.clipboardText = root.message.text
                }

                IconButton {
                    enabled: hover.hovered
                    icon: "edit"
                    label: I18n.tr("chat.edit")
                    visible: hover.hovered && Chat.canEdit(root.message)

                    onClicked: Chat.editing = root.message
                }

                IconButton {
                    enabled: hover.hovered
                    icon: "flag"
                    label: I18n.tr("chat.report")
                    visible: !root.mine && root.message.to === ""

                    onClicked: Chat.report(root.message.number)
                }
            }

            Item {
                Layout.fillWidth: true
            }
        }
    }
}
