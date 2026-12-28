import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme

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

    spacing: Metrics.space6

    RowLayout {
        spacing: Metrics.space4

        Icon {
            name: root.logo
            size: 40
            visible: root.logo !== ""
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: Metrics.space1

            Label {
                Layout.fillWidth: true
                font.pixelSize: Typography.page
                font.weight: Font.DemiBold
                text: root.title
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                text: root.about
                visible: text !== ""
                wrapMode: Text.Wrap
            }
        }

        TextButton {
            Layout.alignment: Qt.AlignTop
            text: I18n.tr("settings.reset")
            visible: root.resettable

            onClicked: root.reset()
        }
    }
}
