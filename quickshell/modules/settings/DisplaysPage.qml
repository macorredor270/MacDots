pragma ComponentBehavior: Bound
import QtQuick
import qs.services
import qs.widgets

Page {
    resettable: true
    title: I18n.tr("settings.displays")

    Component.onCompleted: Macd.send("get_monitors", {})
    onReset: Macd.send("reset_monitors", {})

    Group {
        visible: Displays.previous !== null

        SettingRow {
            about: `${Displays.secondsLeft} s`
            title: I18n.tr("displays.ask")

            TextButton {
                text: I18n.tr("displays.revert")

                onClicked: Displays.revert()
            }

            TextButton {
                primary: true
                text: I18n.tr("displays.keep")

                onClicked: Displays.keep()
            }
        }
    }

    Group {
        ToggleRow {
            key: "nightLight"
        }
    }

    Repeater {
        model: Macd.monitors

        Group {
            id: monitor

            required property var modelData

            function readable(mode: string): string {
                const [size, rate] = mode.split("@");
                return `${size.replace("x", " × ")}, ${Number(rate)} Hz`;
            }

            // One change at a time: there is a single question.
            enabled: Displays.previous === null || Displays.previous.name === modelData.name
            note: modelData.description
            title: modelData.name

            SettingRow {
                title: I18n.tr("displays.mode")

                Select {
                    label: `${I18n.tr("displays.mode")}, ${monitor.modelData.name}`
                    options: monitor.modelData.modes.map(value => ({
                                value,
                                text: monitor.readable(value)
                            }))
                    other: monitor.readable(monitor.modelData.mode)
                    value: monitor.modelData.mode

                    onPicked: mode => Displays.change(monitor.modelData.name, mode, monitor.modelData.scale)
                }
            }

            SettingRow {
                title: I18n.tr("displays.scale")

                Select {
                    label: `${I18n.tr("displays.scale")}, ${monitor.modelData.name}`
                    options: monitor.modelData.scales.map(value => ({
                                value,
                                text: `${Math.round(value * 100)} %`
                            }))
                    other: `${Math.round(monitor.modelData.scale * 100)} %`
                    value: monitor.modelData.scale

                    onPicked: scale => Displays.change(monitor.modelData.name, monitor.modelData.mode, scale)
                }
            }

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
                    enabled: exact.mode !== ""
                    text: I18n.tr("common.apply")

                    onClicked: exact.apply()
                }
            }
        }
    }
}
