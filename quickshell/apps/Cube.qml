import QtQuick
import QtQuick.Effects
import Quickshell
import Quickshell.Hyprland
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Widgets
import qs.services
import qs.theme

// The workspaces as the faces of a cube, with Super on its own.
// Another process on purpose: the bar is usually drawn without the graphics card, and this needs it.
ShellRoot {
    PanelWindow {
        id: root

        property bool opened
        // Open and with its windows captured: before, they would appear one by one over the wallpaper.
        property bool shown
        // 0 is the desktop as it is; 1, the cube.
        property real progress: shown ? 1 : 0
        // The face in front, which can be between two, and the one it is turning to.
        property real position
        property int goal
        property bool dragging
        // What is open above and needs the keyboard.
        property string menu

        readonly property bool capturing: opened || progress > 0
        readonly property bool ready: cube.count > 0 && (cube.itemAt(wrap(goal))?.captured ?? true)
        readonly property int faces: Math.max(4, ...Hyprland.workspaces.values.map(workspace => workspace.id))
        // Wider than on a real cube shows less of the sides.
        readonly property real step: 65 * Math.PI / 180
        // A little further than the faces need, for a gap between them.
        readonly property real apothem: 1.025 * width / (2 * Math.tan(step / 2))
        readonly property real camera: width * 4
        // It starts under the bar.
        readonly property real top: screen.height - height

        function show(): void {
            Hyprland.refreshToplevels();
            Macd.send("get_palette", {});
            Macd.send("get_settings", {});
            screen = Quickshell.screens.find(candidate => candidate.name === Hyprland.focusedMonitor.name);
            // Straight to the current one, without turning.
            dragging = true;
            turn(Hyprland.focusedWorkspace.id - 1);
            dragging = false;
            opened = true;
            if (ready)
                shown = true;
            else
                late.restart();
        }

        // `%` keeps the sign.
        function wrap(value: real): real {
            return ((value % faces) + faces) % faces;
        }

        function turn(face: int): void {
            goal = face;
            position = face;
        }

        // By the shortest way.
        function turnTo(face: int): void {
            const distance = wrap(face - goal);
            turn(goal + (distance > faces / 2 ? distance - faces : distance));
        }

        function leave(target: string): void {
            opened = false;
            focusing.target = target;
            focusing.restart();
        }

        function enter(): void {
            turn(goal);
            const id = wrap(goal) + 1;
            // Focusing the current one would go back to the previous.
            leave(id === Hyprland.focusedWorkspace.id ? "" : `{ workspace = ${id} }`);
        }

        WlrLayershell.keyboardFocus: !opened ? WlrKeyboardFocus.None : menu ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.Exclusive
        WlrLayershell.layer: WlrLayer.Top
        WlrLayershell.namespace: "macdots-cube"
        color: Colors.window
        visible: shown || progress > 0

        onOpenedChanged: {
            if (!opened)
                shown = false;
        }
        onReadyChanged: {
            if (ready && opened)
                shown = true;
        }

        Behavior on progress {
            NumberAnimation {
                duration: Motion.normal
                easing.type: Motion.easing
            }
        }
        Behavior on position {
            enabled: !root.dragging && root.progress > 0

            NumberAnimation {
                duration: Motion.normal
                easing.type: Easing.InOutQuart
            }
        }

        anchors {
            bottom: true
            left: true
            right: true
            top: true
        }

        // A window that is never captured does not stop it.
        Timer {
            id: late

            interval: 100

            onTriggered: root.shown = root.opened
        }

        // On letting the keyboard go, Hyprland returns to the old window and its workspace: this goes after.
        Timer {
            id: focusing

            property string target

            interval: 60

            onTriggered: {
                if (target)
                    Hyprland.dispatch(`hl.dsp.focus(${target})`);
            }
        }

        Connections {
            function onFocusedWorkspaceChanged(): void {
                if (root.opened && Hyprland.focusedWorkspace)
                    root.turnTo(Hyprland.focusedWorkspace.id - 1);
            }

            function onRawEvent(event: HyprlandEvent): void {
                if (event.name === "openlayer" && !/^macdots-(cube|bar|osd|notifications)$/.test(event.data)) {
                    root.menu = event.data;
                } else if (event.name === "closelayer" && event.data === root.menu) {
                    root.menu = "";
                } else if (event.name === "openwindow" && root.opened) {
                    // It would open behind.
                    const [address, workspace] = event.parse(4);
                    if (workspace > 0)
                        root.turnTo(workspace - 1);
                    root.leave(`{ window = "address:0x${address}" }`);
                }
            }

            target: Hyprland
        }

        IpcHandler {
            function toggle(): void {
                if (root.opened)
                    root.enter();
                else
                    root.show();
            }

            target: "cube"
        }

        Item {
            anchors.fill: parent
            focus: true

            Keys.onPressed: event => {
                if (event.key === Qt.Key_Escape)
                    root.opened = false;
                else if (event.key === Qt.Key_Left)
                    root.turn(root.goal - 1);
                else if (event.key === Qt.Key_Right)
                    root.turn(root.goal + 1);
                else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter)
                    root.enter();
                else if (event.key >= Qt.Key_1 && event.key < Qt.Key_1 + Math.min(9, root.faces))
                    root.turnTo(event.key - Qt.Key_1);
            }

            Repeater {
                id: cube

                model: root.faces

                Item {
                    id: face

                    required property int index
                    readonly property real angle: (root.wrap(index - root.position + root.faces / 2) - root.faces / 2) * root.step
                    readonly property bool captured: {
                        for (let i = 0; i < windows.count; i++) {
                            if (!windows.itemAt(i)?.hasContent)
                                return false;
                        }
                        return true;
                    }
                    readonly property var workspace: Hyprland.workspaces.values.find(candidate => candidate.id === index + 1)

                    height: root.height
                    visible: Math.abs(angle) < Math.PI / 2 && Math.cos(angle) > root.apothem / (root.camera + root.apothem)
                    width: root.width
                    z: Math.cos(angle)

                    transform: Matrix4x4 {
                        matrix: {
                            const size = 1 - 0.5 * root.progress;
                            const cos = Math.cos(face.angle);
                            const sin = Math.sin(face.angle);
                            let result = Qt.matrix4x4();
                            result.translate(Qt.vector3d(face.width / 2, face.height / 2, 0));
                            // Without depth, or Qt would cut what comes out of the screen.
                            result.scale(size, size, 0);
                            result = result.times(Qt.matrix4x4(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, -1 / root.camera, 1));
                            result.translate(Qt.vector3d(0, 0, -root.apothem));
                            result = result.times(Qt.matrix4x4(cos, 0, sin, 0, 0, 1, 0, 0, -sin, 0, cos, 0, 0, 0, 0, 1));
                            result.translate(Qt.vector3d(-face.width / 2, -face.height / 2, root.apothem));
                            return result;
                        }
                    }

                    // Only the one in front: the others keep their first picture. Not `live`, nor faster: what
                    // the cube draws counts as a change on the screen, so it would never stop drawing.
                    Timer {
                        interval: 66
                        repeat: true
                        running: root.shown && Math.abs(face.angle) < root.step / 2

                        onTriggered: {
                            for (let i = 0; i < windows.count; i++) {
                                const window = windows.itemAt(i);
                                // Without it, its capture has failed or has not arrived.
                                if (window?.hasContent)
                                    window.captureFrame();
                            }
                        }
                    }

                    // The empty margin smooths the edge of the texture; less, and it shows steps on the sides.
                    Item {
                        anchors.fill: parent
                        anchors.margins: -16
                        layer.enabled: true
                        layer.mipmap: true
                        layer.smooth: true

                        ClippingRectangle {
                            anchors.fill: parent
                            anchors.margins: 16
                            color: Colors.window
                            radius: 40 * root.progress

                            // Also under the blur, which fades at the edges.
                            Picture {}

                            // Out of focus as it turns away.
                            Item {
                                id: contents

                                readonly property real blur: Math.min(1, Math.abs(face.angle) / root.step) * root.progress

                                anchors.fill: parent
                                layer.enabled: blur > 0.01

                                layer.effect: MultiEffect {
                                    autoPaddingEnabled: false
                                    blur: contents.blur
                                    blurEnabled: true
                                    blurMax: 32
                                }

                                Picture {}

                                Repeater {
                                    id: windows

                                    // A plain list would create them all again, empty, on every change.
                                    model: ScriptModel {
                                        values: [...(face.workspace?.toplevels.values ?? [])].sort((a, b) => (a.lastIpcObject.floating - b.lastIpcObject.floating) || (b.lastIpcObject.focusHistoryID - a.lastIpcObject.focusHistoryID))
                                    }

                                    ScreencopyView {
                                        required property var modelData
                                        readonly property var place: modelData.lastIpcObject

                                        captureSource: root.capturing ? modelData.wayland : null
                                        height: place.size?.[1] ?? 0
                                        width: place.size?.[0] ?? 0
                                        x: (place.at?.[0] ?? 0) - root.screen.x
                                        y: (place.at?.[1] ?? 0) - root.screen.y - root.top
                                    }
                                }
                            }

                            Rectangle {
                                anchors.fill: parent
                                color: "black"
                                opacity: (1 - Math.max(0, Math.cos(face.angle))) * 0.6
                            }
                        }
                    }
                }
            }
        }

        MouseArea {
            property real startX
            property real start
            property bool moved

            anchors.fill: parent

            onPositionChanged: mouse => {
                if (Math.abs(mouse.x - startX) > 10) {
                    moved = true;
                    root.dragging = true;
                }
                if (moved)
                    root.position = start - (mouse.x - startX) / (width / 3);
            }
            onPressed: mouse => {
                startX = mouse.x;
                start = root.position;
                moved = false;
            }
            onReleased: mouse => {
                root.dragging = false;
                if (moved)
                    root.turn(Math.round(root.position));
                else if (mouse.x < width * 0.2)
                    root.turn(root.goal - 1);
                else if (mouse.x > width * 0.8)
                    root.turn(root.goal + 1);
                else
                    root.enter();
            }
            onWheel: wheel => root.turn(root.goal + (wheel.angleDelta.y < 0 ? 1 : -1))
        }
    }

    // The wallpaper where it is on the screen, bar included.
    component Picture: Image {
        fillMode: Image.PreserveAspectCrop
        height: root.screen.height
        source: Macd.wallpaper ? `file://${Macd.wallpaper}` : ""
        width: root.width
        y: -root.top
    }
}
