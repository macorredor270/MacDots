import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import qs.services
import qs.theme

// The window of an application: its header and, below, what each one draws.
FloatingWindow {
    id: root

    default property alias content: body.data
    required property string appId

    // Asked from outside while it was already open; the page may be empty.
    signal asked(page: string)
    // Last chance to save: the process ends a moment later.
    signal leaving

    function leave(): void {
        visible = false;
    }

    color: Colors.window
    minimumSize: Qt.size(720, 480)

    onVisibleChanged: {
        if (!visible) {
            leaving();
            ending.start();
        }
    }

    // What `leaving` has sent to the daemon and to the bar takes this long.
    Timer {
        id: ending

        interval: 600
        onTriggered: Qt.quit()
    }

    IpcHandler {
        function open(page: string): void {
            root.asked(page);
            ToplevelManager.toplevels.values.find(window => window.appId === root.appId)?.activate();
        }

        target: "app"
    }

    Shortcut {
        sequences: ["Ctrl+W"]

        onActivated: root.leave()
    }

    FocusScope {
        id: body

        focus: true

        anchors {
            bottom: parent.bottom
            left: parent.left
            right: parent.right
            top: header.bottom
        }
    }
    // After the body, so that Tab begins in it.
    Rectangle {
        id: header

        color: Colors.sidebar
        height: Metrics.header
        width: parent.width

        TapHandler {
            onDoubleTapped: root.maximized = !root.maximized
        }

        DragHandler {
            target: null

            onActiveChanged: {
                if (active)
                    root.startSystemMove();
            }
        }

        Label {
            anchors.centerIn: parent
            font.weight: Font.DemiBold
            text: root.title
        }

        IconButton {
            anchors.right: parent.right
            anchors.rightMargin: Metrics.space2
            anchors.verticalCenter: parent.verticalCenter
            icon: "close"
            label: I18n.tr("common.close")

            onClicked: root.leave()
        }

        Separator {
            anchors.bottom: parent.bottom
            width: parent.width
        }
    }
}
