import QtQuick
import QtQuick.Layouts
import qs.theme
import qs.widgets

// Name and explanation, with its control on the right.
RowLayout {
    id: root

    required property string title
    property string about

    Layout.fillWidth: true
    spacing: Metrics.space3

    ColumnLayout {
        Layout.fillWidth: true
        spacing: 2

        Label {
            Layout.fillWidth: true
            text: root.title
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            font.weight: Font.Normal
            text: root.about
            visible: text !== ""
            wrapMode: Text.Wrap
        }
    }
}
