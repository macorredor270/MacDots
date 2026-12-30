import QtQuick
import qs.theme

Item {
    property string name
    property int size: Metrics.icon

    implicitHeight: size
    implicitWidth: size

    Image {
        anchors.fill: parent
        asynchronous: true
        fillMode: Image.PreserveAspectFit
        source: parent.name ? Qt.resolvedUrl(`../assets/icons/${parent.name}.svg`) : ""
        // Twice the size, for screens with scaling.
        sourceSize: Qt.size(parent.size * 2, parent.size * 2)
    }
}
