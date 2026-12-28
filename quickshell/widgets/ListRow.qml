import QtQuick
import qs.theme

Rectangle {
    id: root

    required property string text
    property string meta
    property string icon
    property string fontFamily: Typography.family
    property list<string> trailingIcons
    property bool marked
    property bool selected
    // Rows without an icon keep a place for the check, so their names line up.
    property bool markable: true

    signal clicked

    Accessible.name: meta ? `${text}, ${meta}` : text
    Accessible.role: Accessible.Button
    Accessible.onPressAction: clicked()
    activeFocusOnTab: true
    border.color: activeFocus ? Colors.borderStrong : "transparent"
    color: mouse.pressed ? Colors.pressed : mouse.containsMouse || selected ? Colors.hover : "transparent"
    implicitHeight: 28
    radius: Metrics.radiusSmall

    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()

    Row {
        spacing: Metrics.space2 + 2

        anchors {
            left: parent.left
            leftMargin: Metrics.space2
            right: trailing.left
            rightMargin: Metrics.space2
            verticalCenter: parent.verticalCenter
        }

        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: root.icon
            opacity: 0.75
            visible: root.icon !== ""
        }

        Item {
            anchors.verticalCenter: parent.verticalCenter
            height: Metrics.icon
            visible: root.icon === "" && (root.markable || root.marked)
            width: Metrics.icon

            Icon {
                name: "check"
                visible: root.marked
            }
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            color: root.marked || root.selected || root.icon !== "" || mouse.containsMouse ? Colors.text : Colors.textMuted
            font.family: root.fontFamily
            text: root.text
            width: Math.min(implicitWidth, parent.width - x)
        }
    }

    Row {
        id: trailing

        spacing: Metrics.space2

        anchors {
            right: parent.right
            rightMargin: Metrics.space2
            verticalCenter: parent.verticalCenter
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            color: Colors.textMuted
            font.pixelSize: Typography.caption
            text: root.meta
        }

        Repeater {
            model: root.trailingIcons

            Icon {
                required property string modelData

                anchors.verticalCenter: parent?.verticalCenter
                name: modelData
                opacity: 0.65
                size: 14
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
