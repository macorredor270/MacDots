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
    property real lastSent: NaN
    readonly property real currentSetting: Macd.settings[root.key] ?? 0

    about: I18n.has(`settings.${key}.about`) ? I18n.tr(`settings.${key}.about`) : ""
    title: I18n.tr(`settings.${key}`)

    onCurrentSettingChanged: lastSent = NaN

    Slider {
        id: slider

        Layout.preferredWidth: 200
        label: root.title
        step: 1
        value: root.currentSetting
        wheel: false

        // Without the decimals that binary fractions leave; deduplicated to avoid flooding `macd` on drag.
        onMoved: value => {
            const snapped = Number((Math.round(value / step) * step).toFixed(2));
            if (snapped === root.lastSent)
                return;
            root.lastSent = snapped;
            Macd.set(root.key, snapped);
        }
    }

    Label {
        Layout.preferredWidth: 56
        horizontalAlignment: Text.AlignRight
        text: root.format(slider.value)
    }
}
