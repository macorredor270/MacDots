import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// A person, or the channel, with a second line if there is something to say.
Rectangle {
    id: root

    required property string uid
    property string detail
    property string time
    property int unread
    property bool selected
    readonly property bool online: Chat.info.online.includes(uid)

    signal clicked

    Accessible.name: unread ? `${Chat.name(uid)}, ${unread}` : Chat.name(uid)
    Accessible.role: Accessible.Button
    Accessible.onPressAction: clicked()
    activeFocusOnTab: true
    border.color: activeFocus ? Colors.borderStrong : "transparent"
    color: mouse.pressed ? Colors.pressed : mouse.containsMouse || selected ? Colors.hover : "transparent"
    implicitHeight: detail ? 50 : 40
    radius: Metrics.radiusSmall

    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: Metrics.space2
        anchors.rightMargin: Metrics.space2
        spacing: Metrics.space2 + 2

        ChatAvatar {
            online: root.online
            size: root.detail ? 34 : 28
            uid: root.uid
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 1

            Label {
                Layout.fillWidth: true
                font.weight: root.detail ? Font.DemiBold : Font.Medium
                text: Chat.name(root.uid)
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.pixelSize: Typography.small
                font.weight: Font.Normal
                text: root.detail
                visible: text !== ""
            }
        }

        ColumnLayout {
            spacing: 2

            Label {
                Layout.alignment: Qt.AlignRight
                color: Colors.textFaint
                font.pixelSize: Typography.caption
                text: root.time
                visible: text !== ""
            }

            Rectangle {
                Layout.alignment: Qt.AlignRight
                color: Colors.action
                implicitHeight: 16
                implicitWidth: Math.max(16, count.implicitWidth + 8)
                radius: 8
                visible: root.unread > 0

                Label {
                    id: count

                    anchors.centerIn: parent
                    color: Colors.actionText
                    font.pixelSize: Typography.caption
                    text: root.unread > 99 ? "99+" : root.unread
                }
            }
        }
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        hoverEnabled: true

        onClicked: root.clicked()
    }
}
