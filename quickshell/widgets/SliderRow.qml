import QtQuick
import QtQuick.Layouts
import qs.services

// Name, slider and value, on one line.
SettingRow {
    id: root

    required property string key
    property alias from: slider.from
    property alias to: slider.to
    property alias step: slider.step
    property var format: value => `${value} px`

    about: I18n.has(`settings.${key}.about`) ? I18n.tr(`settings.${key}.about`) : ""
    title: I18n.tr(`settings.${key}`)

    Slider {
        id: slider

        Layout.preferredWidth: 200
        label: root.title
        step: 1
        value: Macd.settings[root.key] ?? 0
        wheel: false

        // Without the decimals that binary fractions leave.
        onMoved: value => Macd.set(root.key, Number((Math.round(value / step) * step).toFixed(2)))
    }

    Label {
        Layout.preferredWidth: 56
        horizontalAlignment: Text.AlignRight
        text: root.format(slider.value)
    }
}
