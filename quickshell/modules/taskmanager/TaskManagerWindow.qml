pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

LazyLoader {
    id: root

    active: Windows.current === "tasks"

    Modal {
        id: window

        property string tab: "processes"
        // The last minute of each figure.
        property var cpu: []
        property var memory: []
        property var gpu: []
        property var disk: []
        property var network: []
        property var cores: []
        readonly property var usage: Macd.processes
        readonly property var performance: Macd.performance

        function recorded(history: var, value: real): var {
            return [...history, value].slice(-60);
        }

        function refresh(): void {
            Macd.send("get_processes", {});
            if (tab === "performance")
                Macd.send("get_performance", {});
        }

        preferredHeight: 700
        preferredWidth: 1100

        onTabChanged: refresh()
        onUsageChanged: {
            if (!usage)
                return;
            cpu = recorded(cpu, usage.cpu_percent);
            cores = usage.cores.map((value, index) => recorded(cores[index] ?? [], value));
            memory = recorded(memory, 100 * usage.memory_used / usage.memory_total);
        }
        onPerformanceChanged: {
            if (!performance)
                return;
            gpu = recorded(gpu, performance.gpu?.percent ?? 0);
            disk = recorded(disk, performance.disk_read + performance.disk_write);
            network = recorded(network, performance.download + performance.upload);
        }
        Component.onCompleted: Macd.send("get_system", {})
        Component.onDestruction: {
            Macd.processes = null;
            Macd.performance = null;
            Macd.signalled = null;
        }

        Timer {
            interval: 1000
            repeat: true
            running: true
            triggeredOnStart: true

            onTriggered: window.refresh()
        }

        // The first answer has nothing to compare with.
        Timer {
            interval: 250
            running: true

            onTriggered: window.refresh()
        }

        RowLayout {
            anchors.fill: parent
            spacing: 0

            ColumnLayout {
                Layout.fillHeight: true
                Layout.margins: Metrics.space3
                Layout.maximumWidth: 200
                Layout.minimumWidth: 200
                spacing: Metrics.space1

                Label {
                    Layout.fillWidth: true
                    Layout.margins: Metrics.space2
                    font.pixelSize: Typography.title
                    font.weight: Font.DemiBold
                    text: I18n.tr("tasks.title")
                    wrapMode: Text.Wrap
                }

                Repeater {
                    model: [["processes", "panel"], ["performance", "pulse"], ["startup", "power"]]

                    ListRow {
                        required property var modelData

                        Layout.fillWidth: true
                        icon: modelData[1]
                        selected: window.tab === modelData[0]
                        text: I18n.tr(`tasks.tab.${modelData[0]}`)

                        onClicked: window.tab = modelData[0]
                    }
                }

                Item {
                    Layout.fillHeight: true
                }
            }

            Rectangle {
                Layout.fillHeight: true
                Layout.preferredWidth: 1
                color: Colors.border
            }

            Loader {
                Layout.fillHeight: true
                Layout.fillWidth: true
                Layout.margins: Metrics.space4
                sourceComponent: window.tab === "performance" ? performancePage : window.tab === "startup" ? startupPage : processesPage
            }
        }

        Component {
            id: processesPage

            ProcessesView {}
        }

        Component {
            id: performancePage

            PerformanceView {
                cores: window.cores
                cpu: window.cpu
                disk: window.disk
                gpu: window.gpu
                memory: window.memory
                network: window.network
            }
        }

        Component {
            id: startupPage

            StartupView {}
        }
    }
}
