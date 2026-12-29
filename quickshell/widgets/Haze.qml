import QtQuick
import QtQuick.Effects

// A picture so blurred that only its light is left.
// A quarter of the size: it looks the same and costs a sixteenth.
Item {
    id: root

    property alias source: small.source
    // It has no effects: there a tiny picture, stretched, is the closest there is.
    readonly property bool plain: GraphicsInfo.api === GraphicsInfo.Software
    readonly property bool ready: small.status === Image.Ready

    Item {
        anchors.centerIn: parent
        height: Math.ceil(root.height / 4)
        // The blur fades towards the edges of the picture.
        scale: 4.16
        width: Math.ceil(root.width / 4)

        Image {
            id: small

            anchors.fill: parent
            asynchronous: true
            fillMode: Image.PreserveAspectCrop
            sourceSize: root.plain ? Qt.size(48, 27) : Qt.size(480, 270)
            visible: root.plain
        }

        MultiEffect {
            anchors.fill: parent
            autoPaddingEnabled: false
            blur: 1
            blurEnabled: true
            blurMax: 16
            source: small
            visible: !root.plain
        }
    }
}
