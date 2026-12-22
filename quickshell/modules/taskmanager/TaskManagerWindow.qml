pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

LazyLoader {
    id: root

    active: Windows.current === "tasks"

    Modal {
        id: window

        property string sortKey: "cpu"
        property int selected: 0
        property string message: ""
        property var history: new Array(60).fill(0)
        readonly property var usage: Macd.processes
        readonly property var signalled: Macd.signalled
        readonly property var chosen: usage?.processes.find(process => process.pid === selected) ?? null
        readonly property var shown: {
            const wanted = search.text.trim().toLowerCase();
            const list = (usage?.processes ?? []).filter(process => [process.name, process.command, process.user, String(process.pid)].some(text => text.toLowerCase().includes(wanted)));
            const orders = {
                cpu: (a, b) => b.cpu - a.cpu || b.memory - a.memory,
                memory: (a, b) => b.memory - a.memory,
                pid: (a, b) => a.pid - b.pid,
                name: (a, b) => a.name.localeCompare(b.name)
            };
            return list.sort(orders[sortKey]);
        }

        function send(signal: string): void {
            Macd.send("signal_process", {
                pid: selected,
                signal
            });
        }

        preferredHeight: 640
        preferredWidth: 960

        onSignalledChanged: {
            if (signalled)
                message = I18n.tr(signalled.sent ? "tasks.sent" : "tasks.refused", signalled.signal.toUpperCase(), signalled.pid);
        }
        onUsageChanged: {
            if (usage)
                history = [...history.slice(1), usage.cpu_percent];
        }
        Component.onCompleted: search.focusInput()
        Component.onDestruction: {
            Macd.processes = null;
            Macd.signalled = null;
        }

        Timer {
            interval: 1000
            repeat: true
            running: true
            triggeredOnStart: true

            onTriggered: Macd.send("get_processes", {})
        }

        // The first answer has nothing to compare with.
        Timer {
            interval: 250
            running: true

            onTriggered: Macd.send("get_processes", {})
        }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Metrics.space4
            spacing: Metrics.space3

            RowLayout {
                spacing: Metrics.space2

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    Label {
                        Layout.fillWidth: true
                        font.pixelSize: Typography.title
                        font.weight: Font.DemiBold
                        text: I18n.tr("tasks.title")
                    }

                    Label {
                        color: Colors.textMuted
                        font.pixelSize: Typography.small
                        text: I18n.tr("tasks.count", window.usage?.count ?? 0)
                    }
                }

                Field {
                    id: search

                    Layout.preferredWidth: 280
                    placeholder: I18n.tr("tasks.search")

                    Keys.onDownPressed: list.forceActiveFocus()
                    onCancelled: Windows.close()
                }

                IconButton {
                    icon: "close"
                    label: I18n.tr("common.close")

                    onClicked: Windows.close()
                }
            }

            RowLayout {
                Layout.fillHeight: false
                spacing: Metrics.space3
                uniformCellSizes: true

                Panel {
                    percent: window.usage?.cpu_percent ?? 0
                    title: "CPU"

                    Bars {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 48
                        color: Colors.action
                        values: window.history
                    }

                    Bars {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 18
                        color: Colors.textMuted
                        values: window.usage?.cores ?? []
                    }
                }

                Panel {
                    percent: window.usage ? 100 * window.usage.memory_used / window.usage.memory_total : 0
                    title: I18n.tr("system.memory")

                    Meter {
                        Layout.fillWidth: true
                        percent: window.usage ? 100 * window.usage.memory_used / window.usage.memory_total : 0
                    }

                    Item {
                        Layout.fillHeight: true
                    }

                    RowLayout {
                        uniformCellSizes: true

                        Figure {
                            title: "RAM"
                            value: `${Units.size(window.usage?.memory_used ?? 0)} / ${Units.size(window.usage?.memory_total ?? 0)}`
                        }

                        Figure {
                            title: I18n.tr("tasks.cached")
                            value: `${Units.size(window.usage?.memory_cached ?? 0)}`
                        }

                        Figure {
                            title: I18n.tr("tasks.swap")
                            value: window.usage?.swap_total ? `${Units.size(window.usage.swap_used)} / ${Units.size(window.usage.swap_total)}` : I18n.tr("tasks.swap.none")
                        }
                    }
                }
            }

            ColumnLayout {
                spacing: 0

                RowLayout {
                    Layout.leftMargin: Metrics.space2
                    Layout.rightMargin: Metrics.space2
                    spacing: Metrics.space3

                    Repeater {
                        model: [
                            {
                                id: "pid",
                                text: "PID",
                                width: 64
                            },
                            {
                                id: "name",
                                text: I18n.tr("tasks.process")
                            },
                            {
                                text: I18n.tr("tasks.user"),
                                width: 90
                            },
                            {
                                text: I18n.tr("tasks.state"),
                                width: 40
                            },
                            {
                                id: "cpu",
                                text: "CPU %",
                                width: 70,
                                end: true
                            },
                            {
                                id: "memory",
                                text: "RAM",
                                width: 80,
                                end: true
                            }
                        ]

                        Label {
                            id: head

                            required property var modelData
                            readonly property bool sorts: modelData.id !== undefined

                            Accessible.name: text
                            Accessible.role: sorts ? Accessible.Button : Accessible.StaticText
                            Accessible.onPressAction: window.sortKey = modelData.id
                            Layout.fillWidth: !modelData.width
                            Layout.preferredWidth: modelData.width ?? -1
                            activeFocusOnTab: sorts
                            color: activeFocus || sorts && window.sortKey === modelData.id ? Colors.text : Colors.textFaint
                            font.pixelSize: Typography.caption
                            horizontalAlignment: modelData.end ? Text.AlignRight : Text.AlignLeft
                            text: modelData.text

                            Keys.onReturnPressed: window.sortKey = modelData.id
                            Keys.onSpacePressed: window.sortKey = modelData.id

                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                enabled: head.sorts

                                onClicked: window.sortKey = head.modelData.id
                            }
                        }
                    }
                }

                ListView {
                    id: list

                    Layout.fillHeight: true
                    Layout.fillWidth: true
                    Layout.topMargin: Metrics.space1
                    activeFocusOnTab: true
                    boundsBehavior: Flickable.StopAtBounds
                    clip: true

                    Keys.onReturnPressed: {
                        window.message = "";
                        window.selected = window.shown[currentIndex]?.pid ?? 0;
                    }

                    // Rows stay the same while only their numbers change.
                    model: ScriptModel {
                        objectProp: "pid"
                        values: window.shown
                    }
                    delegate: ProcessRow {
                        required property int index
                        required property var modelData

                        current: ListView.isCurrentItem && list.activeFocus
                        process: modelData
                        selected: window.selected === modelData.pid
                        width: list.width

                        onClicked: {
                            window.message = "";
                            list.currentIndex = index;
                            window.selected = selected ? 0 : modelData.pid;
                        }
                    }
                }
            }

            RowLayout {
                spacing: Metrics.space2

                Label {
                    Layout.fillWidth: true
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    text: window.message || (window.chosen ? `${window.chosen.name} · PID ${window.chosen.pid}` : I18n.tr("tasks.choose"))
                }

                Repeater {
                    model: ["stop", "cont", "term", "kill"]

                    TextButton {
                        required property string modelData

                        enabled: window.chosen !== null
                        text: I18n.tr(`tasks.${modelData}`)

                        onClicked: window.send(modelData)
                    }
                }
            }
        }
    }
}
