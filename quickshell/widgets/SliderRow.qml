import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

ColumnLayout {
    id: root

    required property string key
    property alias from: slider.from
    property alias to: slider.to
    property alias step: slider.step
    property var format: value => `${value} px`

    Layout.fillWidth: true
    spacing: Metrics.space1

    SettingRow {
        about: I18n.tr(`settings.${root.key}.about`) === `settings.${root.key}.about` ? "" : I18n.tr(`settings.${root.key}.about`)
        title: I18n.tr(`settings.${root.key}`)

        Label {
            font.family: Typography.mono
            font.pixelSize: Typography.small
            text: root.format(slider.value)
        }
    }

    Slider {
        id: slider

        Layout.fillWidth: true
        label: I18n.tr(`settings.${root.key}`)
        step: 1
        value: Macd.settings[root.key] ?? 0
        wheel: false

        // Without the decimals that binary fractions leave.
        onMoved: value => Macd.set(root.key, Number((Math.round(value / step) * step).toFixed(2)))
    }
}
