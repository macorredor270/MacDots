pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Group {
    Component.onCompleted: Macd.send("get_equalizer", {})

    SettingRow {
        about: I18n.tr("eq.about")
        title: I18n.tr("eq.title")

        Switch {
            checked: Equalizer.on
            label: I18n.tr("eq.title")

            onToggled: checked => {
                if (!checked)
                    Equalizer.cancelPending();
                Macd.send("set_equalizer", {
                    on: checked
                });
            }
        }
    }

    SettingRow {
        about: I18n.tr("eq.preamp", Units.decibels(Equalizer.state?.preamp ?? 0))
        title: I18n.tr("eq.profile")
        visible: Equalizer.on

        Select {
            label: I18n.tr("eq.profile")
            options: Equalizer.profiles.map(value => ({
                        value,
                        text: I18n.tr(`eq.${value}`)
                    }))
            value: Equalizer.profile

            onPicked: profile => {
                Equalizer.cancelPending();
                Macd.send("set_equalizer_profile", {
                    profile
                });
            }
        }
    }

    EqualizerGraph {
        Layout.fillWidth: true
        Layout.topMargin: Metrics.space2
        visible: Equalizer.on
    }
}
