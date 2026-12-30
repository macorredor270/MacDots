pragma ComponentBehavior: Bound
import QtQuick
import qs.services
import qs.widgets

Page {
    resettable: true
    title: I18n.tr("settings.displays")

    Component.onCompleted: Macd.send("get_monitors", {})
    onReset: Displays.reset()

    MonitorQuestion {}

    Group {
        ToggleRow {
            key: "nightLight"
        }
    }

    Repeater {
        model: Macd.monitors

        MonitorGroup {
            id: monitor

            SettingRow {
                about: I18n.tr("displays.exact.about", Displays.minSize, Displays.maxSize)
                title: I18n.tr("displays.exact")

                Field {
                    id: exact

                    readonly property string mode: Displays.parse(text, monitor.modelData.modes)

                    function apply(): void {
                        if (mode && mode !== monitor.modelData.mode)
                            Displays.change(monitor.modelData.name, mode, monitor.modelData.scale);
                    }

                    implicitWidth: 160
                    placeholder: "1920x1080@60"

                    onAccepted: apply()
                    onCancelled: text = ""
                }

                TextButton {
                    enabled: exact.mode !== "" && exact.mode !== monitor.modelData.mode
                    text: I18n.tr("common.apply")

                    onClicked: exact.apply()
                }
            }
        }
    }
}
