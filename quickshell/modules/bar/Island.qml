import QtQuick
import qs.theme

Rectangle {
    default property alias content: row.data
    property alias spacing: row.spacing

    border.color: Colors.line
    color: Colors.window
    implicitHeight: Metrics.barHeight
    implicitWidth: row.implicitWidth + Metrics.space1 * 2
    radius: Metrics.radiusMenu

    Row {
        id: row

        anchors.centerIn: parent
        spacing: Metrics.space1
    }
}
