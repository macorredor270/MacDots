pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Services.UPower
import qs.services
import qs.widgets

Page {
    id: root

    // Waiting for a second click, because it closes everything that is open.
    property string asking: ""
    readonly property bool profiles: Admin.state?.power_profiles ?? true
    readonly property var commands: ({
            suspend: ["systemctl", "suspend"],
            exit: ["hyprctl", "eval", "hl.dispatch(hl.dsp.exit())"],
            reboot: ["systemctl", "reboot"],
            off: ["systemctl", "poweroff"]
        })

    title: I18n.tr("settings.session")

    onAskingChanged: {
        if (asking)
            cancel.forceActiveFocus(Qt.TabFocusReason);
    }
    Component.onCompleted: Admin.refresh()

    Group {
        SettingRow {
            title: root.asking ? I18n.tr(`session.${root.asking}.ask`) : I18n.tr("session.title")

            Keys.onEscapePressed: root.asking = ""

            Repeater {
                model: root.asking ? [] : Object.keys(root.commands)

                TextButton {
                    required property string modelData

                    text: I18n.tr(`session.${modelData}`)

                    onClicked: {
                        if (modelData === "suspend")
                            Quickshell.execDetached(root.commands.suspend);
                        else
                            root.asking = modelData;
                    }
                }
            }

            TextButton {
                id: cancel

                text: I18n.tr("common.cancel")
                visible: root.asking !== ""

                onClicked: root.asking = ""
            }

            TextButton {
                primary: true
                text: root.asking ? I18n.tr(`session.${root.asking}`) : ""
                visible: root.asking !== ""

                onClicked: {
                    if (root.commands[root.asking])
                        Quickshell.execDetached(root.commands[root.asking]);
                }
            }
        }
    }

    Group {
        SettingRow {
            about: Admin.result("power") || I18n.tr("power.install")
            title: I18n.tr("power.title")
            visible: !root.profiles

            TextButton {
                enabled: !Admin.working
                text: I18n.tr("common.install")

                onClicked: Admin.run("power", "install_power_profiles", {})
            }
        }

        SettingRow {
            about: I18n.tr(["power.saver.about", "power.balanced.about", "power.performance.about"][PowerProfiles.profile] ?? "power.balanced.about")
            title: I18n.tr("power.title")
            visible: root.profiles

            Select {
                label: I18n.tr("power.title")
                options: [
                    {
                        value: PowerProfile.PowerSaver,
                        text: I18n.tr("power.saver")
                    },
                    {
                        value: PowerProfile.Balanced,
                        text: I18n.tr("power.balanced")
                    },
                    {
                        value: PowerProfile.Performance,
                        text: I18n.tr("power.performance")
                    }
                ].filter(option => option.value !== PowerProfile.Performance || PowerProfiles.hasPerformanceProfile)
                value: PowerProfiles.profile

                onPicked: profile => {
                    PowerProfiles.profile = profile;
                    Macd.send("dim_for_saving", {
                        on: profile === PowerProfile.PowerSaver
                    });
                }
            }
        }
    }

    Group {
        title: I18n.tr("settings.idle")

        SliderRow {
            format: value => value ? `${value} min` : I18n.tr("settings.never")
            key: "idleOffMin"
            step: 5
            to: 120
        }

        SliderRow {
            format: value => value ? `${value} min` : I18n.tr("settings.never")
            key: "idleLockMin"
            step: 5
            to: 120
        }
    }

    Group {
        title: I18n.tr("settings.time")

        TimezoneRow {}
    }

    Group {
        ToggleRow {
            key: "welcomeOnBoot"
        }
    }
}
