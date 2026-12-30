import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// Two moments: at rest, the picture and the time; while typing, everything gathers in the middle.
FocusScope {
    id: root

    required property LockState session
    // The other screens only show the time.
    required property bool main

    readonly property var settings: Macd.settings
    // Sizes are drawn for a screen of 1080.
    readonly property real unit: height / 1080
    readonly property bool typing: session.password !== "" || session.wrong || session.checking
    readonly property bool leaving: session.leaving
    readonly property bool resting: !typing && !leaving
    // On leaving, everything goes from where it is.
    readonly property bool gathered: typing || leaving
    // The first frame is only the picture; then the rest comes in.
    property bool arrived

    focus: true

    Keys.onPressed: event => {
        if (event.key === Qt.Key_CapsLock)
            capsDelay.restart();
    }
    Keys.onEscapePressed: {
        if (power.open) {
            power.close();
            password.focusInput();
            return;
        }
        if (session.preview && !typing)
            Qt.quit();
        session.clear();
        password.focusInput();
    }

    // The compositor changes its state after sending the key.
    Timer {
        id: capsDelay

        interval: 60

        onTriggered: root.session.checkCapsLock()
    }

    Item {
        id: backdrop

        anchors.fill: parent
        opacity: root.leaving && root.session.seeThrough ? 0 : 1

        Behavior on opacity {
            Glide {
                easing.type: Easing.InOutQuad
            }
        }

        Rectangle {
            anchors.fill: parent
            color: Colors.window
        }

        // Only visible when the sharp picture starts fading out, avoiding full-screen blur overdraw at rest.
        Haze {
            anchors.fill: parent
            source: picture.source
            visible: !picture.plain && picture.opacity < 1
        }

        Image {
            id: picture

            // The software renderer has no effects: there it just stays sharp.
            readonly property bool plain: GraphicsInfo.api === GraphicsInfo.Software

            anchors.fill: parent
            asynchronous: true
            fillMode: Image.PreserveAspectCrop
            opacity: root.gathered && !plain ? 0 : 1
            source: Units.address(Macd.lockPicture)
            sourceSize: root.session.pixels

            Behavior on opacity {
                Glide {}
            }
        }

        // As dark as the time needs to be read on this picture, no more.
        Rectangle {
            readonly property real glare: root.session.skyGlare
            readonly property real rest: Math.min(0.56, Math.max(0.24, glare * 0.8 - 0.22))

            anchors.fill: parent
            color: Colors.window
            opacity: root.arrived ? root.gathered ? Math.max(0.52, rest) : rest : 0

            Behavior on opacity {
                Glide {}
            }
        }
    }

    Connections {
        function onSkyReadyChanged(): void {
            if (root.session.skyReady)
                root.arrived = true;
        }

        target: root.session
    }

    Component.onCompleted: {
        if (root.session.skyReady)
            root.arrived = true;
    }

    // Without a picture there is nothing to measure.
    Timer {
        interval: 250
        running: true

        onTriggered: root.arrived = true
    }

    MouseArea {
        anchors.fill: parent

        onClicked: {
            power.close();
            password.focusInput();
        }
    }

    Item {
        id: stage

        anchors.fill: parent

        opacity: root.arrived ? 1 : 0

        Behavior on opacity {
            Glide {}
        }

        BigClock {
            id: time

            size: Math.round(Math.min(root.settings.lockClockSize ?? 248, root.height * 0.23))

            anchors.horizontalCenter: parent.horizontalCenter
            // On leaving it goes where the bar has its own.
            opacity: root.leaving ? 0 : 1
            scale: root.leaving ? Typography.body / size : root.typing ? 0.62 : root.arrived ? 1 : 1.06
            topPadding: Math.round(92 * root.unit)
            transformOrigin: Item.Top
            y: root.leaving ? 0 : root.typing ? Math.round(236 * root.unit) : 0

            Behavior on opacity {
                Glide {
                    easing.type: Easing.InQuad
                }
            }

            Behavior on scale {
                Glide {}
            }

            Behavior on y {
                Glide {}
            }
        }

        // On every screen, since any of them may have the keyboard.
        Password {
            id: password

            anchors.horizontalCenter: parent.horizontalCenter
            main: root.main
            opacity: root.main && !root.leaving ? 1 : 0
            session: root.session
            typing: root.typing
            width: Math.min(760, root.width - Metrics.lockMargin * 2)
            y: root.gathered ? Math.round(548 * root.unit) : root.height - height - 64

            Behavior on opacity {
                NumberAnimation {
                    duration: Motion.fast
                }
            }

            Behavior on y {
                enabled: root.arrived

                Glide {}
            }
        }

        Item {
            anchors.fill: parent
            enabled: root.resting
            opacity: root.resting ? 1 : 0
            visible: root.main && opacity > 0

            Behavior on opacity {
                NumberAnimation {
                    duration: Motion.fast
                }
            }

            Notes {
                anchors.horizontalCenter: parent.horizontalCenter
                available: root.height - password.height - 64 - y - Metrics.space6
                session: root.session
                width: Math.min(420, root.width - Metrics.lockMargin * 2)
                y: Math.round(time.height + 44 * root.unit)
            }

            Music {
                anchors.bottom: parent.bottom
                anchors.left: parent.left
                anchors.margins: Metrics.lockMargin
                width: Math.min(360, (root.width - 300) / 2 - Metrics.lockMargin)
            }

            Power {
                id: power

                anchors.bottom: parent.bottom
                anchors.margins: Metrics.lockMargin
                anchors.right: parent.right
                session: root.session
            }
        }
    }
}
