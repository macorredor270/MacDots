pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// Processes gathered by application, as the user thinks of them.
FocusScope {
    id: root

    required property string wanted
    // Programs that run unrelated things: ending them together would be a surprise.
    readonly property var generic: /^(sh|bash|zsh|fish|python[0-9.]*|node|java|electron|ruby|perl|wine.*)$/
    readonly property var usage: Macd.processes
    readonly property int threads: Math.max(1, usage?.cores.length ?? 1)
    property string sortKey: "memory"
    property bool descending: true
    property string selected
    property var unfolded: ({})
    property string message
    readonly property var rows: build(usage?.processes ?? [], wanted)
    readonly property var chosen: rows.find(row => row.key === selected && !row.header) ?? null
    readonly property var signalled: Macd.signalled

    function build(processes: var, wanted: string): var {
        const windows = Workspaces.windowClassesMap();
        const groups = new Map();
        for (const process of processes) {
            // Kernel threads have no memory of their own and nothing to be done with them.
            if (process.memory === 0)
                continue;
            if (wanted !== "" && ![process.name, process.command, process.user, String(process.pid)].some(text => text.toLowerCase().includes(wanted)))
                continue;
            const app = process.command.split(" ")[0].split("/").pop() || process.name;
            const key = generic.test(app) ? `${process.pid}` : `${app}:${process.user}`;
            const group = groups.get(key) ?? {
                key,
                app,
                window: "",
                title: "",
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
        for (const group of groups.values())
            group.title = group.window && Apps.title(group.window).replace(/ \(.*\)$/, "") || group.app;
        const dir = descending ? -1 : 1;
        const orders = {
            cpu: (a, b) => dir * (a.cpu - b.cpu || a.memory - b.memory),
            memory: (a, b) => dir * (a.memory - b.memory),
            name: (a, b) => dir * a.title.localeCompare(b.title),
            pid: (a, b) => dir * (a.members[0].pid - b.members[0].pid),
            user: (a, b) => dir * a.user.localeCompare(b.user) || b.memory - a.memory
        };
        const compare = orders[sortKey] ?? orders.memory;
        const sorted = [...groups.values()].sort(compare);
        const list = [];
        for (const apps of [true, false]) {
            const section = sorted.filter(group => (group.window !== "") === apps);
            if (section.length === 0)
                continue;
            list.push({
                key: apps ? "#apps" : "#background",
                header: true,
                title: I18n.tr(apps ? "tasks.group.apps" : "tasks.group.background"),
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
            title: group.title,
            detail: single?.command ?? "",
            pid: single?.pid ?? 0,
            user: group.user,
            count: group.members.length,
            child: false,
            paused: group.members.every(process => process.state === "T"),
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
                pid: process.pid,
                user: process.user,
                count: 1,
                child: true,
                paused: process.state === "T",
                pids: [process.pid],
                cpu: process.cpu / threads,
                memory: process.memory
            });
    }

    function unfold(key: string): void {
        const next = Object.assign({}, unfolded);
        if (next[key])
            delete next[key];
        else
            next[key] = true;
        unfolded = next;
    }

    function send(signal: string): void {
        message = "";
        for (const pid of chosen?.pids ?? [])
            Macd.send("signal_process", {
                pid,
                signal
            });
    }

    // The rows change places every second: what is chosen is a program, not a position.
    function step(by: int): void {
        let index = rows.findIndex(row => row.key === selected);
        if (index < 0)
            index = by > 0 ? -1 : rows.length;
        const way = Math.sign(by);
        index = Math.max(0, Math.min(rows.length - 1, index + by));
        if (rows[index]?.header)
            index = rows[index + way] ? index + way : index - way;
        if (!rows[index])
            return;
        selected = rows[index].key;
        // The name of the section too, at the top.
        list.positionViewAtIndex(index === 1 ? 0 : index, ListView.Contain);
    }

    focus: true

    Component.onCompleted: Workspaces.refreshWindows()
    onSelectedChanged: message = ""
    onSignalledChanged: {
        // When it works, the list shows it.
        if (signalled && !signalled.sent)
            message = I18n.tr("tasks.refused", signalled.signal.toUpperCase(), signalled.pid);
    }
    onUsageChanged: {
        const keys = Object.keys(unfolded);
        if (keys.length === 0)
            return;
        const alive = new Set(rows.map(row => row.key));
        if (keys.every(key => alive.has(key)))
            return;
        const next = {};
        for (const key of keys) {
            if (alive.has(key))
                next[key] = true;
        }
        unfolded = next;
    }

    Connections {
        function onProcessesChanged(): void {
            Workspaces.refreshWindows();
        }

        target: Macd
    }

    TableHead {
        id: head

        columns: [
            {
                key: "name",
                text: I18n.tr("tasks.process")
            },
            {
                key: "pid",
                text: "PID",
                width: 64,
                number: true
            },
            {
                key: "user",
                text: I18n.tr("tasks.user"),
                width: 96
            },
            {
                key: "cpu",
                text: "CPU",
                width: 64,
                number: true
            },
            {
                key: "memory",
                text: I18n.tr("system.memory"),
                width: 88,
                number: true
            }
        ]
        descending: root.descending
        sortKey: root.sortKey
        width: parent.width

        onSorted: (key, descending) => {
            root.sortKey = key;
            root.descending = descending;
            list.positionViewAtBeginning();
        }
    }

    ListView {
        id: list

        activeFocusOnTab: true
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        currentIndex: -1
        focus: true

        Keys.onPressed: event => {
            const page = Math.floor(height / Metrics.control) - 1;
            const row = root.chosen;
            switch (event.key) {
            case Qt.Key_Down:
                root.step(1);
                break;
            case Qt.Key_Up:
                root.step(-1);
                break;
            case Qt.Key_PageDown:
                root.step(page);
                break;
            case Qt.Key_PageUp:
                root.step(-page);
                break;
            case Qt.Key_Home:
                root.step(-root.rows.length);
                break;
            case Qt.Key_End:
                root.step(root.rows.length);
                break;
            case Qt.Key_Left:
                if (root.unfolded[row?.key])
                    root.unfold(row.key);
                break;
            case Qt.Key_Right:
                if (row?.count > 1 && !root.unfolded[row.key])
                    root.unfold(row.key);
                break;
            case Qt.Key_Return:
                if (row?.count > 1)
                    root.unfold(row.key);
                break;
            case Qt.Key_Delete:
                root.send("term");
                break;
            case Qt.Key_Menu:
                if (row)
                    menu.openAt(Qt.point(width / 3, list.y + Math.max(0, root.rows.indexOf(row) * Metrics.control - contentY)));
                break;
            default:
                return;
            }
            event.accepted = true;
        }

        // Rows stay the same while only their numbers change.
        model: ScriptModel {
            objectProp: "key"
            values: root.rows
        }
        delegate: ProcessRow {
            id: item

            required property var modelData

            focused: list.activeFocus
            row: modelData
            selected: root.selected === modelData.key
            unfolded: root.unfolded[modelData.key] ?? false
            width: list.width

            onClicked: {
                list.forceActiveFocus();
                root.selected = modelData.key;
            }
            onMenuRequested: (x, y) => {
                clicked();
                menu.openAt(item.mapToItem(root, x, y));
            }
            onUnfoldRequested: root.unfold(modelData.key)
        }

        anchors {
            bottom: foot.top
            left: parent.left
            right: parent.right
            top: head.bottom
        }
    }

    ScrollMark {
        view: list
    }

    Label {
        anchors.centerIn: list
        color: Colors.textMuted
        text: I18n.tr("tasks.none")
        visible: root.usage && root.rows.length === 0
    }

    Rectangle {
        id: foot

        anchors.bottom: parent.bottom
        color: Colors.sidebar
        height: Metrics.header
        width: parent.width

        Separator {
            width: parent.width
        }

        Row {
            spacing: Metrics.space6
            visible: root.message === "" && root.usage !== null

            anchors {
                left: parent.left
                leftMargin: Metrics.space3
                verticalCenter: parent.verticalCenter
            }

            Row {
                spacing: Metrics.space2

                Label {
                    color: Colors.textMuted
                    text: I18n.tr("tasks.tab.processes")
                }

                Label {
                    text: root.usage ? String(root.usage.count) : ""
                }
            }

            Row {
                spacing: Metrics.space2

                Label {
                    color: Colors.textMuted
                    text: "CPU"
                }

                Label {
                    text: root.usage ? `${root.usage.cpu_percent}%` : ""
                }
            }

            Row {
                spacing: Metrics.space2

                Label {
                    color: Colors.textMuted
                    text: I18n.tr("system.memory")
                }

                Label {
                    text: root.usage ? `${Units.size(root.usage.memory_used)} / ${Units.size(root.usage.memory_total)}` : ""
                }
            }
        }

        Label {
            text: root.message

            anchors {
                left: parent.left
                leftMargin: Metrics.space3
                right: end.left
                rightMargin: Metrics.space3
                verticalCenter: parent.verticalCenter
            }
        }

        TextButton {
            id: end

            enabled: root.chosen !== null
            text: I18n.tr("tasks.term")

            anchors {
                right: parent.right
                rightMargin: Metrics.space2
                verticalCenter: parent.verticalCenter
            }

            onClicked: root.send("term")
        }
    }

    Menu {
        id: menu

        width: 200

        Repeater {
            model: ["term", "kill", root.chosen?.paused ? "cont" : "stop"]

            ListRow {
                required property string modelData

                markable: false
                text: I18n.tr(`tasks.${modelData}`)
                width: parent?.width ?? 0

                onClicked: {
                    menu.close();
                    root.send(modelData);
                }
            }
        }
    }
}
