import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.services
import qs.theme
import qs.widgets

// Over everything, like the lock screen: the windows leave and only the desktop is left.
PanelWindow {
    id: root

    readonly property bool present: Home.opened && first.drawn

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

    FirstFrame {
        id: first

        shown: root.visible
    }

    Loader {
        id: view

        // Built on first open and kept ready thereafter so startup pays zero cost.
        active: Home.initialized
        anchors.fill: parent
        enabled: Home.opened
        focus: true
        opacity: root.present ? 1 : 0
        scale: root.present ? 1 : 0.96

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
