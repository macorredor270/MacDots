pragma ComponentBehavior: Bound
import QtQuick
import Quickshell.Services.SystemTray
import qs.services
import qs.theme
import qs.widgets

// Collapsible Omarchy-style tray drawer behind a clean chevron toggle.
Row {
    id: root

    property bool expanded: false
    readonly property string trayNames: SystemTray.items.values.map(item => item?.tooltipTitle || item?.title || "").filter(Boolean).join(" · ")

    height: parent.height
    visible: SystemTray.items.values.length > 0

    onExpandedChanged: {
        if (!expanded && Popovers.current === "tray")
            Popovers.close();
    }

    Pill {
        id: toggle

        acceptedButtons: Qt.LeftButton
        leftPadding: 6
        rightPadding: 6
        tooltip: root.trayNames

        onClicked: root.expanded = !root.expanded

        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: root.expanded ? "chevron-right" : "chevron-left"
            opacity: toggle.hovered || root.expanded ? 1 : 0.65
            size: 15
        }
    }

    Row {
        id: drawer

        clip: true
        height: parent.height
        visible: width > 0
        width: root.expanded ? implicitWidth : 0

        Behavior on width {
            NumberAnimation {
                duration: Motion.trayDrawer
                easing.type: Motion.easing
            }
        }

        Repeater {
            model: SystemTray.items

            Pill {
                id: button

                required property SystemTrayItem modelData

                acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
                highlighted: Popovers.current === "tray" && Popovers.trayItem === button.modelData
                leftPadding: 6
                rightPadding: 6
                tooltip: modelData?.tooltipTitle || modelData?.title || ""

                onClicked: pressed => {
                    if (!modelData)
                        return;
                    if (pressed === Qt.MiddleButton)
                        modelData.secondaryActivate();
                    else if (pressed === Qt.LeftButton && !modelData.onlyMenu)
                        modelData.activate();
                    else
                        Popovers.openTray(button, button.screen, modelData);
                }
                onScrolled: up => modelData?.scroll(up ? 120 : -120, false)

                Image {
                    anchors.verticalCenter: parent.verticalCenter
                    asynchronous: true
                    fillMode: Image.PreserveAspectFit
                    height: Metrics.icon
                    opacity: button.hovered || button.highlighted ? 1 : 0.88
                    source: button.modelData ? button.modelData.icon : ""
                    sourceSize: Qt.size(Metrics.icon * 2, Metrics.icon * 2)
                    width: Metrics.icon

                    Behavior on opacity {
                        NumberAnimation {
                            duration: Motion.fast
                        }
                    }
                }
            }
        }
    }
}
