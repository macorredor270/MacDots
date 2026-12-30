import QtQuick
import qs.theme

Rectangle {
    id: root

    required property string label
    property alias icon: image.name
    property alias iconSize: image.size
    // Optional coloured SVG that crossfades in on hover/press while keeping a neutral backdrop.
    property string hoverIcon: ""
    property bool active
    property bool filled
    readonly property bool showHoverIcon: hoverIcon !== "" && (mouse.containsMouse || active || mouse.pressed)

    signal clicked

    Accessible.name: label
    Accessible.role: Accessible.Button
    Accessible.onPressAction: {
        if (enabled)
            clicked();
    }
    activeFocusOnTab: true
    border.color: activeFocus ? Colors.accent : "transparent"
    border.width: 2
    color: filled ? Colors.text : mouse.pressed ? Colors.pressed : mouse.containsMouse || active ? Colors.control : "transparent"
    implicitHeight: Metrics.control
    implicitWidth: implicitHeight
    opacity: !enabled ? 0.4 : filled && mouse.containsMouse ? 0.88 : 1
    radius: filled ? height / 2 : Metrics.radiusControl

    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()

    scale: mouse.pressed ? 0.94 : 1

    Behavior on scale {
        Glide {
            duration: Motion.normal
        }
    }

    Behavior on color {
        ColorAnimation {
            duration: Motion.fast
        }
    }

    Icon {
        id: image

        anchors.centerIn: parent
        opacity: root.showHoverIcon ? 0 : root.filled || root.active || mouse.containsMouse ? 1 : 0.7

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.fast
            }
        }
    }

    Loader {
        active: root.hoverIcon !== ""
        anchors.centerIn: parent

        sourceComponent: Icon {
            name: root.hoverIcon
            opacity: root.showHoverIcon ? 1 : 0
            size: root.iconSize

            Behavior on opacity {
                NumberAnimation {
                    duration: Motion.fast
                }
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
