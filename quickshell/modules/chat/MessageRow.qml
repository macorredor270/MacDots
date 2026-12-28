import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// Only what the user has written has a background; the rest is text on the window.
Item {
    id: root

    // `{ message, day, first }`: `day` starts one, `first` starts a group of the same person.
    required property var entry
    // Chosen with the keyboard, or with its menu open.
    property bool current
    readonly property var message: entry.message
    readonly property var file: message.file
    readonly property bool mine: message.from === Chat.me
    readonly property int indent: Metrics.space4 + 32 + Metrics.space3
    readonly property int most: Math.min(560, width - indent - 120)

    // Its menu, at that place of the row.
    signal asked(place: point)

    function day(): string {
        const date = new Date(message.time * 1000);
        const days = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(date).setHours(0, 0, 0, 0)) / 86400000);
        if (days < 2)
            return I18n.tr(days < 1 ? "calendar.today" : "chat.yesterday");
        return date.toLocaleDateString(Qt.locale(Macd.language), I18n.tr("date.short"));
    }

    function ask(): void {
        asked(Qt.point(options.x + actions.x, bubble.y + actions.height));
    }

    implicitHeight: bubble.y + bubble.height

    HoverHandler {
        id: hover
    }

    TapHandler {
        acceptedButtons: Qt.RightButton

        onTapped: point => root.asked(point.position)
    }

    Label {
        id: day

        anchors.horizontalCenter: parent.horizontalCenter
        color: Colors.textMuted
        font.pixelSize: Typography.small
        height: visible ? implicitHeight : 0
        text: root.day()
        visible: root.entry.day
        y: Metrics.space6
    }

    ChatAvatar {
        uid: root.message.from
        visible: root.entry.first && !root.mine
        x: Metrics.space4
        y: bubble.y

        TapHandler {
            onTapped: Chat.panel = {
                uid: root.message.from
            }
        }
    }

    Rectangle {
        id: bubble

        readonly property int side: root.mine ? Metrics.space3 : 0
        readonly property int above: root.mine ? Metrics.space2 : 0

        color: root.mine ? Colors.control : "transparent"
        height: content.implicitHeight + above * 2
        radius: Metrics.radiusMenu
        width: content.implicitWidth + side * 2
        x: root.mine ? root.width - width - Metrics.space4 : root.indent
        y: (day.visible ? day.y + day.height : 0) + (root.entry.first ? Metrics.space4 : Metrics.space1)

        ColumnLayout {
            id: content

            spacing: 2
            x: bubble.side
            y: bubble.above

            Row {
                spacing: Metrics.space1
                visible: root.entry.first && !root.mine

                Label {
                    font.weight: Font.DemiBold
                    text: Chat.people[root.message.from]?.nick ?? "anon"
                }

                // Two people can have the same name.
                Label {
                    color: Colors.textMuted
                    text: `#${root.message.from.slice(0, 4)}`
                }
            }

            Label {
                color: Colors.textMuted
                text: I18n.tr("chat.unreadable")
                visible: root.message.unreadable && !root.file
            }

            MessageText {
                blocks: root.message.blocks
                most: root.most
                visible: root.message.blocks.length > 0
            }

            Image {
                id: thumbnail

                readonly property real ratio: Math.min(1, 320 / Math.max(1, implicitWidth), 200 / Math.max(1, implicitHeight))

                Layout.preferredHeight: implicitHeight * ratio
                Layout.preferredWidth: implicitWidth * ratio
                Layout.topMargin: Metrics.space1
                asynchronous: true
                source: Units.address(root.file?.thumbnail ?? "")
                visible: status === Image.Ready

                TapHandler {
                    onDoubleTapped: Chat.download(root.message, true)
                }
            }

            RowLayout {
                spacing: Metrics.space2
                visible: root.file !== null

                Icon {
                    name: root.file?.image ? "image" : "file"
                }

                Label {
                    Layout.maximumWidth: 260
                    elide: Text.ElideMiddle
                    text: root.file?.name ?? ""
                }

                Label {
                    color: Colors.textMuted
                    text: Units.size(root.file?.size ?? 0)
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
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: I18n.tr("chat.edited")
                visible: root.message.edited > 0
            }
        }
    }

    Row {
        id: actions

        height: Metrics.control
        layoutDirection: root.mine ? Qt.RightToLeft : Qt.LeftToRight
        spacing: Metrics.space1
        visible: hover.hovered || root.current
        x: root.mine ? bubble.x - width - Metrics.space2 : bubble.x + bubble.width + Metrics.space2
        // In line with the first row of text.
        y: bubble.y + (root.mine ? 2 : root.entry.first ? 12 : -6)

        Label {
            anchors.verticalCenter: parent.verticalCenter
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: Chat.time(root.message.time)
        }

        IconButton {
            id: options

            active: root.current
            activeFocusOnTab: false
            icon: "more"
            label: I18n.tr("chat.options")

            onClicked: root.ask()
        }
    }
}
