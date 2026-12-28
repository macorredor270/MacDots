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
    // What each one puts in the header, at each side of the title.
    property alias leading: start.data
    property alias trailing: end.data
    required property string appId

    readonly property bool front: ToplevelManager.activeToplevel?.appId === appId

    // Asked from outside while it was already open; the page may be empty.
    signal asked(page: string)
    // Last chance to save: the process ends a moment later.
    signal leaving

    function leave(): void {
        visible = false;
    }

    color: Colors.window
    minimumSize: Qt.size(720, 480)

    // Another application may have changed the language or the colours meanwhile.
    onFrontChanged: {
        if (front) {
            Macd.send("get_settings", {});
            Macd.send("get_palette", {});
        }
    }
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

        // Under the controls, which keep their own clicks.
        Item {
            anchors.fill: parent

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
        }

        Row {
            id: start

            spacing: Metrics.space2

            anchors {
                left: parent.left
                leftMargin: Metrics.space2
                verticalCenter: parent.verticalCenter
            }
        }

        Label {
            // In the centre of the window while it fits between the controls.
            readonly property real from: start.width > 0 ? start.x + start.width + Metrics.space3 : Metrics.space3
            readonly property real to: actions.x - Metrics.space3

            font.weight: Font.DemiBold
            text: root.title
            width: Math.min(implicitWidth, to - from)
            x: Math.round(Math.max(from, Math.min(to - width, (parent.width - width) / 2)))

            anchors.verticalCenter: parent.verticalCenter
        }

        Row {
            id: actions

            spacing: Metrics.space2

            anchors {
                right: parent.right
                rightMargin: Metrics.space2
                verticalCenter: parent.verticalCenter
            }

            Row {
                id: end

                spacing: Metrics.space2
            }

            IconButton {
                icon: "close"
                label: I18n.tr("common.close")

                onClicked: root.leave()
            }
        }

        Separator {
            anchors.bottom: parent.bottom
            width: parent.width
        }
    }
}
