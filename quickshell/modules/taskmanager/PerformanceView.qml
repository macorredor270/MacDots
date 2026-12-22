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
    function scaled(values: var): var {
        const top = Math.max(1024 * 1024, ...values);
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
                figures: [[tr("speed"), now?.frequency_mhz ? `${(now.frequency_mhz / 1000).toFixed(2)} GHz` : "—"], [tr("threads"), String(usage?.cores.length ?? 0)], [I18n.tr("tasks.count", usage?.count ?? 0), ""], [tr("uptime"), Units.duration(now?.uptime_seconds ?? 0)], [tr("temperature"), now?.temperature ? `${now.temperature} °C` : "—"]]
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
                value: `${Math.round(percent(now?.disk_used ?? 0, now?.disk_total ?? 0))}%`,
                graph: scaled(disk),
                figures: [[tr("read"), Units.speed(now?.disk_read ?? 0)], [tr("write"), Units.speed(now?.disk_write ?? 0)], [tr("available"), Units.size((now?.disk_total ?? 0) - (now?.disk_used ?? 0))]]
            },
            {
                id: "network",
                title: tr("network"),
                model: "",
                value: Units.speed(now?.download ?? 0),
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

        Repeater {
            model: root.parts.map(resource => resource.id)

            Rectangle {
                id: card

                required property string modelData
                readonly property var resource: root.parts.find(resource => resource.id === modelData) ?? null

                Accessible.name: resource?.title ?? ""
                Accessible.role: Accessible.Button
                Accessible.onPressAction: root.chosen = modelData
                Layout.fillWidth: true
                activeFocusOnTab: true
                border.color: activeFocus ? Colors.borderStrong : "transparent"
                color: root.chosen === modelData ? Colors.hover : "transparent"
                implicitHeight: 86
                radius: Metrics.radius

                Keys.onReturnPressed: root.chosen = modelData
                Keys.onSpacePressed: root.chosen = modelData

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor

                    onClicked: root.chosen = card.modelData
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

                    Bars {
                        Layout.fillHeight: true
                        Layout.fillWidth: true
                        color: Colors.action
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

            Label {
                font.pixelSize: Typography.title + 2
                font.weight: Font.DemiBold
                text: root.current.title
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                horizontalAlignment: Text.AlignRight
                text: root.current.model
            }
        }

        Bars {
            Layout.fillHeight: true
            Layout.fillWidth: true
            color: Colors.action
            values: root.current.graph
        }

        // One bar per thread of the processor.
        Bars {
            Layout.fillWidth: true
            Layout.preferredHeight: 48
            color: Colors.textMuted
            values: root.usage?.cores ?? []
            visible: root.chosen === "cpu"
        }

        GridLayout {
            columnSpacing: Metrics.space4
            columns: 3
            rowSpacing: Metrics.space3

            Repeater {
                model: root.current.figures.length

                Figure {
                    required property int index
                    // A figure without value is a whole sentence by itself.
                    readonly property var pair: root.current.figures[index] ?? ["", ""]

                    Layout.preferredWidth: 1
                    title: pair[1] ? pair[0] : ""
                    value: pair[1] || pair[0]
                }
            }
        }
    }
}
