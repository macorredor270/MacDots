import QtQuick
import qs.theme

// Keys to press, drawn like one.
Rectangle {
    id: root

    property alias text: label.text

    border.color: Colors.border
    color: Colors.field
    implicitHeight: 22
    implicitWidth: label.implicitWidth + Metrics.space2 * 2
    radius: Metrics.radiusSmall

    Label {
        id: label

        anchors.centerIn: parent
        color: Colors.textMuted
        font.family: Typography.mono
        font.pixelSize: Typography.caption
    }
}
