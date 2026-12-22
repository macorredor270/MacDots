import QtQuick
import QtQuick.Layouts
import qs.theme
import qs.widgets

ColumnLayout {
    id: root

    required property string title
    required property string value

    Layout.fillWidth: true
    spacing: 2

    Label {
        Layout.fillWidth: true
        color: Colors.textFaint
        font.pixelSize: Typography.caption
        text: root.title
    }

    Label {
        Layout.fillWidth: true
        font.features: Typography.tabular
        font.pixelSize: Typography.heading
        text: root.value
    }
}
