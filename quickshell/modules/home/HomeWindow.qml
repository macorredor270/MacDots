import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.services
import qs.theme

// Over everything, like the lock screen: the windows leave and only the desktop is left.
PanelWindow {
    WlrLayershell.keyboardFocus: Home.opened ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "macdots-home"
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    screen: Home.screen
    visible: Home.opened || view.opacity > 0

    onVisibleChanged: Home.shown = visible

    anchors {
        bottom: true
        left: true
        right: true
        top: true
    }

    Loader {
        id: view

        // Built once: opening it only has to move it.
        active: true
        anchors.fill: parent
        focus: true
        opacity: Home.opened ? 1 : 0
        scale: Home.opened ? 1 : 0.96

        sourceComponent: HomeView {}

        Behavior on scale {
            NumberAnimation {
                duration: Home.opened ? Motion.homeOpen : Motion.homeClose
                easing.type: Motion.windowEasing
            }
        }

        Behavior on opacity {
            NumberAnimation {
                duration: Home.opened ? Motion.homeOpen : Motion.homeClose
                easing.type: Motion.windowEasing
            }
        }
    }
}
