pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

Page {
    id: root

    readonly property var networks: Macd.networks
    readonly property var connection: networks?.connection ?? null
    readonly property string active: Wifi.active?.name ?? ""
    property bool adding
    property bool joining
    // Saved network whose removal waits for a second click.
    property string forgetting: ""

    function join(): void {
        if (!hiddenName.text || joining)
            return;
        joining = true;
        Macd.send("join_hidden_network", {
            name: hiddenName.text,
            password: hiddenPassword.text
        });
    }

    title: I18n.tr("settings.network")

    Component.onCompleted: Macd.send("get_networks", {})
    onActiveChanged: Macd.send("get_networks", {})
    onAddingChanged: {
        if (!adding) {
            hiddenName.text = "";
            hiddenPassword.text = "";
            hiddenPassword.revealed = false;
        }
    }
    onNetworksChanged: {
        if (joining && !networks?.failed)
            adding = false;
        joining = false;
    }

    Connections {
        function onDisconnected(): void {
            root.joining = false;
        }

        target: Macd
    }

    Connections {
        function onEnabledChanged(): void {
            if (!Wifi.enabled)
                root.adding = false;
        }

        target: Wifi
    }

    Group {
        WifiSection {
            roomy: true
            Layout.fillWidth: true
        }

        SettingRow {
            about: I18n.tr("wifi.hidden.about")
            title: I18n.tr("wifi.hidden")
            visible: Wifi.device !== null && Wifi.enabled

            TextButton {
                text: I18n.tr(root.adding ? "common.cancel" : "wifi.add")

                onClicked: {
                    root.adding = !root.adding;
                    if (root.adding)
                        hiddenName.focusInput();
                }
            }
        }

        RowLayout {
            Layout.topMargin: Metrics.space1
            // A hidden field keeps the keyboard; a disabled one gives it back.
            enabled: root.adding && !root.joining
            spacing: Metrics.space2
            visible: root.adding && Wifi.enabled

            Field {
                id: hiddenName

                Layout.fillWidth: true
                placeholder: I18n.tr("wifi.name")

                onAccepted: hiddenPassword.focusInput()
                onCancelled: root.adding = false
            }

            Field {
                id: hiddenPassword

                Layout.fillWidth: true
                placeholder: I18n.tr("wifi.password")
                secret: true

                onAccepted: root.join()
                onCancelled: root.adding = false
            }

            TextButton {
                enabled: hiddenName.text !== ""
                primary: true
                text: I18n.tr(root.joining ? "wifi.connecting" : "wifi.connect")

                onClicked: root.join()
            }
        }

        Label {
            color: Colors.critical
            font.pixelSize: Typography.small
            text: I18n.tr("wifi.failed")
            visible: root.networks?.failed ?? false
        }
    }

    Group {
        title: I18n.tr("network.current")
        visible: root.connection !== null

        Repeater {
            model: {
                const {
                    name,
                    link,
                    address,
                    gateway,
                    dns
                } = root.connection ?? {};
                return [["network.name", name], ["network.link", link], ["network.address", address], ["network.gateway", gateway], ["DNS", dns?.join(", ")]].filter(row => row[1]);
            }

            ValueRow {
                required property var modelData

                title: I18n.tr(modelData[0])
                value: modelData[1]
            }
        }
    }

    Group {
        note: I18n.tr("wifi.autoconnect")
        title: I18n.tr("wifi.saved")
        visible: (root.networks?.saved.length ?? 0) > 0

        Repeater {
            model: root.networks?.saved ?? []

            SettingRow {
                id: saved

                required property var modelData
                readonly property bool asking: root.forgetting === modelData.uuid

                about: asking ? I18n.tr("wifi.forget.ask") : modelData.active ? I18n.tr("bluetooth.connected") : ""
                title: modelData.name

                TextButton {
                    text: I18n.tr("common.cancel")
                    visible: saved.asking

                    onClicked: root.forgetting = ""
                }

                TextButton {
                    primary: saved.asking
                    text: I18n.tr("wifi.forget")

                    onClicked: {
                        if (!saved.asking) {
                            root.forgetting = saved.modelData.uuid;
                            return;
                        }
                        root.forgetting = "";
                        Macd.send("forget_network", {
                            uuid: saved.modelData.uuid
                        });
                    }
                }

                Switch {
                    checked: saved.modelData.autoconnect
                    label: `${I18n.tr("wifi.autoconnect")}: ${saved.modelData.name}`

                    onToggled: on => Macd.send("set_network_autoconnect", {
                            uuid: saved.modelData.uuid,
                            on
                        })
                }
            }
        }
    }

    Group {
        visible: BluetoothDevices.adapter !== null

        BluetoothSection {
            expanded: true
            foldable: false
            roomy: true
            Layout.fillWidth: true
        }
    }
}
