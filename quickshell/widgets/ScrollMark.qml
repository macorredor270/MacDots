import QtQuick
import qs.theme

// Native edge-hugging interactive scrollbar clamped strictly inside the view limits.
Item {
    id: root

    required property Flickable view
    // Container whose right edge this indicator hugs (defaults to the Flickable itself).
    property Item edge: view
    property real insetY: Metrics.space2

    readonly property real baseY: parent === view ? 0 : view.y
    readonly property real trackHeight: Math.max(0, view.height - insetY * 2)
    readonly property real ratio: Math.min(1, Math.max(0, view.visibleArea.heightRatio))
    readonly property real maxPos: Math.max(0.001, 1 - ratio)
    readonly property real progress: Math.min(1, Math.max(0, view.visibleArea.yPosition / maxPos))
    readonly property real thumbHeight: Math.min(trackHeight, Math.max(Metrics.control, Math.round(trackHeight * ratio)))
    readonly property real travel: Math.max(1, trackHeight - thumbHeight)

    function scrollToPointer(pointerY: real): void {
        const maxContentY = Math.max(0, view.contentHeight - view.height);
        if (maxContentY <= 0)
            return;
        const clamped = Math.min(1, Math.max(0, (pointerY - thumbHeight / 2) / travel));
        view.contentY = Math.round(view.originY + clamped * maxContentY);
    }

    anchors.right: edge.right
    height: trackHeight
    visible: view.contentHeight > view.height + 1 && trackHeight > 0
    width: 10
    y: Math.round(baseY + insetY)
    z: 10

    Rectangle {
        id: thumb

        anchors.right: parent.right
        anchors.rightMargin: 2
        color: Colors.text
        height: root.thumbHeight
        opacity: drag.pressed ? 0.52 : drag.containsMouse || root.view.moving ? 0.36 : 0.18
        radius: width / 2
        width: drag.containsMouse || drag.pressed ? 5 : 3
        y: Math.round(root.travel * root.progress)

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.fast
            }
        }

        Behavior on width {
            NumberAnimation {
                duration: Motion.fast
            }
        }
    }

    MouseArea {
        id: drag

        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        hoverEnabled: true

        onPositionChanged: event => {
            if (pressed)
                root.scrollToPointer(event.y);
        }
        onPressed: event => root.scrollToPointer(event.y)
    }
}
