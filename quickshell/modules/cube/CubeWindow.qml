import QtQuick
import QtQuick.Effects
import Quickshell
import Quickshell.Hyprland
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Widgets
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// The workspaces as the faces of a cube, with Super on its own.
// It needs the graphics card: part of the bar when the bar has it too, and if not, in its own process.
Scope {
    PanelWindow {
        id: root

        property bool opened
        // Open and with its windows captured: before, they would appear one by one over the wallpaper.
        property bool shown
        // 0 is the desktop as it is; 1, the cube.
        property real progress: shown && first.drawn ? 1 : 0
        // The face in front, which can be between two, and the one it is turning to.
        property real position
        property int goal
        property int lastFaces: 4
        property bool dragging
        // Interactive layers opened above the cube while it is open.
        property var openMenus: []
        // Deferred focus target applied after Hyprland releases this layer's keyboard grab.
        property int targetWorkspace: 0
        property string targetWindow: ""
        property bool awaitingRelease

        readonly property bool hasMenu: openMenus.length > 0
        readonly property bool capturing: opened || progress > 0
        readonly property bool ready: cube.count > 0 && (cube.itemAt(wrap(goal))?.captured ?? true)
        readonly property int faces: {
            let highest = 4;
            for (const workspace of Hyprland.workspaces.values) {
                if (workspace && workspace.id > highest)
                    highest = workspace.id;
            }
            return Math.min(20, highest);
        }
        // Wider than on a real cube shows less of the sides.
        readonly property real step: 65 * Math.PI / 180
        // A little further than the faces need, for a gap between them.
        readonly property real apothem: 1.025 * width / (2 * Math.tan(step / 2))
        readonly property real camera: width * 4
        readonly property real cutoff: camera + apothem > 0 ? apothem / (camera + apothem) : 0
        // It starts under the bar.
        readonly property real top: screen.height - height

        function show(): void {
            focusing.stop();
            late.stop();
            targetWorkspace = 0;
            targetWindow = "";
            awaitingRelease = false;
            openMenus = [];
            mouseArea.wheelDelta = 0;
            mouseArea.gliding = false;
            Hyprland.refreshToplevels();
            Macd.send("get_palette", {});
            Macd.send("get_settings", {});
            const focusedScreen = Screens.focused;
            if (focusedScreen)
                screen = focusedScreen;
            const currentId = Hyprland.focusedWorkspace?.id ?? 1;
            const startFace = currentId > 0 ? Math.min(currentId - 1, faces - 1) : 0;
            // Straight to the current one, without turning.
            dragging = true;
            turn(startFace);
            dragging = false;
            opened = true;
            if (ready)
                shown = true;
            else
                late.restart();
        }

        function toggle(): void {
            if (opened)
                enter();
            else
                show();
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

        function cancel(): void {
            late.stop();
            focusing.stop();
            targetWorkspace = 0;
            targetWindow = "";
            awaitingRelease = false;
            dragging = false;
            openMenus = [];
            opened = false;
        }

        function leave(workspaceId: int, windowAddress: string): void {
            late.stop();
            focusing.stop();
            dragging = false;
            openMenus = [];
            targetWorkspace = workspaceId > 0 ? workspaceId : 0;
            targetWindow = /^[0-9a-fA-F]+$/.test(windowAddress) ? windowAddress : "";
            awaitingRelease = targetWorkspace > 0 || targetWindow !== "";
            opened = false;
            if (!awaitingRelease)
                return;
            if (!visible)
                Qt.callLater(() => root.applyFocus(true));
            else
                focusing.restart();
        }

        function applyFocus(finalPass: bool): void {
            if (opened)
                return;
            let dispatched = false;
            if (targetWindow) {
                Hyprland.dispatch(`hl.dsp.focus({ window = "address:0x${targetWindow}" })`);
                dispatched = true;
            } else if (targetWorkspace > 0) {
                // Re-check after Hyprland has released exclusive focus so switching while open
                // or workspace_back_and_forth never snaps back to the old workspace.
                const currentId = Hyprland.focusedWorkspace?.id ?? 0;
                if (currentId !== targetWorkspace) {
                    Hyprland.dispatch(`hl.dsp.focus({ workspace = ${targetWorkspace} })`);
                    dispatched = true;
                }
            }
            if (dispatched) {
                focusing.stop();
                awaitingRelease = false;
            }
            if (finalPass) {
                focusing.stop();
                awaitingRelease = false;
                targetWorkspace = 0;
                targetWindow = "";
            }
        }

        function enter(): void {
            if (!opened)
                return;
            if (dragging) {
                dragging = false;
                goal = Math.round(position);
            }
            mouseArea.land();
            turn(goal);
            const id = Math.round(wrap(goal)) + 1;
            leave(id, "");
        }

        WlrLayershell.keyboardFocus: !opened ? WlrKeyboardFocus.None : hasMenu ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.Exclusive
        WlrLayershell.layer: WlrLayer.Top
        WlrLayershell.namespace: "macdots-cube"
        color: Colors.window
        visible: shown || progress > 0

        onFacesChanged: {
            if (lastFaces > 0 && faces !== lastFaces) {
                const currentFace = ((goal % lastFaces) + lastFaces) % lastFaces;
                const clamped = Math.min(currentFace, faces - 1);
                const wasDragging = dragging;
                dragging = true;
                goal = clamped;
                position = clamped;
                dragging = wasDragging;
            }
            lastFaces = faces;
        }
        onOpenedChanged: {
            if (!opened) {
                shown = false;
                late.stop();
            }
        }
        onReadyChanged: {
            if (ready && opened)
                shown = true;
        }
        onVisibleChanged: {
            if (!visible && !opened && (targetWorkspace > 0 || targetWindow !== ""))
                Qt.callLater(() => root.applyFocus(false));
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

        // Fallback if the old workspace has no window to emit `activewindow` when keyboard focus releases.
        Timer {
            id: focusing

            interval: 50

            onTriggered: root.applyFocus(false)
        }

        Connections {
            function onFocusedWorkspaceChanged(): void {
                if (root.opened && Hyprland.focusedWorkspace && Hyprland.focusedWorkspace.id > 0)
                    root.turnTo(Math.min(Hyprland.focusedWorkspace.id - 1, root.faces - 1));
            }

            function onRawEvent(event: HyprlandEvent): void {
                if (event.name === "closelayer" && event.data === "macdots-cube") {
                    if (!root.opened && (root.targetWorkspace > 0 || root.targetWindow !== ""))
                        Qt.callLater(() => root.applyFocus(true));
                    return;
                }
                if (!root.opened && root.awaitingRelease && (event.name === "workspace" || (event.name === "activewindow" && event.data !== ","))) {
                    Qt.callLater(() => root.applyFocus(false));
                    return;
                }
                if (event.name === "openlayer" && root.opened && !/^(macdots-(cube|bar|osd|notifications)|awww-daemon|swww-daemon|hyprpaper|swaybg|mpvpaper|blackout)$/.test(event.data)) {
                    if (!root.openMenus.includes(event.data))
                        root.openMenus = [...root.openMenus, event.data];
                } else if (event.name === "closelayer" && root.openMenus.includes(event.data)) {
                    root.openMenus = root.openMenus.filter(name => name !== event.data);
                } else if (event.name === "openwindow" && root.opened) {
                    // It would open behind.
                    const [address, rawWorkspace] = event.parse(4);
                    const workspace = parseInt(rawWorkspace, 10);
                    if (workspace > 0)
                        root.turnTo(Math.min(workspace - 1, root.faces - 1));
                    root.leave(workspace > 0 ? workspace : 0, address ?? "");
                }
            }

            target: Hyprland
        }

        IpcHandler {
            function toggle(): void {
                root.toggle();
            }

            target: "cube"
        }

        GlobalShortcut {
            appid: "macdots"
            description: "Cube"
            name: "cube"

            // The key is bound to its release.
            onReleased: root.toggle()
        }

        FirstFrame {
            id: first

            shown: root.visible
        }

        Item {
            anchors.fill: parent
            focus: true

            Keys.onPressed: event => {
                if (!root.opened)
                    return;
                mouseArea.land();
                if (event.key === Qt.Key_Escape) {
                    event.accepted = true;
                    root.cancel();
                } else if (event.key === Qt.Key_Left) {
                    event.accepted = true;
                    root.turn(root.goal - 1);
                } else if (event.key === Qt.Key_Right) {
                    event.accepted = true;
                    root.turn(root.goal + 1);
                } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                    event.accepted = true;
                    if (!event.isAutoRepeat)
                        root.enter();
                } else if (event.key >= Qt.Key_1 && event.key < Qt.Key_1 + Math.min(9, root.faces)) {
                    event.accepted = true;
                    root.turnTo(event.key - Qt.Key_1);
                }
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
                    readonly property string monitorName: workspace?.monitor?.name ?? root.screen?.name ?? ""
                    readonly property real monitorX: workspace?.monitor?.x ?? root.screen?.x ?? 0
                    readonly property real monitorY: workspace?.monitor?.y ?? root.screen?.y ?? 0

                    height: root.height
                    visible: root.capturing && Math.abs(angle) < Math.PI / 2 && Math.cos(angle) > root.cutoff
                    width: root.width
                    z: Math.cos(angle)

                    transform: Matrix4x4 {
                        matrix: {
                            if (!face.visible)
                                return Qt.matrix4x4();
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
                        running: root.shown && face.visible && Math.abs(face.angle) < root.step / 2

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
                        layer.enabled: face.visible && (root.progress > 0.001 || Math.abs(face.angle) > 0.001)
                        layer.mipmap: true
                        layer.smooth: true

                        ClippingRectangle {
                            anchors.fill: parent
                            anchors.margins: 16
                            color: Colors.window
                            radius: 40 * root.progress

                            // Also under the blur, which fades at the edges.
                            Picture {
                                monitorName: face.monitorName
                                visible: contents.blur > 0.01
                            }

                            // Out of focus as it turns away.
                            Item {
                                id: contents

                                readonly property real blur: Math.min(1, Math.abs(face.angle) / root.step) * root.progress

                                anchors.fill: parent
                                layer.enabled: face.visible && blur > 0.01

                                layer.effect: MultiEffect {
                                    autoPaddingEnabled: false
                                    blur: contents.blur
                                    blurEnabled: true
                                    blurMax: 32
                                }

                                Picture {
                                    monitorName: face.monitorName
                                }

                                Repeater {
                                    id: windows

                                    // A plain list would create them all again, empty, on every change.
                                    model: ScriptModel {
                                        // Always there: creating them on opening would delay the cube.
                                        values: {
                                            const list = face.workspace?.toplevels.values ?? [];
                                            return [...list].sort((a, b) => (Boolean(a.lastIpcObject?.floating) - Boolean(b.lastIpcObject?.floating)) || ((b.lastIpcObject?.focusHistoryID ?? 0) - (a.lastIpcObject?.focusHistoryID ?? 0)));
                                        }
                                    }

                                    ScreencopyView {
                                        required property var modelData
                                        readonly property var place: modelData.lastIpcObject

                                        captureSource: root.capturing ? modelData.wayland : null
                                        height: place?.size?.[1] ?? 0
                                        width: place?.size?.[0] ?? 0
                                        x: (place?.at?.[0] ?? 0) - face.monitorX
                                        y: (place?.at?.[1] ?? 0) - face.monitorY - root.top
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
            id: mouseArea

            property real startX
            property real start
            property bool moved
            property real wheelDelta
            // Two fingers on a touchpad: the cube goes with them, and lands when they leave.
            property bool gliding
            property bool sideways
            property real pace
            property real lastMove

            function glide(wheel: WheelEvent): void {
                const now = Date.now();
                if (!gliding) {
                    gliding = true;
                    sideways = Math.abs(wheel.pixelDelta.x) >= Math.abs(wheel.pixelDelta.y);
                    start = root.goal;
                    pace = 0;
                    lastMove = now - 16;
                    root.dragging = true;
                }
                // The way it started: a finger never goes perfectly straight.
                const by = -(sideways ? wheel.pixelDelta.x : wheel.pixelDelta.y) / 380;
                pace = 0.6 * pace + 0.4 * by / Math.max(4, now - lastMove);
                lastMove = now;
                // One face at a time, two with a long swipe: past that nobody knows where it is.
                root.position = Math.max(start - 2, Math.min(start + 2, root.position + by));
                landing.restart();
            }

            function land(): void {
                landing.stop();
                if (!gliding)
                    return;
                gliding = false;
                root.dragging = false;
                const moved = root.position - start;
                // Resting two fingers is not a swipe; a short but clear one is enough to change.
                const gone = Math.abs(moved) < 0.15 ? 0 : moved + pace * 90;
                const faces = Math.abs(gone) < 0.22 ? 0 : Math.abs(gone) < 1.6 ? 1 : 2;
                root.turn(start + Math.sign(gone) * faces);
            }

            anchors.fill: parent
            enabled: root.opened

            // Wayland says when the fingers stop with an event that has nothing to move.
            Timer {
                id: landing

                interval: 70

                onTriggered: mouseArea.land()
            }

            onCanceled: {
                root.dragging = false;
                if (moved) {
                    moved = false;
                    root.turn(Math.round(root.position));
                }
            }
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
            onWheel: wheel => {
                if (wheel.pixelDelta.x !== 0 || wheel.pixelDelta.y !== 0) {
                    glide(wheel);
                    return;
                }
                const delta = wheel.angleDelta.y !== 0 ? wheel.angleDelta.y : wheel.angleDelta.x;
                if (delta === 0)
                    return;
                wheelDelta += delta;
                if (Math.abs(wheelDelta) >= 120) {
                    const steps = Math.trunc(wheelDelta / 120);
                    wheelDelta -= steps * 120;
                    root.turn(root.goal + (steps < 0 ? 1 : -1));
                }
            }
        }
    }

    // The wallpaper where it is on the screen, bar included.
    component Picture: Image {
        property string monitorName: root.screen?.name ?? ""
        readonly property string wallpaperPath: (monitorName && Macd.wallpaperScreens?.[monitorName]) || Macd.wallpaper || ""
        readonly property real pixelRatio: root.screen?.devicePixelRatio ?? 1

        asynchronous: true
        fillMode: Image.PreserveAspectCrop
        height: root.screen?.height ?? root.height
        source: Units.address(wallpaperPath)
        sourceSize: Qt.size(Math.max(1, Math.round((root.screen?.width ?? width) * pixelRatio)), Math.max(1, Math.round((root.screen?.height ?? height) * pixelRatio)))
        width: root.width
        y: -root.top
    }
}
