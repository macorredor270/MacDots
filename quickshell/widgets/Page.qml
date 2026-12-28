import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

ColumnLayout {
    id: root

    required property string title
    property string about
    // Icon beside the title, for the pages that introduce the desktop.
    property string logo
    // Settings that "restore" takes back to their default value.
    property var resets: []
    property bool resettable: resets.length > 0

    signal reset

    spacing: Metrics.space4

    RowLayout {
        Layout.rightMargin: Metrics.space4 * 2

        Icon {
            Layout.rightMargin: Metrics.space3
            name: root.logo
            size: 40
            visible: root.logo !== ""
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Label {
                Layout.fillWidth: true
                font.pixelSize: Typography.title + 2
                font.weight: Font.DemiBold
                text: root.title
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: root.about
                visible: text !== ""
                wrapMode: Text.Wrap
            }
        }

        TextButton {
            text: I18n.tr("settings.reset")
            visible: root.resettable

            onClicked: root.reset()
        }
    }
}
