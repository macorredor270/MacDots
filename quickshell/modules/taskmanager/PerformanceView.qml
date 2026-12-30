pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// The resources on the left with their last minutes, the chosen one in full on the right.
FocusScope {
    id: root

    required property var gpu
    required property var gpuMemory

    readonly property var usage: Macd.processes
    readonly property var now: Macd.performance
    readonly property int threads: usage?.cores.length ?? 0
    property string chosen: "cpu"

    function last(values: var): real {
        return values[values.length - 1] ?? 0;
    }

    function sum(values: var): real {
        return values.reduce((total, value) => total + value, 0);
    }

    // The five programs that use the most of something, their processes added up.
    function busiest(field: string): var {
        const totals = new Map();
        for (const process of usage?.processes ?? []) {
            // The program that was run, as the process list does: its own helpers go by other names.
            const app = process.command.split(" ")[0].split("/").pop() || process.name;
            totals.set(app, (totals.get(app) ?? 0) + process[field]);
        }
        return [...totals].sort((a, b) => b[1] - a[1]).slice(0, 5);
    }

    // One resource: up to two series over the same scale, and what else is known about it.
    function resource(id: string, title: string, traffic: bool, series: var, rest: var): var {
        const all = series.reduce((values, one) => values.concat(one.values), []);
        const top = traffic ? Units.speedCeiling(all) : Units.ceiling(all);
        const format = traffic ? value => Units.speed(value) : value => `${Math.round(value)}%`;
        return Object.assign({
            id,
            title,
            model: "",
            // Seconds between readings: the bar's metrics arrive every two.
            interval: 2,
            top,
            format,
            series: series.map(one => Object.assign({
                    graph: one.values.map(value => 100 * value / top)
                }, one))
        }, rest);
    }

    readonly property var parts: {
        const tr = key => I18n.tr(`tasks.perf.${key}`);
        const history = Macd.history;
        const degrees = value => value ? `${value} °C` : "—";
        const percentage = value => `${Math.round(value)}%`;
        const ghz = now?.frequency_mhz ? `${(now.frequency_mhz / 1000).toFixed(2)} GHz` : "—";
        const memory = usage?.memory_total ?? 0;
        const taken = usage?.memory_used ?? 0;
        const list = [resource("cpu", "CPU", false, [
                {
                    name: tr("usage"),
                    values: history.cpu
                }
            ], {
                model: Macd.system?.processor ?? "",
                summary: percentage(last(history.cpu)),
                hasConsumers: true,
                figures: [[tr("speed"), ghz], [tr("temperature"), degrees(now?.temperature)], [I18n.tr("tasks.tab.processes"), String(usage?.count ?? 0)], [tr("uptime"), Units.duration(now?.uptime_seconds ?? 0)]]
            }), resource("memory", I18n.tr("system.memory"), false, [
                {
                    name: tr("usage"),
                    values: history.memory
                }
            ], {
                model: Units.size(memory),
                summary: Units.size(taken),
                hasConsumers: true,
                figures: [[tr("used"), Units.size(taken)], [tr("available"), Units.size(memory - taken)], [I18n.tr("tasks.cached"), Units.size(usage?.memory_cached ?? 0)], [I18n.tr("tasks.swap"), usage?.swap_total ? `${Units.size(usage.swap_used)} / ${Units.size(usage.swap_total)}` : I18n.tr("tasks.swap.none")]]
            })];
        if (now?.gpu)
            list.push(resource("gpu", "GPU", false, [
                {
                    name: tr("usage"),
                    values: gpu
                },
                {
                    name: tr("vram"),
                    values: gpuMemory
                }
            ], {
                model: Macd.system?.graphics ?? "",
                summary: percentage(now.gpu.percent),
                // Only read while this page is open, once a second.
                interval: 1,
                figures: [[tr("vram"), `${Units.size(now.gpu.memory_used)} / ${Units.size(now.gpu.memory_total)}`], [tr("temperature"), degrees(now.gpu.temperature)]]
            }));
        list.push(resource("disk", tr("disk"), true, [
            {
                name: tr("read"),
                values: history.read
            },
            {
                name: tr("write"),
                values: history.write
            }
        ], {
            summary: Units.speed(last(history.read) + last(history.write)),
            figures: [[tr("used"), `${Units.size(now?.disk_used ?? 0)} / ${Units.size(now?.disk_total ?? 0)}`], [tr("available"), Units.size((now?.disk_total ?? 0) - (now?.disk_used ?? 0))], [tr("readTotal"), Units.size(2 * sum(history.read))], [tr("writeTotal"), Units.size(2 * sum(history.write))]]
        }), resource("network", tr("network"), true, [
            {
                name: tr("download"),
                values: history.download
            },
            {
                name: tr("upload"),
                values: history.upload
            }
        ], {
            summary: Units.speed(last(history.download) + last(history.upload)),
            figures: [[tr("downloaded"), Units.size(2 * sum(history.download))], [tr("uploaded"), Units.size(2 * sum(history.upload))]]
        }));
        return list;
    }
    readonly property var current: parts.find(part => part.id === chosen) ?? parts[0]
    readonly property var consumers: current.id === "cpu" ? busiest("cpu").map(([name, value]) => [name, `${(value / Math.max(1, threads)).toFixed(1)}%`]) : current.id === "memory" ? busiest("memory").map(([name, value]) => [name, Units.size(value)]) : []
    // Few readings are spread over at least this many, so that they do not look like noise at one edge.
    readonly property int span: Math.max(30, current.series[0].values.length)
    readonly property int seconds: (span - 1) * current.interval

    focus: true

    Rectangle {
        color: Colors.sidebar
        height: parent.height
        width: 220

        Rectangle {
            anchors.right: parent.right
            color: Colors.line
            height: parent.height
            width: 1
        }
    }

    ColumnLayout {
        spacing: 0
        width: 219 - Metrics.space2 * 2
        x: Metrics.space2
        y: Metrics.space2

        // Counted, so that a new reading does not rebuild the cards and lose the focus.
        Repeater {
            model: root.parts.length

            Rectangle {
                id: card

                function step(by: int): void {
                    const next = root.parts[index + by];
                    if (!next)
                        return;
                    root.chosen = next.id;
                    nextItemInFocusChain(by > 0)?.forceActiveFocus(by > 0 ? Qt.TabFocusReason : Qt.BacktabFocusReason);
                }

                required property int index
                readonly property var part: root.parts[index] ?? null

                Accessible.name: part ? `${part.title}, ${part.summary}` : ""
                Accessible.role: Accessible.Button
                Accessible.onPressAction: {
                    if (part)
                        root.chosen = part.id;
                }
                Layout.fillWidth: true
                activeFocusOnTab: true
                border.color: activeFocus ? Colors.accent : "transparent"
                border.width: 2
                color: root.chosen === part?.id ? Colors.control : mouse.containsMouse ? Colors.hover : "transparent"
                Behavior on color {
                    ColorAnimation {
                        duration: Motion.fast
                    }
                }
                focus: index === 0
                implicitHeight: 56
                radius: Metrics.radiusControl

                Keys.onDownPressed: step(1)
                Keys.onReturnPressed: {
                    if (part)
                        root.chosen = part.id;
                }
                Keys.onUpPressed: step(-1)
                Keys.onSpacePressed: {
                    if (part)
                        root.chosen = part.id;
                }

                MouseArea {
                    id: mouse

                    anchors.fill: parent
                    hoverEnabled: true

                    onClicked: {
                        if (card.part)
                            root.chosen = card.part.id;
                    }
                }

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: Metrics.space2
                    spacing: Metrics.space3

                    Graph {
                        Layout.preferredHeight: 32
                        Layout.preferredWidth: 72
                        other: card.part?.series[1]?.graph ?? []
                        span: Math.max(30, values.length)
                        values: card.part?.series[0].graph ?? []
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Label {
                            Layout.fillWidth: true
                            text: card.part?.title ?? ""
                        }

                        Label {
                            Layout.fillWidth: true
                            color: Colors.textMuted
                            text: card.part?.summary ?? ""
                        }
                    }
                }
            }
        }
    }

    ColumnLayout {
        spacing: Metrics.space2

        anchors {
            bottomMargin: Metrics.space4
            fill: parent
            leftMargin: 220 + Metrics.space6
            rightMargin: Metrics.space6
            topMargin: Metrics.space4
        }

        RowLayout {
            spacing: Metrics.space3

            Label {
                font.pixelSize: Typography.page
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

        // What each line is, with its reading now, its average and its highest.
        Repeater {
            model: root.current.series.length

            RowLayout {
                id: legend

                required property int index
                readonly property var one: root.current.series[index] ?? null
                readonly property var values: one?.values ?? []

                spacing: Metrics.space2

                Rectangle {
                    Layout.preferredHeight: 2
                    Layout.preferredWidth: 12
                    color: legend.index === 0 ? Colors.text : Colors.textMuted
                }

                Label {
                    Layout.preferredWidth: 130
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    text: legend.one?.name ?? ""
                }

                Label {
                    Layout.preferredWidth: 90
                    font.pixelSize: Typography.title
                    horizontalAlignment: Text.AlignRight
                    text: root.current.format(root.last(legend.values))
                }

                Label {
                    Layout.fillWidth: true
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    horizontalAlignment: Text.AlignRight
                    text: I18n.tr("tasks.perf.average", root.current.format(root.sum(legend.values) / Math.max(1, legend.values.length)))
                }

                Label {
                    Layout.preferredWidth: 110
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    horizontalAlignment: Text.AlignRight
                    text: I18n.tr("tasks.perf.peak", root.current.format(Math.max(0, ...legend.values)))
                }
            }
        }

        RowLayout {
            spacing: Metrics.space2

            Graph {
                Layout.fillHeight: true
                Layout.fillWidth: true
                grid: true
                other: root.current.series[1]?.graph ?? []
                span: root.span
                values: root.current.series[0].graph
            }

            ColumnLayout {
                Layout.fillHeight: true
                Layout.fillWidth: false

                Caption {
                    Layout.preferredWidth: 56
                    text: root.current.format(root.current.top)
                }

                Item {
                    Layout.fillHeight: true
                }

                Caption {
                    text: root.current.format(root.current.top / 2)
                }

                Item {
                    Layout.fillHeight: true
                }

                Caption {
                    text: "0"
                }
            }
        }

        RowLayout {
            Layout.rightMargin: 56 + Metrics.space2

            Caption {
                Layout.fillWidth: true
                text: I18n.tr("tasks.perf.ago", root.seconds < 90 ? `${root.seconds} s` : `${Math.round(root.seconds / 60)} min`)
            }

            Caption {
                text: I18n.tr("tasks.perf.now")
            }
        }

        Heading {
            text: I18n.tr("tasks.perf.threads")
            visible: root.current.id === "cpu"
        }

        // What each thread is doing now: the busier, the more tinted.
        RowLayout {
            spacing: 2
            visible: root.current.id === "cpu"

            Repeater {
                model: root.threads

                Rectangle {
                    id: thread

                    required property int index
                    readonly property int load: root.usage?.cores[index] ?? 0

                    Accessible.name: `${index + 1}: ${load}%`
                    Accessible.role: Accessible.StaticText
                    Layout.fillWidth: true
                    Layout.preferredHeight: 28
                    Layout.preferredWidth: 1
                    color: Qt.alpha(Colors.text, 0.06 + 0.5 * load / 100)
                    radius: 2

                    Label {
                        anchors.centerIn: parent
                        font.pixelSize: Typography.small
                        text: thread.load
                        // With many threads there is no room for figures.
                        visible: thread.width > 22
                    }
                }
            }
        }

        RowLayout {
            Layout.topMargin: Metrics.space2
            spacing: Metrics.space6

            ColumnLayout {
                Layout.alignment: Qt.AlignTop
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                spacing: 0
                visible: root.current.hasConsumers === true

                Heading {
                    Layout.bottomMargin: Metrics.space1
                    text: I18n.tr("tasks.perf.top")
                }

                Repeater {
                    model: root.consumers.length

                    RowLayout {
                        id: consumer

                        required property int index
                        readonly property var pair: root.consumers[index] ?? ["", ""]

                        Layout.preferredHeight: 24
                        spacing: Metrics.space2

                        Image {
                            Layout.preferredHeight: 14
                            Layout.preferredWidth: 14
                            asynchronous: true
                            source: Apps.icon(consumer.pair[0]) || Quickshell.iconPath("application-x-executable", true)
                            sourceSize: Qt.size(28, 28)
                        }

                        Label {
                            Layout.fillWidth: true
                            font.pixelSize: Typography.small
                            text: consumer.pair[0]
                        }

                        Label {
                            color: Colors.textMuted
                            font.pixelSize: Typography.small
                            text: consumer.pair[1]
                        }
                    }
                }
            }

            ColumnLayout {
                Layout.alignment: Qt.AlignTop
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                spacing: 0

                Repeater {
                    model: root.current.figures.length

                    RowLayout {
                        id: figure

                        required property int index
                        readonly property var pair: root.current.figures[index] ?? ["", ""]

                        Layout.preferredHeight: 24

                        Label {
                            Layout.fillWidth: true
                            color: Colors.textMuted
                            font.pixelSize: Typography.small
                            text: figure.pair[0]
                        }

                        Label {
                            font.pixelSize: Typography.small
                            text: figure.pair[1]
                        }
                    }
                }
            }
        }
    }

    component Caption: Label {
        color: Colors.textMuted
        font.pixelSize: Typography.small
    }

    component Heading: Label {
        font.pixelSize: Typography.small
        font.weight: Font.DemiBold
    }
}
