import QtQuick
import QtQuick.Templates as T
import qs.theme

// A menu of `ListRow`s; each one closes it with `close()`.
T.Popup {
    id: root

    default property alias rows: column.data

    function openAt(place: point): void {
        x = place.x;
        y = place.y;
        open();
    }

    closePolicy: T.Popup.CloseOnEscape | T.Popup.CloseOnPressOutside
    contentHeight: column.height
    focus: true
    height: Math.max(0, Math.min(contentHeight + padding * 2, (parent?.Window?.height ?? 400) - margins * 2))
    margins: Metrics.space2
    // Takes the click outside: on its own button it would open it again, and on another thing it would press it.
    modal: true
    padding: Metrics.space1
    transformOrigin: T.Popup.TopLeft
    width: 260

    background: Card {}
    contentItem: Flickable {
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        contentHeight: column.height
        focus: true

        // From here on the rows pass it to each other.
        Keys.onDownPressed: column.children.find(row => row.visible && row.activeFocusOnTab)?.forceActiveFocus(Qt.TabFocusReason)
        Keys.onUpPressed: [...column.children].reverse().find(row => row.visible && row.activeFocusOnTab)?.forceActiveFocus(Qt.BacktabFocusReason)

        Column {
            id: column

            width: parent.width
        }
    }
    enter: Transition {
        NumberAnimation {
            duration: Motion.fast
            easing.type: Motion.popoverEasing
            from: 0
            property: "opacity"
            to: 1
        }

        NumberAnimation {
            duration: Motion.popoverOpen
            easing.type: Motion.popoverEasing
            from: 0.94
            property: "scale"
            to: 1
        }
    }
    exit: Transition {
        NumberAnimation {
            duration: Motion.popoverClose
            easing.type: Motion.popoverEasing
            property: "opacity"
            to: 0
        }

        NumberAnimation {
            duration: Motion.popoverClose
            easing.type: Motion.popoverEasing
            property: "scale"
            to: 0.97
        }
    }
}
