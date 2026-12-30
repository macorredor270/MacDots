import QtQuick
import qs.services
import qs.theme
import qs.widgets

// A person, or the channel, with a second line if there is something to say.
Rectangle {
    id: root

    required property string uid
    property string detail
    property string time
    property int unread
    property bool selected
    // Off where a `Highlight` marks the selected one.
    property bool backdrop: true
    readonly property bool online: Chat.info.online.includes(uid)

    signal clicked

    Accessible.name: unread ? `${Chat.name(uid)}, ${unread}` : Chat.name(uid)
    Accessible.role: Accessible.Button
    Accessible.onPressAction: {
        if (enabled)
            clicked();
    }
    activeFocusOnTab: true
    border.color: activeFocus ? Colors.accent : "transparent"
    border.width: 2
    color: mouse.pressed || selected && backdrop ? Colors.control : mouse.containsMouse && !selected ? Colors.hover : "transparent"
    implicitHeight: detail ? 56 : 44
    radius: Metrics.radiusMenu

    Keys.onDownPressed: nextItemInFocusChain(true)?.forceActiveFocus(Qt.TabFocusReason)
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()
    Keys.onUpPressed: nextItemInFocusChain(false)?.forceActiveFocus(Qt.BacktabFocusReason)

    Behavior on color {
        ColorAnimation {
            duration: Motion.fast
        }
    }

    ChatAvatar {
        id: avatar

        anchors.verticalCenter: parent.verticalCenter
        online: root.online
        size: root.detail ? 36 : 28
        uid: root.uid
        x: Metrics.space2
    }

    // The two lines around the middle, and what goes at the end of each one in line with it.
    Item {
        anchors.left: avatar.right
        anchors.leftMargin: Metrics.space3
        anchors.right: parent.right
        anchors.rightMargin: Metrics.space3
        anchors.verticalCenter: parent.verticalCenter
        height: name.height + (root.detail ? below.height + 2 : 0)

        Label {
            id: name

            font.weight: root.unread || root.selected ? Font.DemiBold : Font.Normal
            text: Chat.nick(root.uid)
            width: Math.max(0, Math.min(implicitWidth, parent.width - tag.width - when.width - Metrics.space3))
        }

        // Two people can have the same name.
        Label {
            id: tag

            anchors.baseline: name.baseline
            anchors.left: name.right
            anchors.leftMargin: root.uid ? 3 : 0
            color: Colors.textFaint
            font.pixelSize: Typography.small
            text: Chat.tag(root.uid)
        }

        Label {
            id: when

            anchors.baseline: name.baseline
            anchors.right: parent.right
            color: Colors.textFaint
            font.pixelSize: Typography.small
            text: root.time
        }

        Label {
            id: below

            anchors.top: name.bottom
            anchors.topMargin: 2
            color: root.unread ? Colors.text : Colors.textMuted
            font.pixelSize: Typography.small
            text: root.detail
            visible: text !== ""
            width: parent.width - (count.visible ? count.width + Metrics.space2 : 0)
        }

        Rectangle {
            id: count

            anchors.right: parent.right
            anchors.verticalCenter: below.verticalCenter
            color: Colors.accent
            height: 18
            radius: 9
            scale: root.unread > 0 ? 1 : 0
            visible: scale > 0
            width: Math.max(18, number.implicitWidth + 10)

            Behavior on scale {
                Glide {}
            }

            Label {
                id: number

                anchors.centerIn: parent
                color: Colors.accentText
                font.pixelSize: Typography.small - 1
                font.weight: Font.DemiBold
                text: root.unread > 99 ? "99+" : root.unread
            }
        }
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        hoverEnabled: true

        onClicked: root.clicked()
    }
}
