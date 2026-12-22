import QtQuick
import qs.theme

Rectangle {
    id: root

    required property string text
    property string meta
    property string icon
    property string fontFamily: Typography.family
    property string trailingIcon
    property bool marked
    property bool selected
    // The mark of a row without an icon.
    property bool dotted: true

    signal clicked

    Accessible.name: meta ? `${text}, ${meta}` : text
    Accessible.role: Accessible.Button
    Accessible.onPressAction: clicked()
    activeFocusOnTab: true
    border.color: activeFocus ? Colors.borderStrong : "transparent"
    color: mouse.pressed ? Colors.pressed : mouse.containsMouse || selected ? Colors.hover : "transparent"
    implicitHeight: 32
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

        Rectangle {
            anchors.verticalCenter: parent.verticalCenter
            color: root.marked ? Colors.positive : Colors.textFaint
            height: 6
            radius: 3
            visible: root.icon === "" && (root.dotted || root.marked)
            width: 6
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            color: root.marked || root.icon !== "" || mouse.containsMouse ? Colors.text : Colors.textMuted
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

        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: root.trailingIcon
            opacity: 0.5
            size: 12
            visible: root.trailingIcon !== ""
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            color: Colors.textFaint
            font.pixelSize: Typography.caption
            text: root.meta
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
