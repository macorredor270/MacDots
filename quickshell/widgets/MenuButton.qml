import QtQuick
import QtQuick.Templates as T
import qs.theme

// A button of the header that opens a menu with `ListRow`s; each one closes it with `close()`.
IconButton {
    id: root

    default property alias rows: column.data

    function close(): void {
        menu.close();
    }

    active: menu.visible

    Keys.onDownPressed: menu.open()
    onClicked: menu.open()

    T.Popup {
        id: menu

        closePolicy: T.Popup.CloseOnEscape | T.Popup.CloseOnPressOutside
        focus: true
        height: Math.min(contentHeight + padding * 2, root.Window.height - margins * 2)
        margins: Metrics.space2
        padding: Metrics.space1
        width: 260
        x: root.width - width
        y: root.height + Metrics.space1

        contentHeight: column.height

        background: Card {}

        enter: Transition {
            NumberAnimation {
                duration: Motion.fast
                from: 0
                property: "opacity"
                to: 1
            }
        }

        contentItem: Flickable {
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            contentHeight: column.height
            focus: true

            // From here on the rows pass it to each other.
            Keys.onDownPressed: column.children.find(row => row.activeFocusOnTab)?.forceActiveFocus(Qt.TabFocusReason)

            Column {
                id: column

                width: parent.width
            }
        }
    }
}
