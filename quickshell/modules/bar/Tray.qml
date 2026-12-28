pragma ComponentBehavior: Bound
import QtQuick
import Quickshell.Services.SystemTray
import qs.services
import qs.theme

Row {
    id: root

    height: parent.height
    visible: SystemTray.items.values.length > 0

    Repeater {
        model: SystemTray.items

        Pill {
            id: button

            required property SystemTrayItem modelData

            acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
            tooltip: modelData?.tooltipTitle || modelData?.title || ""

            onClicked: pressed => {
                if (pressed === Qt.MiddleButton)
                    modelData.secondaryActivate();
                else
                    Popovers.openTray(button, button.screen, modelData);
            }
            onScrolled: up => modelData.scroll(up ? 120 : -120, false)
            // Its menu leaves with the pointer too, even if it never reached the card.
            onPointedChanged: {
                if (Popovers.current !== "tray" || Popovers.trayItem !== modelData)
                    return;
                if (pointed)
                    Popovers.overBar = true;
                else
                    Popovers.leave();
            }

            Image {
                anchors.verticalCenter: parent.verticalCenter
                fillMode: Image.PreserveAspectFit
                height: Metrics.icon
                source: button.modelData ? button.modelData.icon : ""
                sourceSize: Qt.size(Metrics.icon * 2, Metrics.icon * 2)
                width: Metrics.icon
            }
        }
    }
}
