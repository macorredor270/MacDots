import QtQuick
import QtQuick.Layouts
import qs.theme
import qs.widgets

ColumnLayout {
    id: root

    default property alias content: rows.data
    property alias title: heading.text

    Layout.fillWidth: true
    spacing: Metrics.space2

    Label {
        id: heading

        color: Colors.textMuted
        font.pixelSize: Typography.small
        visible: text !== ""
    }

    Rectangle {
        Layout.fillWidth: true
        border.color: Colors.border
        color: Colors.subtle
        implicitHeight: rows.implicitHeight + Metrics.space3 * 2
        radius: Metrics.radius

        ColumnLayout {
            id: rows

            anchors.fill: parent
            anchors.margins: Metrics.space3
            spacing: Metrics.space4
        }
    }
}
