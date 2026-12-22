import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

ColumnLayout {
    id: root

    required property string title
    property string about
    // Settings that "restore" takes back to their default value.
    property var resets: []

    spacing: Metrics.space4

    RowLayout {
        Layout.rightMargin: Metrics.space4 * 2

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
            }
        }

        TextButton {
            text: I18n.tr("settings.reset")
            visible: root.resets.length > 0

            onClicked: Macd.send("reset_settings", {
                keys: root.resets
            })
        }
    }
}
