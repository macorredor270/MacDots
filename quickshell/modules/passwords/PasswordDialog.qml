import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import qs.services
import qs.theme
import qs.widgets

PanelWindow {
    id: root

    required property string message
    property string error
    property bool secret: true
    // The last answer is being checked.
    property bool busy

    signal submitted(answer: string)
    signal cancelled

    function clearSecret(): void {
        field.text = "";
        field.revealed = false;
    }

    function submit(): void {
        if (busy)
            return;
        const answer = field.text;
        clearSecret();
        submitted(answer);
    }

    function cancel(): void {
        clearSecret();
        cancelled();
    }

    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "macdots-password"
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore

    onBusyChanged: {
        if (!busy)
            field.focusInput();
    }
    Component.onCompleted: {
        const focused = Screens.focused;
        if (focused)
            screen = focused;
        field.focusInput();
    }

    Rectangle {
        id: shade

        anchors.fill: parent
        color: Colors.scrim
        opacity: 0
    }

    FirstFrame {
        shown: root.visible

        onDrawnChanged: {
            if (drawn)
                appear.start();
        }
    }

    ParallelAnimation {
        id: appear

        NumberAnimation {
            duration: Motion.normal
            from: 0
            properties: "opacity"
            targets: [shade, dialog]
            to: 1
        }

        Glide {
            from: 0.94
            property: "scale"
            target: dialog
            to: 1
        }
    }

    anchors {
        bottom: true
        left: true
        right: true
        top: true
    }

    FocusScope {
        anchors.fill: parent
        focus: true

        Keys.onEscapePressed: root.cancel()

        Rectangle {
            id: dialog

            opacity: 0

            anchors.centerIn: parent
            border.color: Colors.line
            color: Colors.window
            height: form.implicitHeight + Metrics.space4 * 2
            radius: Metrics.radiusWindow
            width: 380

            ColumnLayout {
                id: form

                spacing: Metrics.space3

                anchors {
                    left: parent.left
                    margins: Metrics.space4
                    right: parent.right
                    top: parent.top
                }

                RowLayout {
                    spacing: Metrics.space2 + 2

                    Icon {
                        name: "lock"
                    }

                    Label {
                        Layout.fillWidth: true
                        font.pixelSize: Typography.title
                        font.weight: Font.DemiBold
                        text: I18n.tr("password.title")
                    }
                }

                Label {
                    Layout.fillWidth: true
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    maximumLineCount: 6
                    text: root.message
                    visible: text !== ""
                    wrapMode: Text.Wrap
                }

                Field {
                    id: field

                    Layout.fillWidth: true
                    enabled: !root.busy
                    placeholder: I18n.tr("password.label")
                    secret: root.secret

                    onAccepted: root.submit()
                    onCancelled: root.cancel()
                }

                Label {
                    Layout.fillWidth: true
                    color: Colors.critical
                    font.pixelSize: Typography.small
                    text: root.error
                    visible: text !== ""
                    wrapMode: Text.Wrap
                }

                RowLayout {
                    Layout.alignment: Qt.AlignRight
                    spacing: Metrics.space2

                    TextButton {
                        text: I18n.tr("common.cancel")

                        onClicked: root.cancel()
                    }

                    TextButton {
                        enabled: !root.busy
                        primary: true
                        text: I18n.tr("password.accept")

                        onClicked: root.submit()
                    }
                }
            }
        }
    }
}
