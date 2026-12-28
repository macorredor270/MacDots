import QtQuick
import qs.services
import qs.theme
import qs.widgets

Item {
    id: root

    required property var modelData
    required property int index
    required property string fontFamily
    readonly property bool current: ListView.isCurrentItem

    Accessible.name: modelData.detail ? `${modelData.text}, ${modelData.detail}` : modelData.text
    Accessible.role: Accessible.Button
    Accessible.onPressAction: Home.run(modelData)

    Item {
        id: picture

        readonly property bool drawn: !root.modelData.image && !!root.modelData.icon

        anchors.verticalCenter: parent.verticalCenter
        height: 32
        visible: Boolean(root.modelData.image || root.modelData.icon)
        width: visible ? 32 : 0
        x: Metrics.space4

        Image {
            anchors.fill: parent
            asynchronous: true
            source: root.modelData.image ?? ""
            sourceSize: Qt.size(64, 64)
            visible: !picture.drawn
        }

        Icon {
            anchors.centerIn: parent
            name: root.modelData.icon ?? ""
            size: 24
            visible: picture.drawn
        }
    }

    Label {
        id: name

        anchors.left: picture.right
        anchors.leftMargin: picture.visible ? Metrics.space4 : 0
        anchors.verticalCenter: parent.verticalCenter
        font.family: root.fontFamily
        font.pixelSize: Typography.display
        // The least that can be read on a white picture.
        opacity: root.current ? 1 : 0.9
        text: root.modelData.text
        width: Math.min(implicitWidth, root.width - x - (detail.visible ? detail.width + Metrics.space3 : 0))
    }

    Label {
        id: detail

        anchors.baseline: name.baseline
        anchors.left: name.right
        anchors.leftMargin: Metrics.space3
        opacity: name.opacity
        text: root.modelData.detail ?? ""
        visible: text !== ""
        width: Math.min(implicitWidth, 260)
    }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true

        onClicked: Home.run(root.modelData)
        onPositionChanged: event => root.ListView.view.point(root.index, mapToItem(null, event.x, event.y))
    }
}
