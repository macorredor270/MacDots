pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// The resources on the left, the chosen one in full on the right.
RowLayout {
    id: root

    required property var cores
    required property var cpu
    required property var memory
    required property var gpu
    required property var disk
    required property var network

    readonly property var usage: Macd.processes
    readonly property var now: Macd.performance
    property string chosen: "cpu"

    function percent(used: real, total: real): real {
        return total > 0 ? 100 * used / total : 0;
    }

    // Traffic has no ceiling: its graph is measured against its own busiest moment.
    function peak(values: var): real {
        return Math.max(1024 * 1024, ...values);
    }

    function scaled(values: var): var {
        const top = peak(values);
        return values.map(value => 100 * value / top);
    }

    readonly property var parts: {
        const tr = key => I18n.tr(`tasks.perf.${key}`);
        const list = [
            {
                id: "cpu",
                title: "CPU",
                model: Macd.system?.processor ?? "",
                value: `${Math.round(usage?.cpu_percent ?? 0)}%`,
                graph: cpu,
                figures: [[tr("speed"), now?.frequency_mhz ? `${(now.frequency_mhz / 1000).toFixed(2)} GHz` : "—"], [tr("threads"), String(usage?.cores.length ?? 0)], [I18n.tr("tasks.tab.processes"), String(usage?.count ?? 0)], [tr("uptime"), Units.duration(now?.uptime_seconds ?? 0)], [tr("temperature"), now?.temperature ? `${now.temperature} °C` : "—"]]
            },
            {
                id: "memory",
                title: I18n.tr("system.memory"),
                model: Units.size(usage?.memory_total ?? 0),
                value: `${Math.round(percent(usage?.memory_used ?? 0, usage?.memory_total ?? 0))}%`,
                graph: memory,
                figures: [[tr("used"), Units.size(usage?.memory_used ?? 0)], [tr("available"), Units.size((usage?.memory_total ?? 0) - (usage?.memory_used ?? 0))], [I18n.tr("tasks.cached"), Units.size(usage?.memory_cached ?? 0)], [I18n.tr("tasks.swap"), usage?.swap_total ? `${Units.size(usage.swap_used)} / ${Units.size(usage.swap_total)}` : I18n.tr("tasks.swap.none")]]
            },
            {
                id: "disk",
                title: tr("disk"),
                model: `${Units.size(now?.disk_used ?? 0)} / ${Units.size(now?.disk_total ?? 0)}`,
                value: Units.speed((now?.disk_read ?? 0) + (now?.disk_write ?? 0)),
                top: Units.speed(peak(disk)),
                graph: scaled(disk),
                figures: [[tr("read"), Units.speed(now?.disk_read ?? 0)], [tr("write"), Units.speed(now?.disk_write ?? 0)], [tr("available"), Units.size((now?.disk_total ?? 0) - (now?.disk_used ?? 0))]]
            },
            {
                id: "network",
                title: tr("network"),
                model: "",
                value: Units.speed((now?.download ?? 0) + (now?.upload ?? 0)),
                top: Units.speed(peak(network)),
                graph: scaled(network),
                figures: [[tr("download"), Units.speed(now?.download ?? 0)], [tr("upload"), Units.speed(now?.upload ?? 0)]]
            }
        ];
        if (now?.gpu)
            list.push({
                id: "gpu",
                title: "GPU",
                model: Macd.system?.graphics ?? "",
                value: `${now.gpu.percent}%`,
                graph: gpu,
                figures: [[I18n.tr("system.memory"), `${Units.size(now.gpu.memory_used)} / ${Units.size(now.gpu.memory_total)}`], [tr("temperature"), now.gpu.temperature ? `${now.gpu.temperature} °C` : "—"]]
            });
        return list;
    }
    readonly property var current: parts.find(resource => resource.id === chosen) ?? parts[0]

    spacing: Metrics.space4

    ColumnLayout {
        Layout.alignment: Qt.AlignTop
        Layout.maximumWidth: 190
        Layout.minimumWidth: 190
        spacing: Metrics.space2

        // Counted, so that a new reading does not rebuild the cards and lose the focus.
        Repeater {
            model: root.parts.length

            Rectangle {
                id: card

                required property int index
                readonly property var resource: root.parts[index] ?? null

                Accessible.name: resource?.title ?? ""
                Accessible.role: Accessible.Button
                Accessible.onPressAction: root.chosen = resource.id
                Layout.fillWidth: true
                activeFocusOnTab: true
                border.color: activeFocus ? Colors.borderStrong : "transparent"
                color: root.chosen === resource?.id ? Colors.hover : "transparent"
                implicitHeight: 86
                radius: Metrics.radius

                Keys.onReturnPressed: root.chosen = resource.id
                Keys.onSpacePressed: root.chosen = resource.id

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor

                    onClicked: root.chosen = card.resource.id
                }

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: Metrics.space2
                    spacing: Metrics.space1

                    RowLayout {
                        Label {
                            Layout.fillWidth: true
                            text: card.resource?.title ?? ""
                        }

                        Label {
                            color: Colors.textMuted
                            font.family: Typography.mono
                            font.pixelSize: Typography.caption
                            text: card.resource?.value ?? ""
                        }
                    }

                    Graph {
                        Layout.fillHeight: true
                        Layout.fillWidth: true
                        values: card.resource?.graph ?? []
                    }
                }
            }
        }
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

        ColumnLayout {
            spacing: Metrics.space1

            Label {
                Layout.alignment: Qt.AlignRight
                color: Colors.textFaint
                font.pixelSize: Typography.caption
                text: root.current.top ?? "100%"
            }

            Graph {
                Layout.fillHeight: true
                Layout.fillWidth: true
                grid: true
                values: root.current.graph
            }

            RowLayout {
                Label {
                    Layout.fillWidth: true
                    color: Colors.textFaint
                    font.pixelSize: Typography.caption
                    text: "60 s"
                }

                Label {
                    color: Colors.textFaint
                    font.pixelSize: Typography.caption
                    text: "0"
                }
            }
        }

        // One graph per thread of the processor.
        GridLayout {
            columnSpacing: Metrics.space2
            columns: root.cores.length <= 12 ? 6 : root.cores.length <= 32 ? 8 : 16
            rowSpacing: Metrics.space2
            visible: root.chosen === "cpu"

            Repeater {
                model: root.cores.length

                Graph {
                    id: thread

                    required property int index
                    readonly property var history: root.cores[index] ?? []

                    Layout.fillWidth: true
                    Layout.preferredHeight: 48
                    Layout.preferredWidth: 1
                    values: history

                    Label {
                        anchors.left: parent.left
                        anchors.margins: Metrics.space1
                        anchors.top: parent.top
                        color: Colors.textMuted
                        font.features: Typography.tabular
                        font.pixelSize: Typography.caption
                        text: `${Math.round(thread.history[thread.history.length - 1] ?? 0)}%`
                    }
                }
            }
        }

        GridLayout {
            columnSpacing: Metrics.space4
            columns: 3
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
}
