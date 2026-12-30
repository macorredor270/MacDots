import QtQuick
import qs.services
import qs.theme
import qs.widgets

// Slides cleanly off to either side on swipe or close button click.
Rectangle {
    id: root

    required property var note
    required property bool full

    property bool closing: false
    property real exitOpacity: 1
    property real exitTarget: 0

    signal dismissed

    function dismissAnimated(direction: int): void {
        if (closing)
            return;
        closing = true;
        if (Motion.popoverClose <= 0) {
            root.dismissed();
            return;
        }
        exitTarget = direction * (root.width + Metrics.space6);
        exitAnim.restart();
    }

    border.color: Colors.line
    color: Qt.alpha(Colors.raised, 0.86)
    height: Math.max(tile.height, texts.height) + Metrics.space3 * 2
    opacity: closing ? exitOpacity : Math.max(0.2, 1 - Math.abs(x) / 260)
    radius: Metrics.radiusMenu

    DragHandler {
        enabled: !root.closing
        yAxis.enabled: false

        onActiveChanged: {
            if (active || root.closing)
                return;
            if (Math.abs(root.x) > 88)
                root.dismissAnimated(root.x >= 0 ? 1 : -1);
            else
                back.restart();
        }
    }

    NumberAnimation {
        id: back

        duration: Motion.normal
        easing.type: Motion.windowEasing
        property: "x"
        target: root
        to: 0
    }

    ParallelAnimation {
        id: exitAnim

        NumberAnimation {
            duration: Motion.popoverClose
            easing.type: Motion.windowEasing
            property: "x"
            target: root
            to: root.exitTarget
        }

        NumberAnimation {
            duration: Motion.popoverClose
            easing.type: Motion.windowEasing
            property: "exitOpacity"
            target: root
            to: 0
        }

        onFinished: root.dismissed()
    }

    HoverHandler {
        id: hover
    }

    Rectangle {
        id: tile

        color: Colors.code
        height: 36
        radius: Metrics.radiusControl
        width: 36
        x: Metrics.space3
        y: Metrics.space3

        Image {
            id: own

            anchors.centerIn: parent
            asynchronous: true
            height: 24
            source: Apps.icon(root.note?.app ?? "")
            sourceSize: Qt.size(48, 48)
            width: 24
        }

        Icon {
            anchors.centerIn: parent
            name: root.note?.app === "MacDots" ? "mac" : "bell"
            size: 18
            visible: own.status !== Image.Ready
        }
    }

    Column {
        id: texts

        anchors.left: tile.right
        anchors.leftMargin: Metrics.space3
        anchors.right: when.left
        anchors.rightMargin: Metrics.space2
        y: Metrics.space3

        Label {
            font.pixelSize: Typography.title
            font.weight: Font.DemiBold
            text: root.note?.app ?? ""
            width: parent.width
        }

        Label {
            color: Colors.textMuted
            text: root.note?.title ?? ""
            width: parent.width
        }

        Label {
            color: Colors.textMuted
            maximumLineCount: 2
            text: root.note?.body ?? ""
            visible: root.full && text !== ""
            width: parent.width
            wrapMode: Text.Wrap
        }
    }

    Label {
        id: when

        anchors.right: parent.right
        anchors.rightMargin: Metrics.space4
        color: Colors.textMuted
        opacity: hover.hovered || close.activeFocus ? 0 : 1
        text: root.note?.time ?? ""
        y: Metrics.space3 + 1
    }

    IconButton {
        id: close

        anchors.right: parent.right
        anchors.rightMargin: Metrics.space2
        icon: "close"
        iconSize: 14
        label: I18n.tr("lock.notes.dismiss")
        opacity: hover.hovered || activeFocus ? 1 : 0
        y: Metrics.space2

        onClicked: root.dismissAnimated(1)
    }
}
