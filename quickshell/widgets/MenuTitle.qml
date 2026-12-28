import QtQuick
import qs.theme

// Name of a part of a menu; the parts after the first have a line above.
Item {
    id: root

    required property string text
    property bool first

    implicitHeight: label.y + label.height
    width: parent?.width ?? 0

    Separator {
        visible: !root.first
        width: parent.width
        y: Metrics.space1
    }

    Label {
        id: label

        color: Colors.textMuted
        font.pixelSize: Typography.small
        height: root.text ? 24 : 0
        text: root.text
        x: Metrics.space2
        y: root.first ? 0 : Metrics.space2
    }
}
