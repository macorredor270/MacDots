import QtQuick
import Quickshell
import qs.services
import qs.theme

PopupWindow {
    id: root

    property Item target
    property string text
    property bool shown

    // Aligns strictly with the Hyprland outer window border on both screen edges.
    readonly property int edgeGap: Math.max(Metrics.space2, Macd.settings.gapsOut ?? Metrics.space2)

    function syncPosition(): bool {
        const item = root.target;
        const win = item?.QsWindow.window;
        if (!item || !win)
            return false;
        const pos = item.mapToItem(null, 0, 0);
        const centerX = pos.x + item.width / 2;
        const winW = win.width > 0 ? win.width : (win.screen?.width ?? 0);
        const targetX = winW > 0 ? Math.round(Math.max(edgeGap, Math.min(winW - root.implicitWidth - edgeGap, centerX - root.implicitWidth / 2))) : Math.round(centerX - root.implicitWidth / 2);
        anchor.window = win;
        anchor.rect.x = targetX;
        anchor.rect.y = Math.round(pos.y + item.height + edgeGap);
        anchor.rect.width = 1;
        anchor.rect.height = 1;
        return true;
    }

    function updateState(): void {
        if (shown && text) {
            if (!visible)
                delay.restart();
            else
                syncPosition();
        } else {
            delay.stop();
            visible = false;
        }
    }

    anchor.adjustment: PopupAdjustment.None
    anchor.edges: Edges.Top | Edges.Left
    anchor.gravity: Edges.Bottom | Edges.Right
    anchor.window: root.target?.QsWindow.window ?? null
    color: "transparent"
    implicitHeight: label.implicitHeight + Metrics.space3
    implicitWidth: label.implicitWidth + Metrics.space3 * 2

    Component.onCompleted: updateState()
    onImplicitWidthChanged: {
        if (visible)
            syncPosition();
    }
    onShownChanged: updateState()
    onTextChanged: updateState()

    Timer {
        id: delay

        interval: Motion.tooltipShow
        onTriggered: {
            if (root.shown && root.text && root.syncPosition())
                root.visible = true;
        }
    }

    FirstFrame {
        id: first

        shown: root.visible
    }

    Rectangle {
        anchors.fill: parent
        border.color: Colors.line
        color: Colors.raised
        opacity: first.drawn ? 1 : 0
        radius: Metrics.radiusControl

        Behavior on opacity {
            enabled: root.visible

            NumberAnimation {
                duration: Motion.fast
            }
        }

        Label {
            id: label

            anchors.centerIn: parent
            font.pixelSize: Typography.small
            text: root.text
        }
    }
}
