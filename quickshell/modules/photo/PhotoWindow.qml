import QtQuick
import Quickshell
import qs.services
import qs.widgets

LazyLoader {
    active: Windows.current === "photo"

    Modal {
        preferredHeight: 470
        preferredWidth: 380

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
