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
        property var gpu: []
        property var gpuMemory: []
        readonly property var performance: Macd.performance

        function recorded(history: var, value: real): var {
            return [...history, value].slice(-60);
        }

        function refresh(): void {
            Macd.send("get_processes", {});
            if (tab === "performance")
                Macd.send("get_performance", {});
        }

        preferredHeight: 660
        preferredWidth: 1000

        onTabChanged: refresh()
        onPerformanceChanged: {
            if (!performance?.gpu)
                return;
            gpu = recorded(gpu, performance.gpu.percent);
            gpuMemory = recorded(gpuMemory, 100 * performance.gpu.memory_used / Math.max(1, performance.gpu.memory_total));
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
                Layout.maximumWidth: 196
                Layout.minimumWidth: 196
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
                gpu: window.gpu
                gpuMemory: window.gpuMemory
            }
        }

        Component {
            id: startupPage

            StartupView {}
        }
    }
}
