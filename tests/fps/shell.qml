import QtQuick
import Quickshell
import Quickshell.Wayland

// Two windows on one screen, as the bar and a menu, with something that never stops moving.
ShellRoot {
    id: root

    readonly property var target: Quickshell.screens.find(screen => screen.name === Quickshell.env("FPS_SCREEN")) ?? null

    PanelWindow {
        color: "#101010"
        exclusionMode: ExclusionMode.Ignore
        implicitHeight: 32
        screen: root.target

        anchors {
            left: true
            right: true
            top: true
        }
    }

    PanelWindow {
        color: "transparent"
        exclusionMode: ExclusionMode.Ignore
        implicitHeight: 620
        implicitWidth: 420
        screen: root.target

        anchors {
            right: true
            top: true
        }

        Item {
            id: counter

            property int frames
            property int steps
            property real start

            anchors.fill: parent

            Rectangle {
                color: "#444"
                height: 600
                radius: 14
                width: 400

                NumberAnimation on y {
                    duration: 300
                    from: 0
                    loops: Animation.Infinite
                    to: 20
                }

                onYChanged: counter.steps++
            }

            Connections {
                function onFrameSwapped(): void {
                    counter.frames++;
                    if (counter.frames === 20) {
                        counter.start = Date.now();
                        counter.steps = 0;
                    }
                }

                target: counter.Window.window
            }

            Timer {
                interval: 3000
                running: true

                onTriggered: {
                    const seconds = (Date.now() - counter.start) / 1000;
                    console.log(`FPS ${((counter.frames - 20) / seconds).toFixed(0)} ${(counter.steps / seconds).toFixed(0)}`);
                    Qt.quit();
                }
            }
        }
    }
}
