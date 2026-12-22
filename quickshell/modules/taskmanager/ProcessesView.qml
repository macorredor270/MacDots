pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Processes gathered by application, as the user thinks of them.
ColumnLayout {
    id: root

    // Programs that run unrelated things: ending them together would be a surprise.
    readonly property var generic: /^(sh|bash|zsh|fish|python[0-9.]*|node|java|electron|ruby|perl|wine.*)$/
    readonly property int threads: Math.max(1, Macd.processes?.cores.length ?? 1)
    property string sortKey: "cpu"
    property string selected: ""
    property var unfolded: ({})
    property string message: ""
    readonly property var rows: build(Macd.processes?.processes ?? [], search.text.trim().toLowerCase())
    readonly property var chosen: rows.find(row => row.key === selected) ?? null
    readonly property var signalled: Macd.signalled

    function build(processes: var, wanted: string): var {
        const groups = new Map();
        for (const process of processes) {
            if (![process.name, process.command, process.user, String(process.pid)].some(text => text.toLowerCase().includes(wanted)))
                continue;
            const app = process.command.split(" ")[0].split("/").pop() || process.name;
            const key = generic.test(app) ? `${process.pid}` : `${app}:${process.user}`;
            const group = groups.get(key) ?? {
                key,
                app,
                user: process.user,
                cpu: 0,
                memory: 0,
                members: []
            };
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
        const list = [];
        for (const group of [...groups.values()].sort(orders[sortKey])) {
            list.push({
                key: group.key,
                app: group.app,
                title: group.members.length === 1 ? group.members[0].name : group.app,
                detail: group.members.length === 1 ? group.members[0].command : "",
                count: group.members.length,
                child: false,
                pids: group.members.map(process => process.pid),
                cpu: group.cpu,
                memory: group.memory
            });
            if (group.members.length > 1 && unfolded[group.key])
                for (const process of group.members)
                    list.push({
                        key: `pid:${process.pid}`,
                        app: group.app,
                        title: `${process.name} · ${process.pid}`,
                        detail: process.command,
                        count: 1,
                        child: true,
                        pids: [process.pid],
                        cpu: process.cpu / threads,
                        memory: process.memory
                    });
        }
        return list;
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

    spacing: Metrics.space3

    onSignalledChanged: {
        if (signalled)
            message = I18n.tr(signalled.sent ? "tasks.sent" : "tasks.refused", signalled.signal.toUpperCase(), signalled.pid);
    }
    Component.onCompleted: search.focusInput()

    RowLayout {
        Layout.rightMargin: Metrics.space4 * 2
        spacing: Metrics.space3

        Field {
            id: search

            Layout.fillWidth: true
            placeholder: I18n.tr("tasks.search")

            Keys.onDownPressed: list.forceActiveFocus()
            onCancelled: Windows.close()
        }

        Label {
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: I18n.tr("tasks.count", Macd.processes?.count ?? 0)
        }
    }

    RowLayout {
        Layout.leftMargin: Metrics.space2
        Layout.rightMargin: Metrics.space2
        spacing: Metrics.space3

        Head {
            Layout.fillWidth: true
            key: "name"
            text: I18n.tr("tasks.process")
        }

        Head {
            Layout.preferredWidth: 80
            horizontalAlignment: Text.AlignRight
            key: "cpu"
            text: `CPU ${Math.round(Macd.processes?.cpu_percent ?? 0)}%`
        }

        Head {
            Layout.preferredWidth: 100
            horizontalAlignment: Text.AlignRight
            key: "memory"
            text: I18n.tr("system.memory")
        }
    }

    ListView {
        id: list

        Layout.fillHeight: true
        Layout.fillWidth: true
        activeFocusOnTab: true
        boundsBehavior: Flickable.StopAtBounds
        clip: true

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
            onUnfoldRequested: root.unfold(modelData.key)
        }
    }

    RowLayout {
        spacing: Metrics.space2

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: root.message || (root.chosen ? root.chosen.title : I18n.tr("tasks.choose"))
        }

        Repeater {
            model: ["stop", "cont", "kill", "term"]

            TextButton {
                required property string modelData

                enabled: root.chosen !== null
                primary: modelData === "term" && enabled
                text: I18n.tr(`tasks.${modelData}`)

                onClicked: root.send(modelData)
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
}
