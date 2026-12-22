pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// The resources listed on the left, the chosen one in full on the right.
RowLayout {
    id: root

    required property var gpu
    required property var disk
    required property var network

    readonly property var usage: Macd.processes
    readonly property var now: Macd.performance
    property string chosen: "cpu"

    function percent(used: real, total: real): real {
        return total > 0 ? 100 * used / total : 0;
    }

    // A percentage is drawn against the nearest round step, so that a quiet one can be read.
    function fitted(values: var): var {
        const top = Units.ceiling(values);
        return {
            graph: values.map(value => 100 * value / top),
            top: `${top}%`
        };
    }

    // Traffic has no ceiling: its graph is measured against its own busiest moment.
    function traffic(values: var): var {
        const top = Math.max(1024 * 1024, ...values);
        return {
            graph: values.map(value => 100 * value / top),
            top: Units.speed(top)
        };
    }

    readonly property var parts: {
        const tr = key => I18n.tr(`tasks.perf.${key}`);
        const degrees = value => value ? `${value} °C` : "—";
        const list = [Object.assign({
                id: "cpu",
                title: "CPU",
                model: Macd.system?.processor ?? "",
                value: `${Math.round(usage?.cpu_percent ?? 0)}%`,
                // The metrics of the bar, one every two seconds: the graph is full from the start.
                span: "2 min",
                figures: [[tr("speed"), now?.frequency_mhz ? `${(now.frequency_mhz / 1000).toFixed(2)} GHz` : "—"], [tr("temperature"), degrees(now?.temperature)], [I18n.tr("tasks.tab.processes"), String(usage?.count ?? 0)], [tr("uptime"), Units.duration(now?.uptime_seconds ?? 0)]]
            }, fitted(Macd.cpuHistory)), Object.assign({
                id: "memory",
                title: I18n.tr("system.memory"),
                model: Units.size(usage?.memory_total ?? 0),
                value: `${Math.round(percent(usage?.memory_used ?? 0, usage?.memory_total ?? 0))}%`,
                span: "2 min",
                figures: [[tr("used"), Units.size(usage?.memory_used ?? 0)], [tr("available"), Units.size((usage?.memory_total ?? 0) - (usage?.memory_used ?? 0))], [I18n.tr("tasks.cached"), Units.size(usage?.memory_cached ?? 0)], [I18n.tr("tasks.swap"), usage?.swap_total ? `${Units.size(usage.swap_used)} / ${Units.size(usage.swap_total)}` : I18n.tr("tasks.swap.none")]]
            }, fitted(Macd.memoryHistory))];
        if (now?.gpu)
            list.push(Object.assign({
                id: "gpu",
                title: "GPU",
                model: Macd.system?.graphics ?? "",
                value: `${now.gpu.percent}%`,
                span: "60 s",
                figures: [[I18n.tr("system.memory"), `${Units.size(now.gpu.memory_used)} / ${Units.size(now.gpu.memory_total)}`], [tr("temperature"), degrees(now.gpu.temperature)]]
            }, fitted(gpu)));
        list.push(Object.assign({
            id: "disk",
            title: tr("disk"),
            model: `${Units.size(now?.disk_used ?? 0)} / ${Units.size(now?.disk_total ?? 0)}`,
            value: Units.speed((now?.disk_read ?? 0) + (now?.disk_write ?? 0)),
            // In the list, how full it is says more than the traffic of this second.
            short: `${Math.round(percent(now?.disk_used ?? 0, now?.disk_total ?? 0))}%`,
            span: "60 s",
            figures: [[tr("read"), Units.speed(now?.disk_read ?? 0)], [tr("write"), Units.speed(now?.disk_write ?? 0)], [tr("available"), Units.size((now?.disk_total ?? 0) - (now?.disk_used ?? 0))]]
        }, traffic(disk)), Object.assign({
            id: "network",
            title: tr("network"),
            model: "",
            value: Units.speed((now?.download ?? 0) + (now?.upload ?? 0)),
            span: "60 s",
            figures: [[tr("download"), Units.speed(now?.download ?? 0)], [tr("upload"), Units.speed(now?.upload ?? 0)]]
        }, traffic(network)));
        return list;
    }
    readonly property var current: parts.find(resource => resource.id === chosen) ?? parts[0]

    spacing: Metrics.space4

    ColumnLayout {
        Layout.alignment: Qt.AlignTop
        Layout.maximumWidth: 180
        Layout.minimumWidth: 180
        spacing: 2

        // Counted, so that a new reading does not rebuild the rows and lose the focus.
        Repeater {
            model: root.parts.length

            ListRow {
                id: item

                required property int index
                readonly property var resource: root.parts[index] ?? null

                Layout.fillWidth: true
                markable: false
                meta: resource?.short ?? resource?.value ?? ""
                selected: root.chosen === resource?.id
                text: resource?.title ?? ""

                onClicked: root.chosen = item.resource.id
            }
        }
    }

    Rectangle {
        Layout.fillHeight: true
        Layout.preferredWidth: 1
        color: Colors.border
    }

    ColumnLayout {
        Layout.fillHeight: true
        Layout.fillWidth: true
        spacing: Metrics.space3

        RowLayout {
            Layout.rightMargin: Metrics.space4 * 2
            spacing: Metrics.space3

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                Label {
                    font.pixelSize: Typography.heading
                    font.weight: Font.DemiBold
                    text: root.current.title
                }

                Label {
                    Layout.fillWidth: true
                    color: Colors.textMuted
                    text: root.current.model
                    visible: text !== ""
                }
            }

            Label {
                font.features: Typography.tabular
                font.pixelSize: Typography.display
                font.weight: Font.Light
                text: root.current.value
            }
        }

        RowLayout {
            spacing: Metrics.space2

            ColumnLayout {
                Layout.fillHeight: true
                Layout.fillWidth: false

                Axis {
                    text: root.current.top
                }

                Item {
                    Layout.fillHeight: true
                }

                Axis {
                    text: "0"
                }
            }

            Graph {
                Layout.fillHeight: true
                Layout.fillWidth: true
                grid: true
                values: root.current.graph
            }
        }

        Axis {
            Layout.leftMargin: 56 + Metrics.space2
            horizontalAlignment: Text.AlignLeft
            text: root.current.span
        }

        // What each thread of the processor is doing right now.
        RowLayout {
            spacing: Metrics.space1
            visible: root.chosen === "cpu"

            Axis {
                Layout.alignment: Qt.AlignBottom
                Layout.preferredWidth: 56 + Metrics.space1
                text: `${I18n.tr("tasks.perf.threads")} (${root.usage?.cores.length ?? 0})`
            }

            Repeater {
                model: root.usage?.cores.length ?? 0

                Rectangle {
                    id: thread

                    required property int index
                    readonly property int load: root.usage?.cores[index] ?? 0

                    Accessible.name: `${index + 1}: ${load}%`
                    Accessible.role: Accessible.Indicator
                    Layout.fillWidth: true
                    Layout.preferredHeight: 40
                    Layout.preferredWidth: 1
                    color: Colors.track
                    radius: 2

                    Rectangle {
                        anchors.bottom: parent.bottom
                        color: Colors.action
                        height: Math.max(2, parent.height * thread.load / 100)
                        radius: 2
                        width: parent.width
                    }
                }
            }
        }

        GridLayout {
            Layout.leftMargin: 56 + Metrics.space2
            columnSpacing: Metrics.space4
            columns: 2
            rowSpacing: Metrics.space3

            Repeater {
                model: root.current.figures.length

                Figure {
                    required property int index
                    readonly property var pair: root.current.figures[index] ?? ["", ""]

                    Layout.preferredWidth: 1
                    title: pair[0]
                    value: pair[1]
                }
            }
        }
    }

    component Axis: Label {
        Layout.preferredWidth: 56
        color: Colors.textFaint
        font.pixelSize: Typography.caption
        horizontalAlignment: Text.AlignRight
    }
}
