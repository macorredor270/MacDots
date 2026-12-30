pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Io
import qs.services
import qs.widgets

AppWindow {
    id: root

    readonly property list<string> tabs: ["processes", "performance", "startup"]
    property string initialPage: ""
    property string tab: tabs.includes(initialPage) ? initialPage : tabs.includes(Quickshell.env("MACDOTS_PAGE")) ? Quickshell.env("MACDOTS_PAGE") : tabs[0]
    property int way: 1
    property int last: Math.max(0, tabs.indexOf(tab))
    // The last minute of each figure.
    property var gpu: []
    property var gpuMemory: []
    readonly property var performance: Macd.performance

    function recorded(history: var, value: real): var {
        return [...history, value].slice(-60);
    }

    function refresh(): void {
        if (tab === "startup")
            return;
        Macd.send("get_processes", {});
        if (tab === "performance")
            Macd.send("get_performance", {});
    }

    appId: "dev.macorredor.MacDots.Tasks"
    preferred: Qt.size(960, 620)
    title: I18n.tr("tasks.title")

    leading: Tabs {
        current: root.tab
        tabs: root.tabs.map(id => ({
                    id,
                    text: I18n.tr(`tasks.tab.${id}`)
                }))

        onChosen: id => root.tab = id
    }
    trailing: [
        Field {
            id: search

            placeholder: I18n.tr("common.search")
            visible: root.tab === "processes"
            width: 200

            Keys.onDownPressed: page.forceActiveFocus()
            onAccepted: page.forceActiveFocus()
            onCancelled: {
                text = "";
                page.forceActiveFocus();
            }
        },
        // The button of the startup, with every application inside.
        Select {
            label: I18n.tr("tasks.startup.add")
            options: root.tab === "startup" ? DesktopEntries.applications.values.map(app => ({
                        value: app.id.endsWith(".desktop") ? app.id : `${app.id}.desktop`,
                        text: app.name
                    })).sort((a, b) => a.text.localeCompare(b.text)) : []
            other: I18n.tr("tasks.startup.add")
            visible: root.tab === "startup"

            onPicked: id => Macd.send("set_startup", {
                    id,
                    enabled: true
                })
        }
    ]

    Component.onCompleted: Macd.send("get_system", {})
    onAsked: page => {
        if (tabs.includes(page))
            tab = page;
    }
    onPerformanceChanged: {
        if (!performance?.gpu)
            return;
        gpu = recorded(gpu, performance.gpu.percent);
        gpuMemory = recorded(gpuMemory, 100 * performance.gpu.memory_used / Math.max(1, performance.gpu.memory_total));
    }
    onTabChanged: {
        const place = tabs.indexOf(tab);
        way = place < last ? -1 : 1;
        last = place;
        refresh();
    }

    Timer {
        interval: 1000
        repeat: true
        running: root.visible && root.tab !== "startup"
        triggeredOnStart: true

        onTriggered: root.refresh()
    }

    // The first answer has nothing to compare with.
    Timer {
        interval: 250
        running: root.visible && root.tab !== "startup"

        onTriggered: root.refresh()
    }

    // The bar has been measuring since the start of the session (standalone fallback only).
    Process {
        command: ["mac", "shell", "call", "metrics", "history"]
        running: Macd.app
        stdout: StdioCollector {
            onStreamFinished: {
                // Without a bar there is a message instead.
                if (!text.startsWith("{"))
                    return;
                try {
                    const before = JSON.parse(text);
                    if (!before || typeof before !== "object")
                        return;
                    Macd.history = Object.keys(before).reduce((all, name) => {
                        const prev = Array.isArray(before[name]) ? before[name] : [];
                        const curr = Array.isArray(Macd.history[name]) ? Macd.history[name] : [];
                        all[name] = [...prev, ...curr].slice(-60);
                        return all;
                    }, Object.assign({}, Macd.history));
                } catch (e) {
                    console.warn("TasksWindow: failed to parse metrics history:", e);
                }
            }
        }
    }

    Shortcut {
        enabled: root.tab === "processes"
        sequences: [StandardKey.Find]

        onActivated: search.focusInput()
    }

    Stage {
        id: page

        anchors.fill: parent
        focus: true
        way: root.way
        sideways: true
        sourceComponent: root.tab === "performance" ? performancePage : root.tab === "startup" ? startupPage : processesPage
    }

    Component {
        id: processesPage

        ProcessesView {
            wanted: search.text.trim().toLowerCase()
        }
    }

    Component {
        id: performancePage

        PerformanceView {
            gpu: root.gpu
            gpuMemory: root.gpuMemory
        }
    }

    Component {
        id: startupPage

        StartupView {}
    }
}
