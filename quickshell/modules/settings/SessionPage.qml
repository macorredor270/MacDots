pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.UPower
import qs.services
import qs.theme
import qs.widgets

Page {
    id: root

    // Waiting for a second click, because it closes everything that is open.
    property string asking: ""
    property bool searching
    readonly property bool profiles: Admin.state?.power_profiles ?? true
    readonly property var timezone: Macd.timezone
    readonly property var commands: ({
            suspend: ["systemctl", "suspend"],
            exit: ["hyprctl", "eval", "hl.dispatch(hl.dsp.exit())"],
            reboot: ["systemctl", "reboot"],
            off: ["systemctl", "poweroff"]
        })

    function run(action: string): void {
        Windows.close();
        Quickshell.execDetached(commands[action]);
    }

    about: I18n.tr("settings.session.about")
    title: I18n.tr("settings.session")

    onTimezoneChanged: searching = false
    Component.onCompleted: {
        Macd.send("get_timezone", {});
        Admin.refresh();
    }

    Group {
        title: I18n.tr("session.title")

        RowLayout {
            Layout.fillWidth: true
            spacing: Metrics.space2
            uniformCellSizes: true

            Repeater {
                model: Object.keys(root.commands)

                TextButton {
                    required property string modelData

                    Layout.fillWidth: true
                    text: I18n.tr(`session.${modelData}`)

                    onClicked: {
                        if (modelData === "suspend")
                            root.run(modelData);
                        else
                            root.asking = modelData;
                    }
                }
            }
        }

        SettingRow {
            title: root.asking ? I18n.tr(`session.${root.asking}.ask`) : ""
            visible: root.asking !== ""

            TextButton {
                text: I18n.tr("common.cancel")

                onClicked: root.asking = ""
            }

            TextButton {
                primary: true
                text: I18n.tr("session.confirm")

                onClicked: root.run(root.asking)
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
            about: I18n.tr(["power.saver.about", "power.balanced.about", "power.performance.about"][PowerProfiles.profile])
            title: I18n.tr("power.title")
            visible: root.profiles

            Repeater {
                model: [
                    {
                        text: "power.saver",
                        profile: PowerProfile.PowerSaver
                    },
                    {
                        text: "power.balanced",
                        profile: PowerProfile.Balanced
                    },
                    {
                        text: "power.performance",
                        profile: PowerProfile.Performance
                    }
                ]

                TextButton {
                    required property var modelData

                    enabled: modelData.profile !== PowerProfile.Performance || PowerProfiles.hasPerformanceProfile
                    primary: PowerProfiles.profile === modelData.profile
                    text: I18n.tr(modelData.text)

                    onClicked: {
                        PowerProfiles.profile = modelData.profile;
                        Macd.send("dim_for_saving", {
                            on: modelData.profile === PowerProfile.PowerSaver
                        });
                    }
                }
            }
        }
    }

    Group {
        title: I18n.tr("settings.time")

        SettingRow {
            about: {
                if (root.searching)
                    return I18n.tr("timezone.searching");
                if (Macd.timezone?.unknown)
                    return I18n.tr("timezone.unknown");
                return I18n.tr("timezone.about", (Macd.timezone?.zone ?? "").replace(/_/g, " "));
            }
            title: I18n.tr("settings.autoTimezone")

            TextButton {
                enabled: !root.searching
                text: I18n.tr("timezone.detect")

                onClicked: {
                    root.searching = true;
                    Macd.send("sync_timezone", {
                        manual: true
                    });
                }
            }

            Switch {
                checked: Macd.settings.autoTimezone ?? false
                label: I18n.tr("settings.autoTimezone")

                onToggled: checked => Macd.set("autoTimezone", checked)
            }
        }
    }

    Group {
        ToggleRow {
            key: "dnd"
        }
    }

    Group {
        title: I18n.tr("settings.idle")

        SliderRow {
            explained: false
            format: value => value ? `${value} min` : I18n.tr("settings.never")
            key: "idleOffMin"
            step: 5
            to: 120
        }

        SliderRow {
            explained: false
            format: value => value ? `${value} min` : I18n.tr("settings.never")
            key: "idleLockMin"
            step: 5
            to: 120
        }
    }
}
