import QtQuick
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Rectangle {
    id: root

    required property string path
    required property string name
    required property bool current
    // The one the arrow keys are on.
    property bool selected

    signal chosen

    Accessible.name: current ? `${name}, ${I18n.tr("wallpapers.active")}` : name
    Accessible.role: Accessible.Button
    Accessible.onPressAction: chosen()
    clip: true
    color: Colors.control

    Image {
        anchors.fill: parent
        asynchronous: true
        cache: false
        fillMode: Image.PreserveAspectCrop
        mipmap: true
        // Names can have "#", "%" or "?", which mean something else in an address.
        source: Units.address(root.path)
        opacity: status === Image.Ready ? 1 : 0
        scale: mouse.containsMouse || root.selected ? 1.05 : 1
        sourceSize: Qt.size(480, 480)

        Behavior on opacity {
            Glide {}
        }

        Behavior on scale {
            Glide {}
        }
    }

    // The name, only of the one pointed at, over a soft dark scrim.
    Rectangle {
        color: Colors.scrim
        height: Metrics.control
        opacity: mouse.containsMouse || root.selected ? 1 : 0

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.fast
            }
        }

        anchors {
            bottom: parent.bottom
            left: parent.left
            right: parent.right
        }

        Label {
            anchors.fill: parent
            anchors.leftMargin: Metrics.space2
            anchors.rightMargin: Metrics.space2
            font.pixelSize: Typography.small
            text: root.name
        }
    }

    // Crisp accent ring for active wallpaper, subtle outline for keyboard focus.
    Rectangle {
        anchors.fill: parent
        border.color: root.current ? Colors.accent : Colors.outline
        border.width: 2
        color: "transparent"
        opacity: root.current || root.selected ? 1 : 0

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.normal
            }
        }

        Rectangle {
            anchors.fill: parent
            anchors.margins: 2
            border.color: Colors.window
            color: "transparent"
        }
    }

    Rectangle {
        anchors.margins: Metrics.space2
        anchors.right: parent.right
        anchors.top: parent.top
        color: Colors.accent
        height: 22
        radius: Metrics.radiusControl
        scale: root.current ? 1 : 0
        width: height

        Behavior on scale {
            Glide {}
        }

        Label {
            anchors.centerIn: parent
            color: Colors.accentText
            font.weight: Font.DemiBold
            text: "✓"
        }
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        hoverEnabled: true

        onClicked: root.chosen()
    }
}
