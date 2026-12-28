import QtQuick
import qs.services
import qs.theme
import qs.widgets

Rectangle {
    id: root

    required property var modelData
    required property int index

    Accessible.name: modelData.detail ? `${modelData.text}, ${modelData.detail}` : modelData.text
    Accessible.role: Accessible.Button
    Accessible.onPressAction: Home.run(modelData)
    color: mouse.pressed ? Colors.pressed : ListView.isCurrentItem ? Colors.control : "transparent"
    radius: Metrics.radiusControl

    Item {
        id: picture

        readonly property bool drawn: !root.modelData.image && !!root.modelData.icon

        anchors.verticalCenter: parent.verticalCenter
        height: 24
        visible: Boolean(root.modelData.image || root.modelData.icon)
        width: visible ? 24 : 0
        x: Metrics.space2

        Image {
            anchors.fill: parent
            asynchronous: true
            source: root.modelData.image ?? ""
            sourceSize: Qt.size(48, 48)
            visible: !picture.drawn
        }

        Icon {
            anchors.centerIn: parent
            name: root.modelData.icon ?? ""
            visible: picture.drawn
        }
    }

    Label {
        id: name

        text: root.modelData.text
        width: Math.min(implicitWidth, detail.x - x - Metrics.space3)

        anchors {
            left: picture.right
            leftMargin: picture.visible ? Metrics.space3 : 0
            verticalCenter: parent.verticalCenter
        }
    }

    // All in one column at the right: it is read down, not across.
    Label {
        id: detail

        anchors.verticalCenter: parent.verticalCenter
        color: Colors.textMuted
        font.pixelSize: Typography.small
        text: root.modelData.detail ?? ""
        width: Math.min(implicitWidth, 200)
        x: parent.width - width - Metrics.space2
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        hoverEnabled: true

        onClicked: Home.run(root.modelData)
        onPositionChanged: event => root.ListView.view.point(root.index, mapToItem(null, event.x, event.y))
    }
}
