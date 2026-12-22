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
        property var cpu: new Array(60).fill(0)
        property var memory: new Array(60).fill(0)
        property var gpu: new Array(60).fill(0)
        property var disk: new Array(60).fill(0)
        property var network: new Array(60).fill(0)
        readonly property var usage: Macd.processes
        readonly property var performance: Macd.performance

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
            cpu = [...cpu.slice(1), usage.cpu_percent];
            memory = [...memory.slice(1), 100 * usage.memory_used / usage.memory_total];
        }
        onPerformanceChanged: {
            if (!performance)
                return;
            gpu = [...gpu.slice(1), performance.gpu?.percent ?? 0];
            disk = [...disk.slice(1), performance.disk_read + performance.disk_write];
            network = [...network.slice(1), performance.download + performance.upload];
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
