pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

// A setting with a few values: `{ value, text }`.
ColumnLayout {
    id: root

    required property string key
    required property var choices

    Layout.fillWidth: true
    spacing: Metrics.space2

    Label {
        text: I18n.tr(`settings.${root.key}`)
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Metrics.space2
        uniformCellSizes: true

        Repeater {
            model: root.choices

            TextButton {
                required property var modelData

                Layout.fillWidth: true
                primary: Macd.settings[root.key] === modelData.value
                text: I18n.tr(modelData.text)

                onClicked: Macd.set(root.key, modelData.value)
            }
        }
    }
}
