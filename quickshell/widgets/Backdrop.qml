import QtQuick
import qs.theme

// The wallpaper reduced to its light, dark enough to read on it. Another one comes in over the last.
Item {
    id: root

    required property url source
    // Without the blur, as on the lock screen.
    property bool sharp

    Rectangle {
        anchors.fill: parent
        color: Colors.window
    }

    Haze {
        id: last

        anchors.fill: parent
    }

    Haze {
        id: now

        anchors.fill: parent
        opacity: 0
        source: root.source

        onReadyChanged: {
            if (ready)
                enter.restart();
            else
                opacity = 0;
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
        anchors.fill: parent
        asynchronous: true
        fillMode: Image.PreserveAspectCrop
        opacity: root.sharp ? 1 : 0
        retainWhileLoading: true
        source: root.source
        sourceSize: Qt.size(root.width, root.height)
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
