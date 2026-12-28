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
    property string prompt
    property bool secret: true
    // The last answer is being checked.
    property bool busy

    signal submitted(answer: string)
    signal cancelled

    function submit(): void {
        if (busy)
            return;
        const answer = field.text;
        field.text = "";
        submitted(answer);
    }

    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "macdots-password"
    color: Colors.scrim
    exclusionMode: ExclusionMode.Ignore
    screen: Screens.focused

    Component.onCompleted: field.focusInput()

    anchors {
        bottom: true
        left: true
        right: true
        top: true
    }

    Rectangle {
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
                placeholder: root.prompt || I18n.tr("password.label")
                secret: root.secret

                onAccepted: root.submit()
                onCancelled: root.cancelled()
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

                    onClicked: root.cancelled()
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
