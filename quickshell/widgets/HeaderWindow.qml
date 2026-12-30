import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme

// A window with its header: the controls of each one at both sides of the title.
FloatingWindow {
    id: root

    default property alias content: body.data
    property alias leading: start.data
    property alias trailing: end.data
    // What the header says, if it is not the name of the window.
    property string heading: title
    property string subtitle
    // On a small screen it opens smaller, never under the bar.
    required property size preferred

    function leave(): void {
        visible = false;
    }

    color: Colors.window
    minimumSize: Qt.size(Math.min(720, preferred.width), 480)

    Component.onCompleted: {
        implicitWidth = Math.min(preferred.width, (Screens.focused?.width ?? preferred.width) - Metrics.space6 * 2);
        implicitHeight = Math.min(preferred.height, (Screens.focused?.height ?? preferred.height + Metrics.barHeight) - Metrics.barHeight - Metrics.space6 * 2);
    }
    onVisibleChanged: {
        if (visible)
            openAnim.restart();
    }

    // Shared lightweight entrance animation declared in animations.json.
    SequentialAnimation {
        id: openAnim

        ScriptAction {
            script: {
                body.opacity = Motion.windowOpen > 0 ? 0 : 1;
                body.slideY = Motion.windowSlideY;
            }
        }

        PauseAnimation {
            duration: Motion.sharedOpenDelay
        }

        ParallelAnimation {
            NumberAnimation {
                duration: Motion.windowOpen
                easing.type: Motion.windowEasing
                property: "opacity"
                target: body
                to: 1
            }

            NumberAnimation {
                duration: Motion.windowOpen
                easing.type: Motion.windowEasing
                property: "slideY"
                target: body
                to: 0
            }
        }
    }

    Shortcut {
        sequences: ["Ctrl+W"]

        onActivated: root.leave()
    }

    FocusScope {
        id: body

        property real slideY: 0

        focus: true

        // Not with the margins: that would lay the whole window out again on every frame.
        transform: Shift {
            down: body.slideY
        }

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

        RowLayout {
            // In the centre of the window while it fits between the controls.
            readonly property real from: start.width > 0 ? start.x + start.width + Metrics.space3 : Metrics.space3
            readonly property real to: actions.x - Metrics.space3

            spacing: Metrics.space2
            width: Math.max(0, Math.min(implicitWidth, to - from))
            x: Math.round(Math.max(from, Math.min(to - width, (parent.width - width) / 2)))

            anchors.verticalCenter: parent.verticalCenter

            Label {
                Layout.fillWidth: true
                font.weight: Font.DemiBold
                text: root.heading
            }

            Label {
                color: Colors.textMuted
                text: root.subtitle
                visible: text !== ""
            }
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
