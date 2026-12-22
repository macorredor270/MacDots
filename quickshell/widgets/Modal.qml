import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.services
import qs.theme

// Centred window over a dimmed desktop. Escape or a click outside closes it.
PanelWindow {
    id: root

    default property alias content: card.data
    property int preferredWidth: 900
    property int preferredHeight: 600

    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "macdots-window"
    color: Colors.scrim
    visible: !Files.choosing
    exclusionMode: ExclusionMode.Ignore
    screen: Windows.screen

    anchors {
        bottom: true
        left: true
        right: true
        top: true
    }

    MouseArea {
        anchors.fill: parent

        onClicked: Windows.close()
    }

    FocusScope {
        anchors.centerIn: parent
        focus: true
        height: Math.min(root.preferredHeight, root.height - Metrics.space4 * 4)
        width: Math.min(root.preferredWidth, root.width - Metrics.space4 * 2)

        Keys.onEscapePressed: Windows.close()

        Card {
            id: card

            anchors.fill: parent

            // Clicks on the card are not clicks outside.
            MouseArea {
                anchors.fill: parent
            }
        }

        NumberAnimation on opacity {
            duration: Motion.normal
            from: 0
            to: 1
        }
    }
}
