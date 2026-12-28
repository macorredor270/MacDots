import QtQuick
import QtQuick.Templates as T
import qs.theme

// A button that opens a menu under it.
IconButton {
    id: root

    default property alias rows: menu.rows

    function close(): void {
        menu.close();
    }

    active: menu.visible

    Keys.onDownPressed: menu.open()
    onClicked: menu.open()

    Menu {
        id: menu

        transformOrigin: T.Popup.TopRight

        x: root.width - width
        y: root.height + Metrics.space1
    }
}
