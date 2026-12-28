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
    color: mouse.pressed ? Colors.pressed : "transparent"
    radius: Metrics.radiusControl

    Item {
        id: picture

        readonly property bool hasPreview: Boolean(root.modelData.preview)
        readonly property bool drawn: !hasPreview && !root.modelData.image && !!root.modelData.icon

        anchors.verticalCenter: parent.verticalCenter
        height: hasPreview ? 30 : 24
        visible: Boolean(hasPreview || root.modelData.image || root.modelData.icon)
        width: hasPreview ? 50 : visible ? 24 : 0
        x: Metrics.space2

        Rectangle {
            anchors.fill: parent
            border.color: picture.hasPreview ? Colors.line : "transparent"
            border.width: picture.hasPreview ? 1 : 0
            color: picture.hasPreview ? Colors.window : Colors.hover
            radius: Metrics.radiusControl
            visible: picture.hasPreview || picture.drawn
        }

        Image {
            anchors.fill: parent
            anchors.margins: picture.hasPreview ? 2 : 0
            asynchronous: true
            fillMode: Image.PreserveAspectFit
            source: picture.hasPreview ? root.modelData.preview : (root.modelData.image ?? "")
            sourceSize: picture.hasPreview ? Qt.size(100, 60) : Qt.size(48, 48)
            visible: !picture.drawn
        }

        Icon {
            anchors.centerIn: parent
            name: root.modelData.icon ?? ""
            opacity: root.ListView.isCurrentItem ? 1 : 0.85
            visible: picture.drawn
        }
    }

    Label {
        id: name

        font.weight: root.ListView.isCurrentItem ? Font.DemiBold : Font.Normal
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
        x: parent.width - width - Metrics.space3
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        hoverEnabled: true

        onClicked: Home.run(root.modelData)
        onPositionChanged: event => root.ListView.view.point(root.index, mapToItem(null, event.x, event.y))
    }
}
