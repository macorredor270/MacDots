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
    color: Colors.control

    Image {
        anchors.fill: parent
        asynchronous: true
        fillMode: Image.PreserveAspectCrop
        // Names can have "#", "%" or "?", which mean something else in an address.
        source: Units.address(root.path)
        sourceSize.width: 480
    }

    // The name, only of the one pointed at.
    Rectangle {
        color: Colors.window
        height: Metrics.control
        visible: mouse.containsMouse || root.selected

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

    // The dark line inside keeps it visible on an image of the same colour.
    Rectangle {
        anchors.fill: parent
        border.color: root.selected ? Colors.text : Colors.accent
        border.width: 3
        color: "transparent"
        visible: root.current || root.selected

        Rectangle {
            anchors.fill: parent
            anchors.margins: 3
            border.color: Colors.window
            color: "transparent"
        }
    }

    Rectangle {
        anchors.margins: 3
        anchors.right: parent.right
        anchors.top: parent.top
        color: Colors.accent
        height: 24
        visible: root.current
        width: height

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
