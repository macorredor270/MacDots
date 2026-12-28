import QtQuick
import QtQuick.Layouts
import qs.theme

// Rows that go together, under their name.
ColumnLayout {
    id: root

    property alias title: heading.text
    // At the end of the same line.
    property alias note: aside.text

    Layout.fillWidth: true
    spacing: 0

    RowLayout {
        Layout.bottomMargin: Metrics.space2
        spacing: Metrics.space3
        visible: heading.text !== ""

        Label {
            id: heading

            Layout.fillWidth: true
            font.weight: Font.DemiBold
        }

        Label {
            id: aside

            color: Colors.textMuted
            font.pixelSize: Typography.small
            visible: text !== ""
        }
    }
}
