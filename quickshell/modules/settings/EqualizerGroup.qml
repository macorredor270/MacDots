pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Group {
    title: I18n.tr("eq.title")

    Component.onCompleted: Macd.send("get_equalizer", {})

    SettingRow {
        about: I18n.tr("eq.about")
        title: "MAC EQ"

        Switch {
            checked: Equalizer.on
            label: "MAC EQ"

            onToggled: checked => Macd.send("set_equalizer", {
                    on: checked
                })
        }
    }

    RowLayout {
        spacing: Metrics.space2
        visible: Equalizer.on

        Repeater {
            model: Equalizer.profiles

            TextButton {
                required property string modelData

                Layout.fillWidth: true
                primary: Equalizer.profile === modelData
                text: I18n.tr(`eq.${modelData}`)

                onClicked: Macd.send("set_equalizer_profile", {
                    profile: modelData
                })
            }
        }
    }

    EqualizerGraph {
        Layout.fillWidth: true
        visible: Equalizer.on
    }

    Label {
        color: Colors.textMuted
        font.pixelSize: Typography.small
        text: I18n.tr("eq.preamp", Units.decibels(Equalizer.state?.preamp ?? 0))
        visible: Equalizer.on
    }
}
