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
    property bool shown
    readonly property bool present: shown && first.drawn

    function show(icon: string, percent: int, caption: string, dimmed: bool, isAudio: bool): void {
        if ((isAudio && settling.running) || !(Macd.settings.osdEnabled ?? true) || Popovers.current === "connections")
            return;
        root.icon = icon;
        root.percent = percent;
        root.caption = caption;
        root.dimmed = dimmed;
        shown = true;
        hide.restart();
    }

    function showVolume(): void {
        show("vol", Audio.percent, Audio.muted ? I18n.tr("osd.muted") : `${Audio.percent}%`, Audio.muted, true);
    }

    function showMic(): void {
        show("mic", Audio.micPercent, Audio.micMuted ? I18n.tr("osd.muted") : I18n.tr("osd.mic", Audio.micPercent), Audio.micMuted, true);
    }

    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "macdots-osd"
    color: "transparent"
    exclusiveZone: 0
    // With room under it to come from.
    implicitHeight: 72
    implicitWidth: 260
    margins.bottom: 24
    screen: Screens.focused
    visible: shown || box.opacity > 0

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
        onTriggered: root.shown = false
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
            root.show("sun", percent, `${percent}%`, false, false);
        }
    }

    FirstFrame {
        id: first

        shown: root.visible
    }

    Rectangle {
        id: box

        border.color: Colors.line
        color: Colors.raised
        height: 44
        opacity: root.present ? 1 : 0
        radius: Metrics.radiusMenu
        scale: root.present ? 1 : 0.94
        width: parent.width
        y: root.present ? 0 : 20

        Behavior on opacity {
            Glide {
                duration: Motion.normal
            }
        }

        Behavior on scale {
            Glide {
                duration: root.shown ? Motion.glide : Motion.normal
            }
        }

        Behavior on y {
            Glide {
                duration: root.shown ? Motion.glide : Motion.normal
            }
        }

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
