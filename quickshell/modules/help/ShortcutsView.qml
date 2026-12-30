import qs.services

Sheet {
    id: root

    property string filter

    readonly property var all: [
        {
            title: "menu.apps",
            rows: [["Super + Space", "shortcuts.launcher"], ["Super + D", "shortcuts.launcher"], ["Super + Return", "shortcuts.terminal"], ["Super + E", "shortcuts.files"], ["Super + ,", "settings.title"], ["Ctrl + Alt + W", "wallpapers.title"], ["Ctrl + Shift + Esc", "tasks.title"], ["Super + M", "chat.title"], ["Super + H", "help.title"]]
        },
        {
            title: "shortcuts.windows",
            rows: [["Super + Tab", "shortcuts.switch"], ["Super + Q", "common.close"], ["Super + F", "shortcuts.fullscreen"], ["Super + V", "shortcuts.float"], ["Super + ← ↑ ↓ →", "shortcuts.focus"], ["Super + Shift + ← ↑ ↓ →", "shortcuts.move"], ["Super + {left}", "shortcuts.drag"], ["Super + {right}", "shortcuts.resize"]]
        },
        {
            title: "shortcuts.workspaces",
            rows: [["Super + 1…0", "shortcuts.go"], ["Super + Shift + 1…0", "shortcuts.send"], ["Super + {wheel}", "shortcuts.next"]]
        },
        {
            title: "shortcuts.capture",
            rows: [["Super + S", "shortcuts.region"], ["Super + Shift + S", "shortcuts.screen"], ["Super + Shift + A", "shortcuts.annotate"], ["Super + Shift + R", "shortcuts.record"], ["Super + Shift + C", "shortcuts.color"], ["Ctrl + Alt + P", "shortcuts.path"]]
        },
        {
            title: "shortcuts.system",
            rows: [["Super + L", "menu.lock"], ["Super + Esc", "settings.session"], ["Super + Shift + E", "session.exit"], ["Super + N", "notifications.title"], ["Super + W", "settings.network"], ["Super + A", "settings.sound"], ["Ctrl + Alt + ↑ ↓", "shortcuts.volume"], ["Super + Shift + V", "shortcuts.clipboard"], ["Super + .", "shortcuts.emoji"], ["Super + Shift + W", "shortcuts.random"]]
        }
    ]

    empty: I18n.tr("shortcuts.none")
    groups: {
        const plain = text => text.toLowerCase().replace(/[\s+]+/g, " ").trim();
        const wanted = plain(filter);
        return all.map(group => {
            const title = I18n.tr(group.title);
            const titlePlain = plain(title);
            return {
                title,
                rows: group.rows.map(([keys, text]) => ({
                            keys: keys.replace(/\{(\w+)\}/, (_, name) => I18n.tr(`shortcuts.${name}`)),
                            text: I18n.tr(text)
                        })).filter(row => wanted === "" || plain(`${row.keys} ${row.text} ${titlePlain}`).includes(wanted))
            };
        }).filter(group => group.rows.length > 0);
    }

    onFilterChanged: contentY = 0
}
