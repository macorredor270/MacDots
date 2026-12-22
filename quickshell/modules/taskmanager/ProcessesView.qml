pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Processes gathered by application, as the user thinks of them.
Item {
    id: root

    // Programs that run unrelated things: ending them together would be a surprise.
    readonly property var generic: /^(sh|bash|zsh|fish|python[0-9.]*|node|java|electron|ruby|perl|wine.*)$/
    readonly property int threads: Math.max(1, Macd.processes?.cores.length ?? 1)
    property string sortKey: "memory"
    property string selected: ""
    property var unfolded: ({})
    property string message: ""
    readonly property var rows: build(Macd.processes?.processes ?? [], search.text.trim().toLowerCase(), Workspaces.windowClasses)
    readonly property var chosen: rows.find(row => row.key === selected && !row.header) ?? null
    readonly property var signalled: Macd.signalled

    function build(processes: var, wanted: string, windows: var): var {
        const groups = new Map();
        for (const process of processes) {
            // Kernel threads have no memory of their own and nothing to be done with them.
            if (process.memory === 0)
                continue;
            if (![process.name, process.command, process.user, String(process.pid)].some(text => text.toLowerCase().includes(wanted)))
                continue;
            const app = process.command.split(" ")[0].split("/").pop() || process.name;
            const key = generic.test(app) ? `${process.pid}` : `${app}:${process.user}`;
            const group = groups.get(key) ?? {
                key,
                app,
                window: "",
                user: process.user,
                cpu: 0,
                memory: 0,
                members: []
            };
            group.window = windows.get(process.pid) ?? group.window;
            group.cpu += process.cpu / threads;
            group.memory += process.memory;
            group.members.push(process);
            groups.set(key, group);
        }
        const orders = {
            cpu: (a, b) => b.cpu - a.cpu || b.memory - a.memory,
            memory: (a, b) => b.memory - a.memory,
            name: (a, b) => a.app.localeCompare(b.app)
        };
        const sorted = [...groups.values()].sort(orders[sortKey]);
        const list = [];
        for (const apps of [true, false]) {
            const section = sorted.filter(group => (group.window !== "") === apps);
            if (section.length === 0)
                continue;
            list.push({
                key: apps ? "#apps" : "#background",
                header: true,
                title: `${I18n.tr(apps ? "tasks.group.apps" : "tasks.group.background")} (${section.length})`,
                pids: []
            });
            for (const group of section)
                add(list, group);
        }
        return list;
    }

    function add(list: var, group: var): void {
        const single = group.members.length === 1 ? group.members[0] : null;
        list.push({
            key: group.key,
            header: false,
            app: group.window || group.app,
            title: group.window && Apps.title(group.window).replace(/ \(.*\)$/, "") || group.app,
            detail: single?.command ?? "",
            pid: single ? String(single.pid) : "",
            user: group.user,
            count: group.members.length,
            child: false,
            pids: group.members.map(process => process.pid),
            cpu: group.cpu,
            memory: group.memory
        });
        if (single || !unfolded[group.key])
            return;
        for (const process of group.members)
            list.push({
                key: `pid:${process.pid}`,
                header: false,
                app: group.app,
                title: process.name,
                detail: process.command,
                pid: String(process.pid),
                user: process.user,
                count: 1,
                child: true,
                pids: [process.pid],
                cpu: process.cpu / threads,
                memory: process.memory
            });
    }

    function unfold(key: string): void {
        unfolded = Object.assign({}, unfolded, {
            [key]: !unfolded[key]
        });
    }

    function send(signal: string): void {
        message = "";
        for (const pid of chosen?.pids ?? [])
            Macd.send("signal_process", {
                pid,
                signal
            });
    }

    function openMenu(row: var, at: point): void {
        selected = row.key;
        menu.x = Math.min(at.x, width - menu.width);
        menu.y = Math.min(at.y, height - menu.height);
        menu.visible = true;
        menu.forceActiveFocus();
    }

    onSignalledChanged: {
        if (signalled)
            message = I18n.tr(signalled.sent ? "tasks.sent" : "tasks.refused", signalled.signal.toUpperCase(), signalled.pid);
    }
    Component.onCompleted: {
        Workspaces.refreshWindows();
        search.focusInput();
    }

    Connections {
        function onProcessesChanged(): void {
            Workspaces.refreshWindows();
        }

        target: Macd
    }

    ColumnLayout {
        id: column

        anchors.fill: parent
        spacing: Metrics.space2

        RowLayout {
            Layout.rightMargin: Metrics.space4 * 2
            spacing: Metrics.space2

            Field {
                id: search

                Layout.fillWidth: true
                placeholder: I18n.tr("tasks.search")

                Keys.onDownPressed: list.forceActiveFocus()
                onCancelled: Windows.close()
            }

            TextButton {
                enabled: root.chosen !== null
                primary: enabled
                text: I18n.tr("tasks.term")

                onClicked: root.send("term")
            }
        }

        RowLayout {
            Layout.leftMargin: Metrics.space2
            Layout.rightMargin: Metrics.space2
            spacing: Metrics.space3

            Head {
                Layout.alignment: Qt.AlignBottom
                Layout.fillWidth: true
                key: "name"
                text: I18n.tr("tasks.process")
            }

            Label {
                Layout.alignment: Qt.AlignBottom
                Layout.preferredWidth: 60
                color: Colors.textFaint
                font.pixelSize: Typography.caption
                horizontalAlignment: Text.AlignRight
                text: "PID"
            }

            Label {
                Layout.alignment: Qt.AlignBottom
                Layout.preferredWidth: 70
                color: Colors.textFaint
                font.pixelSize: Typography.caption
                text: I18n.tr("tasks.user")
            }

            Total {
                Layout.preferredWidth: 80
                key: "cpu"
                text: "CPU"
                value: Macd.processes?.cpu_percent ?? 0
            }

            Total {
                Layout.preferredWidth: 80
                key: "memory"
                text: I18n.tr("system.memory")
                value: Macd.processes ? 100 * Macd.processes.memory_used / Macd.processes.memory_total : 0
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Colors.border
        }

        ListView {
            id: list

            Layout.fillHeight: true
            Layout.fillWidth: true
            activeFocusOnTab: true
            boundsBehavior: Flickable.StopAtBounds
            clip: true

            Keys.onDeletePressed: root.send("term")
            Keys.onMenuPressed: {
                const row = root.rows[currentIndex];
                if (row && !row.header)
                    root.openMenu(row, currentItem.mapToItem(root, width / 3, 0));
            }
            Keys.onLeftPressed: {
                const row = root.rows[currentIndex];
                if (row && root.unfolded[row.key])
                    root.unfold(row.key);
            }
            Keys.onRightPressed: {
                const row = root.rows[currentIndex];
                if (row && row.count > 1 && !root.unfolded[row.key])
                    root.unfold(row.key);
            }
            Keys.onReturnPressed: root.selected = root.rows[currentIndex]?.key ?? ""

            // Rows stay the same while only their numbers change.
            model: ScriptModel {
                objectProp: "key"
                values: root.rows
            }
            delegate: ProcessRow {
                id: item

                required property int index
                required property var modelData

                current: ListView.isCurrentItem && list.activeFocus
                row: modelData
                selected: root.selected === modelData.key
                unfolded: root.unfolded[modelData.key] ?? false
                width: list.width

                onClicked: {
                    root.message = "";
                    list.currentIndex = index;
                    root.selected = selected ? "" : modelData.key;
                }
                onMenuRequested: (x, y) => root.openMenu(modelData, item.mapToItem(root, x, y))
                onUnfoldRequested: root.unfold(modelData.key)
            }
        }

        Label {
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: root.message
            visible: text !== ""
        }
    }

    // A click anywhere else puts the menu away.
    MouseArea {
        acceptedButtons: Qt.AllButtons
        anchors.fill: parent
        visible: menu.visible

        onClicked: menu.visible = false
    }

    Rectangle {
        id: menu

        border.color: Colors.borderStrong
        color: Colors.card
        height: entries.implicitHeight + Metrics.space2
        radius: Metrics.radius
        visible: false
        width: 190

        Keys.onEscapePressed: visible = false

        ColumnLayout {
            id: entries

            anchors.fill: parent
            anchors.margins: Metrics.space1
            spacing: 0

            Repeater {
                model: ["term", "kill", "stop", "cont"]

                ListRow {
                    required property string modelData

                    Layout.fillWidth: true
                    markable: false
                    text: I18n.tr(`tasks.${modelData}`)

                    onClicked: {
                        menu.visible = false;
                        root.send(modelData);
                    }
                }
            }
        }
    }

    component Head: Label {
        required property string key

        Accessible.name: text
        Accessible.role: Accessible.Button
        Accessible.onPressAction: root.sortKey = key
        activeFocusOnTab: true
        color: activeFocus || root.sortKey === key ? Colors.text : Colors.textFaint
        font.pixelSize: Typography.caption

        Keys.onReturnPressed: root.sortKey = key
        Keys.onSpacePressed: root.sortKey = key

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor

            onClicked: root.sortKey = parent.key
        }
    }

    component Total: ColumnLayout {
        id: total

        required property string key
        required property string text
        required property real value

        spacing: 0

        Label {
            Layout.alignment: Qt.AlignRight
            font.features: Typography.tabular
            font.pixelSize: Typography.heading
            text: `${Math.round(total.value)}%`
        }

        Head {
            Layout.alignment: Qt.AlignRight
            key: total.key
            text: total.text
        }
    }
}
