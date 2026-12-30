import QtQuick
import qs.theme

// One scene at a time: the old one leaves before the new one comes in from the side it is on.
Loader {
    id: root

    required property url wanted
    // 1 when going on, -1 when going back.
    property int way: 1
    property real away

    transform: Shift {
        along: root.away
    }

    Component.onCompleted: source = wanted
    onLoaded: Qt.callLater(() => {
        if (!leave.running && root.status === Loader.Ready)
            arrive.restart();
    })
    onWantedChanged: {
        if (status === Loader.Null)
            return;
        arrive.stop();
        leave.restart();
    }

    SequentialAnimation {
        id: leave

        ParallelAnimation {
            NumberAnimation {
                duration: Motion.windowClose
                easing.type: Easing.InQuad
                property: "opacity"
                target: root
                to: 0
            }

            NumberAnimation {
                duration: Motion.windowClose
                easing.type: Easing.InQuad
                property: "away"
                target: root
                to: -root.way * Motion.sceneSlide / 2
            }
        }

        ScriptAction {
            script: root.source = root.wanted
        }
    }

    ParallelAnimation {
        id: arrive

        Glide {
            duration: Motion.scene
            from: 0
            property: "opacity"
            target: root
            to: 1
        }

        Glide {
            duration: Motion.scene
            from: root.way * Motion.sceneSlide
            property: "away"
            target: root
            to: 0
        }
    }
}
