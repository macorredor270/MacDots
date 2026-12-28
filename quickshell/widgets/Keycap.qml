pragma ComponentBehavior: Bound
import QtQuick
import qs.theme

// Keys to press together, as "Super + D".
Row {
    id: root

    property string text

    Accessible.name: text
    Accessible.role: Accessible.StaticText
    spacing: Metrics.space1

    Repeater {
        model: root.text ? root.text.split(" + ") : []

        Rectangle {
            required property string modelData

            color: Colors.control
            height: 24
            radius: Metrics.radiusControl
            width: Math.max(height, label.implicitWidth + Metrics.space2 * 2)

            Label {
                id: label

                anchors.centerIn: parent
                color: Colors.textMuted
                font.family: Typography.mono
                font.pixelSize: Typography.small
                text: parent.modelData
            }
        }
    }
}
