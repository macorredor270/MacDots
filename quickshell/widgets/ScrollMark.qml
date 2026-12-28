import QtQuick
import qs.theme

// How much of a page or a list is in sight.
Rectangle {
    id: root

    required property Flickable view

    anchors.right: view.right
    anchors.rightMargin: Metrics.space1
    color: Colors.outline
    height: Math.max(Metrics.row, view.height * view.visibleArea.heightRatio)
    radius: width / 2
    visible: view.contentHeight > view.height
    width: 4
    y: view.y + (view.height - height) * view.visibleArea.yPosition / Math.max(0.001, 1 - view.visibleArea.heightRatio)
}
