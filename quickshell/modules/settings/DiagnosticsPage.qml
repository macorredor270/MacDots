pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

Page {
    id: root

    readonly property var checks: Macd.checks
    readonly property var levels: ({
            ok: Colors.positive,
            warning: Colors.warning,
            error: Colors.critical
        })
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

    about: I18n.tr("settings.diagnostics.about")
    title: I18n.tr("settings.diagnostics")

    onChecksChanged: running = false
    onMachinesChanged: asking = false
    Component.onCompleted: {
        run();
        Macd.send("get_reports", {});
    }

    Group {
        SettingRow {
            title: root.running ? I18n.tr("diagnostics.running") : I18n.tr("settings.diagnostics")

            TextButton {
                enabled: !root.running
                text: I18n.tr("diagnostics.run")

                onClicked: root.run()
            }
        }

        Repeater {
            model: root.checks

            RowLayout {
                id: check

                required property var modelData

                Layout.fillWidth: true
                spacing: Metrics.space3

                Rectangle {
                    color: root.levels[check.modelData.level]
                    implicitHeight: 8
                    implicitWidth: 8
                    radius: 4
                }

                SettingRow {
                    about: I18n.tr(`diagnostics.${check.modelData.id}.${check.modelData.text}`, ...check.modelData.values)
                    title: I18n.tr(`diagnostics.${check.modelData.id}`)
                }
            }
        }
    }

    Group {
        SettingRow {
            about: I18n.tr("diagnostics.tasks")
            title: I18n.tr("tasks.title")

            TextButton {
                text: I18n.tr("diagnostics.tasks.open")

                onClicked: Windows.show("tasks")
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

                onClicked: {
                    root.asking = true;
                    Macd.send("get_machines", {});
                }
            }
        }

        Repeater {
            model: root.machines?.machines ?? []

            RowLayout {
                id: machine

                required property var modelData

                Layout.fillWidth: true

                Label {
                    Layout.fillWidth: true
                    font.pixelSize: Typography.small
                    text: machine.modelData.model
                }

                Label {
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    text: I18n.tr("reports.machines.row", machine.modelData.installs, machine.modelData.clean)
                }
            }
        }
    }
}
