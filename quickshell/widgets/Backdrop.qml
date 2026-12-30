import QtQuick
import qs.theme

// The wallpaper reduced to its light, dark enough to read on it. Another one comes in over the last.
Item {
    id: root

    required property url source
    // Without the blur, as on the lock screen.
    property bool sharp
    readonly property bool coveredBySharp: sharpImage.visible && sharpImage.opacity >= 1 && sharpImage.status === Image.Ready

    Rectangle {
        anchors.fill: parent
        color: Colors.window
    }

    Haze {
        id: last

        anchors.fill: parent
        visible: !root.coveredBySharp && now.opacity < 1
    }

    Haze {
        id: now

        anchors.fill: parent
        opacity: 0
        source: root.source
        visible: !root.coveredBySharp

        onReadyChanged: {
            if (ready)
                enter.restart();
            else
                opacity = 0;
        }
        onSourceChanged: {
            if (ready && opacity < 1)
                enter.restart();
        }
    }

    SequentialAnimation {
        id: enter

        Glide {
            duration: last.ready ? Motion.scene : 0
            easing.type: Easing.InOutQuad
            property: "opacity"
            target: now
            to: 1
        }

        ScriptAction {
            script: last.source = now.source
        }
    }

    Image {
        id: sharpImage

        anchors.fill: parent
        asynchronous: true
        fillMode: Image.PreserveAspectCrop
        opacity: root.sharp ? 1 : 0
        retainWhileLoading: true
        source: opacity > 0 ? root.source : ""
        sourceSize: root.width > 0 && root.height > 0 ? Qt.size(root.width, root.height) : undefined
        visible: opacity > 0

        Behavior on opacity {
            Glide {
                duration: Motion.scene
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        color: Colors.window
        opacity: root.sharp ? 0.3 : 0.76

        Behavior on opacity {
            Glide {
                duration: Motion.scene
            }
        }
    }
}
