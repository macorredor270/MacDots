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
        border.color: Colors.outline
        color: Colors.raised
        radius: width / 2
        visible: picture.status !== Image.Ready

        Label {
            anchors.centerIn: parent
            font.pixelSize: Math.round(root.size * 0.42)
            font.weight: Font.DemiBold
            text: (Array.from(root.name)[0] ?? "").toUpperCase()
        }
    }

    // Only to know its size and whether it can be read.
    Image {
        id: picture

        asynchronous: true
        cache: false
        source: root.visible ? root.source : ""
        sourceSize: Qt.size(root.size * 2, root.size * 2)
        visible: false
    }

    // The software renderer has no masks. Twice the size: smoother when it shrinks.
    Canvas {
        id: canvas

        property string loadedUrl: ""

        function sync(): void {
            const wanted = root.visible ? root.source.toString() : "";
            if (loadedUrl && loadedUrl !== wanted) {
                if (available)
                    unloadImage(loadedUrl);
                loadedUrl = "";
            }
            if (available && wanted && loadedUrl !== wanted) {
                loadedUrl = wanted;
                loadImage(wanted);
            }
        }

        height: root.size * 2
        scale: 0.5
        transformOrigin: Item.TopLeft
        visible: root.visible && picture.status === Image.Ready
        width: root.size * 2

        Component.onDestruction: {
            if (loadedUrl && available)
                unloadImage(loadedUrl);
            loadedUrl = "";
        }
        onAvailableChanged: sync()
        onImageLoaded: requestPaint()
        onPaint: {
            const context = getContext("2d");
            context.reset();
            const wanted = root.source.toString();
            if (!wanted || picture.status !== Image.Ready || picture.implicitWidth <= 0 || picture.implicitHeight <= 0 || !isImageLoaded(wanted))
                return;
            context.beginPath();
            context.arc(width / 2, height / 2, width / 2, 0, 2 * Math.PI);
            context.clip();
            const scale = Math.max(width / picture.implicitWidth, height / picture.implicitHeight);
            const drawn = Qt.size(picture.implicitWidth * scale, picture.implicitHeight * scale);
            context.drawImage(wanted, (width - drawn.width) / 2, (height - drawn.height) / 2, drawn.width, drawn.height);
        }
        onVisibleChanged: {
            sync();
            if (visible)
                requestPaint();
        }
    }

    onSourceChanged: canvas.sync()
    onVisibleChanged: canvas.sync()
}
