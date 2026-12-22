import QtQuick
import qs.services
import qs.theme
import qs.widgets

Rectangle {
    id: root

    required property string path
    required property string name
    readonly property bool current: Macd.wallpaper === path

    function choose(): void {
        Macd.send("set_wallpaper", {
            path
        });
    }

    Accessible.name: name
    Accessible.role: Accessible.Button
    Accessible.onPressAction: choose()
    activeFocusOnTab: true
    border.color: current ? Colors.action : activeFocus ? Colors.borderStrong : Colors.border
    color: mouse.containsMouse ? Colors.hover : Colors.subtle
    radius: Metrics.radius

    Keys.onReturnPressed: choose()
    Keys.onSpacePressed: choose()

    Image {
        asynchronous: true
        fillMode: Image.PreserveAspectCrop
        // Names can have "#", "%" or "?", which mean something else in an address.
        source: `file://${root.path.split("/").map(encodeURIComponent).join("/")}`
        sourceSize.width: 320

        anchors {
            bottom: label.top
            bottomMargin: Metrics.space2
            left: parent.left
            margins: Metrics.space2
            right: parent.right
            top: parent.top
        }
    }

    Label {
        id: label

        color: root.current ? Colors.text : Colors.textMuted
        font.pixelSize: Typography.small
        text: root.name

        anchors {
            bottom: parent.bottom
            left: parent.left
            margins: Metrics.space2
            right: badge.left
        }
    }

    Label {
        id: badge

        color: Colors.accent
        font.pixelSize: Typography.caption
        text: root.current ? I18n.tr("wallpapers.active") : ""

        anchors {
            bottom: parent.bottom
            margins: Metrics.space2
            right: parent.right
        }
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        hoverEnabled: true

        onClicked: root.choose()
    }
}
