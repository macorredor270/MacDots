import QtQuick

// Whether the window this is in has something on the screen since it was last shown.
// Making its surface takes a few frames: an animation that does not wait for it loses its first half.
Item {
    id: root

    required property bool shown
    property bool drawn

    onShownChanged: drawn = false

    Connections {
        function onFrameSwapped(): void {
            root.drawn = true;
        }

        enabled: root.shown && !root.drawn
        target: root.Window.window
    }

    // Whatever happens, what was opened is seen.
    Timer {
        interval: 120
        running: root.shown && !root.drawn

        onTriggered: root.drawn = true
    }
}
