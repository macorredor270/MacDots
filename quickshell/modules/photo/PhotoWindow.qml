import QtQuick
import Quickshell
import qs.services
import qs.theme

LazyLoader {
    id: root

    // The window that asked for it.
    property var owner: null

    active: Windows.current === "photo"

    FloatingWindow {
        color: Colors.window
        implicitHeight: 470
        implicitWidth: 380
        // Without room to change size, the compositor treats it as a dialog.
        maximumSize: Qt.size(380, 470)
        minimumSize: Qt.size(380, 470)
        parentWindow: root.owner
        title: I18n.tr("lock.face")

        onVisibleChanged: {
            if (!visible && Windows.current === "photo")
                Windows.back();
        }

        Crop {
            anchors.fill: parent
            path: Windows.photo

            onClosed: Windows.back()
            onSaved: (x, y, side) => {
                Macd.send("set_face", {
                    path,
                    x,
                    y,
                    side
                });
                Windows.back();
            }
        }
    }
}
