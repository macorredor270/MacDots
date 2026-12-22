pragma ComponentBehavior: Bound
import QtQuick
import Quickshell.Services.SystemTray
import qs.theme

Island {
    id: root

    required property var window

    visible: SystemTray.items.values.length > 0

    Repeater {
        model: SystemTray.items

        Pill {
            id: button

            required property SystemTrayItem modelData

            function openMenu(): void {
                const point = root.window.contentItem.mapFromItem(button, 0, button.height);
                modelData.display(root.window, point.x, point.y);
            }

            acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
            tooltip: modelData?.tooltipTitle || modelData?.title || ""

            onClicked: pressed => {
                if (pressed === Qt.MiddleButton)
                    modelData.secondaryActivate();
                else if (modelData.hasMenu && (pressed === Qt.RightButton || modelData.onlyMenu))
                    openMenu();
                else
                    modelData.activate();
            }
            onScrolled: up => modelData.scroll(up ? 120 : -120, false)

            Image {
                anchors.verticalCenter: parent.verticalCenter
                fillMode: Image.PreserveAspectFit
                height: Metrics.icon
                source: button.modelData?.icon ?? ""
                sourceSize: Qt.size(Metrics.icon * 2, Metrics.icon * 2)
                width: Metrics.icon
            }
        }
    }
}
