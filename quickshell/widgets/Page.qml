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
    // On the right of the title.
    property alias actions: extra.data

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
                Layout.minimumHeight: Metrics.control
                font.pixelSize: Typography.page
                font.weight: Font.DemiBold
                text: root.title
                verticalAlignment: Text.AlignVCenter
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                text: root.about
                visible: text !== ""
                wrapMode: Text.Wrap
            }
        }

        RowLayout {
            id: extra

            Layout.alignment: Qt.AlignTop
            spacing: Metrics.space2
        }

        TextButton {
            Layout.alignment: Qt.AlignTop
            text: I18n.tr("settings.reset")
            visible: root.resettable

            onClicked: {
                if (root.resets.length > 0)
                    Macd.send("reset_settings", {
                        keys: root.resets
                    });
                root.reset();
            }
        }
    }
}
