import QtQuick
import QtQuick.Layouts
import qs.theme
import qs.widgets

Rectangle {
    id: root

    required property string title
    required property real percent
    default property alias content: column.data

    Layout.fillHeight: true
    Layout.fillWidth: true
    border.color: Colors.border
    color: Colors.subtle
    implicitHeight: column.implicitHeight + Metrics.space3 * 2
    radius: Metrics.radius

    ColumnLayout {
        id: column

        anchors.fill: parent
        anchors.margins: Metrics.space3
        spacing: Metrics.space2

        RowLayout {
            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: root.title
            }

            Label {
                color: Colors.level(root.percent, 75, 90)
                font.pixelSize: Typography.title
                font.weight: Font.DemiBold
                text: `${Math.round(root.percent)}%`
            }
        }
    }
}
