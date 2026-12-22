import QtQuick
import Quickshell
import qs.theme

PopupWindow {
    id: root

    property string text
    property bool shown

    anchor.edges: Edges.Bottom
    anchor.gravity: Edges.Bottom
    anchor.margins.bottom: -Metrics.space2
    color: "transparent"
    implicitHeight: label.implicitHeight + Metrics.space3
    implicitWidth: label.implicitWidth + Metrics.space3 * 2

    onShownChanged: {
        if (shown && text)
            delay.start();
        else
            delay.stop();
        visible = false;
    }

    Timer {
        id: delay

        interval: 500
        onTriggered: root.visible = true
    }

    Rectangle {
        anchors.fill: parent
        border.color: Colors.border
        color: Colors.card
        radius: Metrics.radiusSmall

        Label {
            id: label

            anchors.centerIn: parent
            font.pixelSize: Typography.small
            text: root.text
        }
    }
}
