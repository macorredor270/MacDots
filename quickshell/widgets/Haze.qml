import QtQuick
import QtQuick.Effects

// A picture so blurred that only its light is left.
// A quarter of the size: it looks the same and costs a sixteenth.
Item {
    id: root

    property alias source: small.source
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
            sourceSize: Qt.size(480, 270)
            visible: false
        }

        MultiEffect {
            anchors.fill: parent
            autoPaddingEnabled: false
            blur: 1
            blurEnabled: true
            blurMax: 16
            source: small
        }
    }
}
