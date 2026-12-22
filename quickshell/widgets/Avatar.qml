import QtQuick
import qs.theme

// A round picture or, without one, the initial of the name.
Item {
    id: root

    required property string name
    property int size: 32
    property url source

    implicitHeight: size
    implicitWidth: size

    Rectangle {
        anchors.fill: parent
        border.color: Colors.borderStrong
        color: Colors.card
        radius: width / 2
        visible: picture.status !== Image.Ready

        Label {
            anchors.centerIn: parent
            font.pixelSize: Math.round(root.size * 0.42)
            font.weight: Font.DemiBold
            text: root.name.slice(0, 1).toUpperCase()
        }
    }

    // Only to know its size and whether it can be read.
    Image {
        id: picture

        asynchronous: true
        source: root.source
        visible: false
    }

    // The software renderer has no masks. Twice the size: smoother when it shrinks.
    Canvas {
        id: canvas

        function load(): void {
            if (available && root.source.toString())
                loadImage(root.source);
        }

        height: root.size * 2
        scale: 0.5
        transformOrigin: Item.TopLeft
        visible: picture.status === Image.Ready
        width: root.size * 2

        onAvailableChanged: load()
        onImageLoaded: requestPaint()
        onPaint: {
            const context = getContext("2d");
            context.reset();
            if (picture.status !== Image.Ready || !isImageLoaded(root.source))
                return;
            context.beginPath();
            context.arc(width / 2, height / 2, width / 2, 0, 2 * Math.PI);
            context.clip();
            const scale = Math.max(width / picture.implicitWidth, height / picture.implicitHeight);
            const drawn = Qt.size(picture.implicitWidth * scale, picture.implicitHeight * scale);
            context.drawImage(root.source, (width - drawn.width) / 2, (height - drawn.height) / 2, drawn.width, drawn.height);
        }
        onVisibleChanged: requestPaint()
    }

    onSourceChanged: canvas.load()
}
