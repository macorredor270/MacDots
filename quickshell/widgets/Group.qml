import QtQuick
import QtQuick.Layouts
import qs.theme

// Rows that go together, under their name.
ColumnLayout {
    id: root

    property alias title: heading.text

    Layout.fillWidth: true
    spacing: 0

    Label {
        id: heading

        Layout.bottomMargin: Metrics.space2
        Layout.fillWidth: true
        font.weight: Font.DemiBold
        visible: text !== ""
    }
}
