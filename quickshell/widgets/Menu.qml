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
    height: Math.min(contentHeight + padding * 2, (parent?.Window.height ?? 0) - margins * 2)
    margins: Metrics.space2
    // Takes the click outside: on its own button it would open it again, and on another thing it would press it.
    modal: true
    padding: Metrics.space1
    width: 260

    background: Card {}
    contentItem: Flickable {
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        contentHeight: column.height
        focus: true

        // From here on the rows pass it to each other.
        Keys.onDownPressed: column.children.find(row => row.visible && row.activeFocusOnTab)?.forceActiveFocus(Qt.TabFocusReason)

        Column {
            id: column

            width: parent.width
        }
    }
    enter: Transition {
        NumberAnimation {
            duration: Motion.fast
            from: 0
            property: "opacity"
            to: 1
        }
    }
}
