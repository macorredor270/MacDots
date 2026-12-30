pragma ComponentBehavior: Bound
import QtQuick
import qs.services
import qs.widgets

Page {
    id: root

    readonly property var checks: Macd.checks
    property bool running
    property bool asking
    readonly property var machines: Macd.machines

    function run(): void {
        running = true;
        Macd.send("get_diagnostics", {});
    }

    function machinesText(): string {
        if (asking)
            return I18n.tr("common.loading");
        if (machines === null)
            return I18n.tr("reports.machines.about");
        if (!machines.machines)
            return I18n.tr("reports.machines.none");
        return I18n.tr(machines.machines.length ? "reports.machines.about" : "reports.machines.empty");
    }

    title: I18n.tr("settings.diagnostics")

    onChecksChanged: running = false
    onMachinesChanged: asking = false
    Component.onCompleted: {
        run();
        Macd.send("get_reports", {});
    }

    Connections {
        function onDisconnected(): void {
            root.running = false;
            root.asking = false;
        }

        target: Macd
    }

    actions: TextButton {
        enabled: !root.running
        text: I18n.tr("diagnostics.run")

        onClicked: root.run()
    }

    Group {
        Repeater {
            model: root.checks

            SettingRow {
                required property var modelData

                about: I18n.tr(`diagnostics.${modelData.id}.${modelData.text}`, ...modelData.values)
                title: I18n.tr(`diagnostics.${modelData.id}`)

                Icon {
                    name: modelData.level === "ok" ? "check" : "alert"
                    opacity: modelData.level === "ok" ? 0.7 : 1
                }
            }
        }
    }

    Group {
        title: I18n.tr("reports.title")

        SettingRow {
            about: I18n.tr("reports.send.about")
            title: I18n.tr("reports.send")

            Switch {
                checked: Macd.reports
                label: I18n.tr("reports.send")

                onToggled: on => Macd.send("set_reports", {
                        on
                    })
            }
        }

        SettingRow {
            about: root.machinesText()
            title: I18n.tr("reports.machines")

            TextButton {
                enabled: !root.asking
                text: I18n.tr("common.see")
                visible: !root.machines?.machines

                onClicked: {
                    root.asking = true;
                    Macd.send("get_machines", {});
                }
            }
        }

        Repeater {
            model: root.machines?.machines ?? []

            ValueRow {
                required property var modelData

                title: modelData.model
                value: I18n.tr("reports.machines.row", modelData.installs, modelData.clean)
            }
        }
    }
}
