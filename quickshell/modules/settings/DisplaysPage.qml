pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

Page {
    title: I18n.tr("settings.displays")
    resettable: true

    onReset: Macd.send("reset_monitors", {})

    Component.onCompleted: Macd.send("get_monitors", {})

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

            // One change at a time: there is a single question.
            enabled: Displays.previous === null || Displays.previous.name === modelData.name
            title: [modelData.name, modelData.description].filter(text => text).join(" · ")

            SettingRow {
                title: I18n.tr("displays.scale")

                Repeater {
                    model: monitor.modelData.scales

                    TextButton {
                        required property real modelData

                        primary: modelData === monitor.modelData.scale
                        text: `${modelData}×`

                        onClicked: Displays.change(monitor.modelData.name, monitor.modelData.mode, modelData)
                    }
                }
            }

            Label {
                text: I18n.tr("displays.mode")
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

                    implicitWidth: 170
                    placeholder: "1920x1080@60"

                    onAccepted: apply()
                    onCancelled: Windows.close()
                }

                TextButton {
                    enabled: exact.mode !== ""
                    text: I18n.tr("common.apply")

                    onClicked: exact.apply()
                }
            }

            ListView {
                Layout.fillWidth: true
                Layout.preferredHeight: Math.min(contentHeight, 192)
                boundsBehavior: Flickable.StopAtBounds
                clip: true
                model: monitor.modelData.modes

                delegate: ListRow {
                    required property string modelData
                    readonly property var parts: modelData.split("@")

                    marked: modelData === monitor.modelData.mode
                    meta: `${parts[1]} Hz`
                    text: parts[0].replace("x", " × ")
                    width: ListView.view.width

                    onClicked: {
                        if (!marked)
                            Displays.change(monitor.modelData.name, modelData, monitor.modelData.scale);
                    }
                }
            }
        }
    }
}
