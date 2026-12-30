import QtQuick
import qs.theme

// One page at a time: the new one comes in from where it is in the list.
Loader {
    id: root

    property bool sideways
    // 1 comes from below or from the right; -1, from the other side.
    property int way: 1
    property real away

    transform: Shift {
        along: root.sideways ? root.away * root.way : 0
        down: root.sideways ? 0 : root.away * root.way
    }

    onLoaded: {
        opacity = 0;
        // After the frame that builds it, which is the slow one.
        Qt.callLater(() => {
            if (root.status === Loader.Ready)
                arrive.restart();
        });
    }
    onSourceChanged: {
        arrive.stop();
        opacity = 0;
    }

    ParallelAnimation {
        id: arrive

        NumberAnimation {
            duration: Motion.pageSwitch
            easing.type: Motion.pageEasing
            property: "opacity"
            target: root
            to: 1
        }

        NumberAnimation {
            duration: Motion.pageSwitch
            easing.type: Motion.pageEasing
            from: Motion.pageSlideY
            property: "away"
            target: root
            to: 0
        }
    }
}
