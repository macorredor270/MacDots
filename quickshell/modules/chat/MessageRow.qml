import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// The own ones at the right; those of the same person, one after another, are drawn as one block.
Item {
    id: root

    // `{ message, day, first, last }`: `day` starts one; the others are the ends of a block of the same person.
    required property var entry
    // Chosen with the keyboard, or with its menu open.
    property bool current
    readonly property var message: entry.message
    readonly property var file: message.file
    readonly property bool mine: message.from === Chat.me
    readonly property int indent: Metrics.space4 + 32 + Metrics.space3
    readonly property int most: Math.max(0, Math.min(540, width - indent - 140))
    // Under the date, if there is one.
    readonly property int start: (date.visible ? date.y + date.height + Metrics.space2 : 0) + (entry.first ? Metrics.space4 : 3)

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

    implicitHeight: bubble.y + bubble.height + (stamp.visible ? stamp.height + Metrics.space1 : 0)
    transformOrigin: mine ? Item.BottomRight : Item.BottomLeft

    HoverHandler {
        id: hover
    }

    TapHandler {
        acceptedButtons: Qt.RightButton

        onTapped: point => root.asked(point.position)
    }

    Label {
        id: date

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
        y: root.start

        TapHandler {
            onTapped: Chat.panel = {
                uid: root.message.from
            }
        }
    }

    Row {
        id: author

        spacing: Metrics.space1
        visible: root.entry.first && !root.mine
        x: root.indent + 2
        y: root.start

        Label {
            id: nick

            font.weight: Font.DemiBold
            text: Chat.nick(root.message.from)
        }

        Label {
            anchors.baseline: nick.baseline
            color: Colors.textFaint
            font.pixelSize: Typography.small
            text: `${Chat.tag(root.message.from)}  ${Chat.time(root.message.time)}`
        }
    }

    Rectangle {
        id: bubble

        readonly property int above: root.entry.first ? Metrics.radiusBubble : Metrics.radiusJoint
        readonly property int below: root.entry.last ? Metrics.radiusBubble : Metrics.radiusJoint

        bottomLeftRadius: root.mine ? Metrics.radiusBubble : below
        bottomRightRadius: root.mine ? below : Metrics.radiusBubble
        color: root.mine ? Colors.mine : Colors.theirs
        height: content.implicitHeight + Metrics.space2 * 2
        radius: Metrics.radiusBubble
        topLeftRadius: root.mine ? Metrics.radiusBubble : above
        topRightRadius: root.mine ? above : Metrics.radiusBubble
        width: content.implicitWidth + Metrics.space3 * 2
        x: root.mine ? root.width - width - Metrics.space4 : root.indent
        y: root.start + (author.visible ? author.height + Metrics.space1 : 0)

        ColumnLayout {
            id: content

            spacing: 2
            x: Metrics.space3
            y: Metrics.space2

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
                cache: false
                source: Units.address(root.file?.thumbnail ?? "")
                sourceSize: Qt.size(640, 400)
                visible: status === Image.Ready

                TapHandler {
                    onDoubleTapped: Chat.download(root.message, true)
                }
            }

            RowLayout {
                spacing: Metrics.space2
                visible: Boolean(root.file)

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

    Label {
        id: stamp

        anchors.right: bubble.right
        anchors.rightMargin: 2
        anchors.top: bubble.bottom
        anchors.topMargin: Metrics.space1
        color: Colors.textFaint
        font.pixelSize: Typography.small
        text: Chat.time(root.message.time)
        visible: root.mine && root.entry.last
    }

    Row {
        id: actions

        // What is not written beside the message.
        readonly property bool timed: root.mine ? !root.entry.last : !root.entry.first

        height: Metrics.control
        layoutDirection: root.mine ? Qt.RightToLeft : Qt.LeftToRight
        opacity: hover.hovered || root.current ? 1 : 0
        spacing: Metrics.space1
        visible: opacity > 0
        x: root.mine ? bubble.x - width - Metrics.space2 : bubble.x + bubble.width + Metrics.space2
        // In line with the first row of text.
        y: bubble.y + 4

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.fast
            }
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            color: Colors.textFaint
            font.pixelSize: Typography.small
            text: Chat.time(root.message.time)
            visible: actions.timed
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
