import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.services
import qs.theme
import qs.widgets

// Volume, microphone or brightness, for a moment after they change.
PanelWindow {
    id: root

    property string icon: "vol"
    property int percent
    property string caption
    property bool dimmed

    function show(icon: string, percent: int, caption: string, dimmed: bool): void {
        if (settling.running || !(Macd.settings.osdEnabled ?? true) || Popovers.current === "connections")
            return;
        root.icon = icon;
        root.percent = percent;
        root.caption = caption;
        root.dimmed = dimmed;
        visible = true;
        hide.restart();
    }

    function showVolume(): void {
        show("vol", Audio.percent, Audio.muted ? I18n.tr("osd.muted") : `${Audio.percent}%`, Audio.muted);
    }

    function showMic(): void {
        show("mic", Audio.micPercent, Audio.micMuted ? I18n.tr("osd.muted") : I18n.tr("osd.mic", Audio.micPercent), Audio.micMuted);
    }

    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "macdots-osd"
    color: "transparent"
    exclusiveZone: 0
    implicitHeight: 44
    implicitWidth: 260
    margins.bottom: 52
    screen: Screens.focused
    visible: false

    anchors.bottom: true
    // Clicks go through to whatever is below.
    mask: Region {}

    // The first values of the session, or of a device just plugged in, are not a change.
    Timer {
        id: settling

        interval: 1000
        running: true
    }

    Timer {
        id: hide

        interval: 1200
        onTriggered: root.visible = false
    }

    Connections {
        target: Audio

        function onMicMutedChanged(): void {
            root.showMic();
        }

        function onMicPercentChanged(): void {
            root.showMic();
        }

        function onMutedChanged(): void {
            root.showVolume();
        }

        function onPercentChanged(): void {
            root.showVolume();
        }

        function onReadyChanged(): void {
            settling.restart();
        }

        function onSinkChanged(): void {
            settling.restart();
        }

        function onSourceChanged(): void {
            settling.restart();
        }
    }

    Connections {
        target: Macd

        function onBrightness(percent: int): void {
            root.show("sun", percent, `${percent}%`, false);
        }
    }

    Rectangle {
        anchors.fill: parent
        border.color: Colors.line
        color: Colors.raised
        radius: Metrics.radiusMenu

        Icon {
            id: symbol

            anchors.left: parent.left
            anchors.leftMargin: Metrics.space4
            anchors.verticalCenter: parent.verticalCenter
            name: root.icon
            opacity: root.dimmed ? 0.4 : 1
        }

        Meter {
            anchors.left: symbol.right
            anchors.leftMargin: Metrics.space3
            anchors.right: value.left
            anchors.rightMargin: Metrics.space3
            anchors.verticalCenter: parent.verticalCenter
            opacity: root.dimmed ? 0.4 : 1
            percent: root.percent
        }

        Label {
            id: value

            anchors.right: parent.right
            anchors.rightMargin: Metrics.space4
            anchors.verticalCenter: parent.verticalCenter
            font.pixelSize: Typography.small
            horizontalAlignment: Text.AlignRight
            text: root.caption
            width: Math.max(34, implicitWidth)
        }
    }
}
