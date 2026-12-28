import QtQuick
import QtQuick.Layouts
import qs.theme
import qs.widgets

// Something to read, not to change.
SettingRow {
    id: root

    required property string value
    property alias family: text.font.family

    Label {
        id: text

        Layout.maximumWidth: 400
        color: Colors.textMuted
        text: root.value
    }
}
