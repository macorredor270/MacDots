import QtQuick
import QtQuick.Layouts
import qs.theme
import qs.widgets

// What every step has: its name, what it is for and its controls.
ColumnLayout {
    id: root

    required property string title
    property string about
    // How wide it would like to be.
    property int room: Metrics.sceneWidth

    spacing: Metrics.space6

    ColumnLayout {
        Layout.bottomMargin: Metrics.space4
        spacing: Metrics.space2

        Label {
            Layout.fillWidth: true
            font.family: Typography.display
            font.pixelSize: Typography.scene
            font.weight: Font.DemiBold
            horizontalAlignment: Text.AlignHCenter
            text: root.title
            wrapMode: Text.Wrap
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.title
            horizontalAlignment: Text.AlignHCenter
            text: root.about
            visible: text !== ""
            wrapMode: Text.Wrap
        }
    }
}
