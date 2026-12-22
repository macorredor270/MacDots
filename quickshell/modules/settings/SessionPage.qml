pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

Page {
    id: root

    // Waiting for a second click, because it closes everything that is open.
    property string asking: ""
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
