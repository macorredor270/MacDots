import QtQuick
import qs.theme

// Of a menu or, with `ruled`, of a list inside a window.
Item {
    id: root

    required property string text
    property string meta
    property string icon
    property string fontFamily: Typography.family
    property list<string> trailingIcons
    property bool marked
    property bool selected
    // Off where a `Highlight` marks the selected one.
    property bool backdrop: true
    // Pointed with the keyboard from outside, by a list that keeps the focus.
    property bool current
    // Rows without an icon keep a place for the check, so their names line up.
    property bool markable: true
    property bool ruled

    signal clicked

    Accessible.name: meta ? `${text}, ${meta}` : text
    Accessible.role: Accessible.Button
    Accessible.onPressAction: {
        if (enabled)
            clicked();
    }
    activeFocusOnTab: true
    implicitHeight: ruled ? Metrics.row : 32
    opacity: enabled ? 1 : 0.5

    Keys.onDownPressed: nextItemInFocusChain(true)?.forceActiveFocus(Qt.TabFocusReason)
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()
    Keys.onUpPressed: nextItemInFocusChain(false)?.forceActiveFocus(Qt.BacktabFocusReason)

    // In a window the names line up with the rest of the page, and only the highlight sticks out.
    Rectangle {
        anchors.fill: parent
        anchors.leftMargin: root.ruled ? -Metrics.space2 : 0
        anchors.rightMargin: anchors.leftMargin
        border.color: root.activeFocus ? Colors.accent : "transparent"
        border.width: 2
        color: mouse.pressed ? Colors.pressed : root.selected && root.backdrop || root.current ? Colors.control : mouse.containsMouse ? Colors.hover : "transparent"
        radius: Metrics.radiusControl

        Behavior on color {
            ColorAnimation {
                duration: Motion.fast
            }
        }
    }

    Separator {
        visible: root.ruled
        width: parent.width
    }

    Row {
        spacing: Metrics.space2

        anchors {
            left: parent.left
            leftMargin: root.ruled ? 0 : Metrics.space2
            right: trailing.left
            rightMargin: Metrics.space2
            verticalCenter: parent.verticalCenter
        }

        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: root.icon
            opacity: root.selected ? 1 : 0.7

            Behavior on opacity {
                NumberAnimation {
                    duration: Motion.normal
                }
            }

            visible: root.icon !== ""
        }

        Item {
            anchors.verticalCenter: parent.verticalCenter
            height: Metrics.icon
            visible: root.icon === "" && !root.ruled && (root.markable || root.marked)
            width: Metrics.icon

            Icon {
                name: root.marked ? "check" : ""
                visible: root.marked
            }
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            font.family: root.fontFamily
            font.weight: root.selected ? Font.DemiBold : Font.Normal
            text: root.text
            width: Math.max(0, Math.min(implicitWidth, parent.width - x))
        }
    }

    Row {
        id: trailing

        spacing: Metrics.space2

        anchors {
            right: parent.right
            rightMargin: root.ruled ? 0 : Metrics.space2
            verticalCenter: parent.verticalCenter
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: root.meta
        }

        Repeater {
            model: root.trailingIcons

            Icon {
                required property string modelData

                anchors.verticalCenter: parent?.verticalCenter
                name: modelData
                opacity: 0.7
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
