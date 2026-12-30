pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// The first time, over the whole screen. Every change is made at once, so that leaving on any step loses nothing.
LazyLoader {
    id: root

    readonly property bool wanted: Windows.current === "setup" || Windows.previous === "setup"
    // It stays while it fades out.
    property bool leaving

    active: wanted || leaving

    onWantedChanged: {
        if (wanted) {
            leaving = false;
        } else if (!item || !item.visible) {
            Windows.setupStep = 0;
            leaving = false;
        } else {
            leaving = true;
        }
    }

    PanelWindow {
        id: window

        readonly property var steps: ["Welcome", "Language", "Keyboard", "Network", "Time", "Profile", "Display", "Look", "Privacy", "Security", "Done"]
        readonly property int step: Windows.setupStep
        readonly property bool last: step === steps.length - 1
        // The file dialog and the one of the photo are ordinary windows, under this one.
        readonly property bool shown: arrived && Windows.current === "setup" && !Files.choosing
        property bool arrived
        // The one it comes with, until another one is chosen here.
        property string picture: `${Macd.project}/samples/sample-06.jpg`

        function go(by: int): void {
            const next = step + by;
            if (next < 0 || next >= steps.length)
                return;
            scene.way = by;
            Windows.setupStep = next;
        }

        function next(): void {
            if (last)
                Windows.show("tour");
            else
                go(1);
        }

        WlrLayershell.keyboardFocus: shown ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.namespace: "macdots-setup"
        color: "transparent"
        exclusionMode: ExclusionMode.Ignore
        visible: !arrived || shown || content.opacity > 0

        Component.onCompleted: {
            const focused = Screens.focused;
            if (focused)
                screen = focused;
            // After the first frame, so that it fades in over the desktop.
            Qt.callLater(() => arrived = true);
        }
        onVisibleChanged: {
            if (visible || root.wanted)
                return;
            Windows.setupStep = 0;
            root.leaving = false;
        }

        Connections {
            function onWallpaperChanged(): void {
                if (window.steps[window.step] === "Look")
                    window.picture = Macd.wallpaper;
            }

            target: Macd
        }

        anchors {
            bottom: true
            left: true
            right: true
            top: true
        }

        FocusScope {
            id: content

            anchors.fill: parent
            focus: true
            opacity: window.shown ? 1 : 0

            Keys.onReturnPressed: window.next()

            Behavior on opacity {
                Glide {
                    duration: window.shown ? Motion.scene : Motion.glide
                    easing.type: Easing.InOutQuad
                }
            }

            Backdrop {
                anchors.fill: parent
                sharp: window.step === 0
                source: Units.address(window.picture)
            }

            // Whatever is pressed on the first screen starts it, as on the lock screen.
            MouseArea {
                anchors.fill: parent
                enabled: window.step === 0

                onClicked: window.go(1)
            }

            // On starting it goes where the bar has its own.
            BigClock {
                anchors.horizontalCenter: parent.horizontalCenter
                opacity: window.step === 0 ? 1 : 0
                scale: window.step === 0 ? 1 : 0.5
                size: Math.round(parent.height * 0.2)
                topPadding: Math.round(92 * parent.height / 1080)
                transformOrigin: Item.Top
                visible: opacity > 0

                Behavior on opacity {
                    Glide {}
                }

                Behavior on scale {
                    Glide {
                        duration: Motion.scene
                    }
                }
            }

            Flickable {
                id: scroll

                anchors.bottom: buttons.top
                anchors.bottomMargin: Metrics.space6
                anchors.top: parent.top
                boundsBehavior: Flickable.StopAtBounds
                clip: true
                contentHeight: Math.max(height, scene.height + Metrics.lockMargin * 2)
                width: parent.width

                Scene {
                    id: scene

                    anchors.horizontalCenter: parent.horizontalCenter
                    wanted: Qt.resolvedUrl(`${window.steps[window.step]}Step.qml`)
                    width: Math.min(room, scroll.width - Metrics.lockMargin * 2)

                    readonly property int room: item?.room ?? Metrics.sceneWidth

                    y: Math.round((scroll.contentHeight - height) / 2)

                    onSourceChanged: {
                        scroll.contentY = 0;
                        content.forceActiveFocus();
                    }
                }
            }

            ScrollMark {
                view: scroll
            }

            Item {
                id: buttons

                readonly property int side: Math.max(120, back.implicitWidth, forward.implicitWidth)

                anchors.bottom: parent.bottom
                anchors.bottomMargin: Metrics.lockMargin * 1.5
                anchors.horizontalCenter: parent.horizontalCenter
                height: Metrics.sceneButton
                width: Math.min(Metrics.sceneWidth, parent.width - Metrics.lockMargin * 2)

                TextButton {
                    id: back

                    enabled: window.step > 0
                    height: parent.height
                    opacity: enabled ? 1 : 0
                    radius: Metrics.radiusMenu
                    text: I18n.tr("setup.back")
                    width: buttons.side

                    onClicked: window.go(-1)

                    Behavior on opacity {
                        Glide {}
                    }
                }

                Dots {
                    anchors.centerIn: parent
                    count: window.steps.length - 1
                    current: window.step - 1
                    opacity: window.step > 0 ? 1 : 0

                    Behavior on opacity {
                        Glide {}
                    }
                }

                // In the middle while it is alone.
                TextButton {
                    id: forward

                    enabled: !window.last
                    height: parent.height
                    opacity: enabled ? 1 : 0
                    primary: true
                    radius: Metrics.radiusMenu
                    text: I18n.tr(window.step ? "setup.next" : "setup.start")
                    width: buttons.side
                    x: window.step ? buttons.width - width : (buttons.width - width) / 2

                    onClicked: window.next()

                    Behavior on opacity {
                        Glide {}
                    }

                    Behavior on x {
                        Glide {}
                    }
                }
            }

            Label {
                anchors.bottom: parent.bottom
                anchors.bottomMargin: Metrics.lockMargin / 2
                anchors.horizontalCenter: parent.horizontalCenter
                activeFocusOnTab: enabled
                color: Colors.text
                enabled: window.step === 0
                opacity: !enabled ? 0 : skip.containsMouse || activeFocus ? 1 : 0.72
                text: I18n.tr("setup.skip.all")

                Accessible.name: text
                Accessible.role: Accessible.Button
                Accessible.onPressAction: {
                    if (enabled)
                        Windows.close();
                }

                Keys.onReturnPressed: Windows.close()
                Keys.onSpacePressed: Windows.close()

                Behavior on opacity {
                    Glide {}
                }

                MouseArea {
                    id: skip

                    anchors.fill: parent
                    anchors.margins: -Metrics.space2
                    hoverEnabled: true

                    onClicked: Windows.close()
                }
            }
        }
    }
}
