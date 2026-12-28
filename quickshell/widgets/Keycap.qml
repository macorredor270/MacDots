import QtQuick
import qs.theme

// Keys to press, drawn like one.
Rectangle {
    id: root

    property alias text: label.text

    color: Colors.control
    implicitHeight: 24
    implicitWidth: label.implicitWidth + Metrics.space2 * 2
    radius: Metrics.radiusControl

    Label {
        id: label

        anchors.centerIn: parent
        color: Colors.textMuted
        font.family: Typography.mono
        font.pixelSize: Typography.small
    }
}
