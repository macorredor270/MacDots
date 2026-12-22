import QtQuick
import qs.theme
import qs.widgets

Card {
    default property alias content: row.data
    property alias spacing: row.spacing

    color: Colors.surface
    implicitHeight: Metrics.barHeight
    implicitWidth: row.implicitWidth + Metrics.space1 * 2
    radius: Metrics.radius

    Row {
        id: row

        anchors.centerIn: parent
        spacing: Metrics.space1
    }
}
