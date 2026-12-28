pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Io
import qs.utils

// What can be opened from the start panel, and what is being looked for.
Singleton {
    id: root

    property bool opened
    // Still on screen, fading out: the list stays until the end.
    property bool shown
    property ShellScreen screen: null
    // "" is any search; "windows" and "clipboard" list only that.
    property string mode
    property string query
    // Waiting for a yes: "suspend", "reboot", "poweroff" or "exit".
    property string asking

    readonly property var entries: {
        if (!opened && !shown)
            return [];
        if (asking)
            return answers;
        switch (mode) {
        case "windows":
            return windows;
        case "clipboard":
            return copied;
        }
        if (query)
            return [...windows, ...apps, ...actions, ...tasks];
        // Nothing typed yet: core MacDots system apps pinned first, followed by user apps by usage.
        const sortedApps = [...apps].sort((a, b) => (uses[b.key] ?? 0) - (uses[a.key] ?? 0) || a.text.localeCompare(b.text));
        return [...systemApps, ...sortedApps];
    }

    // The core MacDots applications, always pinned at the top of the launcher.
    readonly property var systemApps: [
        {
            key: "chat.title",
            text: I18n.tr("chat.title"),
            detail: Chat.unread ? I18n.tr("home.unread", Chat.unread) : "MacDots",
            words: "macdots mensajes messages",
            icon: "chat",
            run: () => Windows.show("chat")
        },
        {
            key: "tasks.title",
            text: I18n.tr("tasks.title"),
            detail: "MacDots",
            icon: "cpu",
            run: () => Windows.show("tasks")
        },
        {
            key: "updates.title",
            text: I18n.tr("updates.title"),
            detail: "MacDots",
            icon: "download",
            run: () => Windows.show("updater")
        },
        {
            key: "help.title",
            text: I18n.tr("help.title"),
            detail: "MacDots",
            icon: "help",
            run: () => Windows.show("welcome")
        }
    ]
    readonly property var results: Search.rank(query, entries, mode === "clipboard" ? {} : uses)

    // Waits for this screen to leave: it would be in the picture, and it gives the focus back on its way out.
    property var after: null

    onShownChanged: {
        if (shown || !after)
            return;
        after();
        after = null;
    }

    property var uses: ({})
    property var copied: []

    // System utilities and duplicates that clutter application launchers.
    readonly property var hiddenApps: ({
            "avahi-discover": true,
            "bssh": true,
            "bvnc": true,
            "cmake-gui": true,
            "foot-server": true,
            "footclient": true,
            "gcr-prompter": true,
            "gcr-viewer": true,
            "jconsole-java-openjdk": true,
            "jshell-java-openjdk": true,
            "kitty-open": true,
            "lstopo": true,
            "nvidia-settings": true,
            "org.freedesktop.Xwayland": true,
            "org.gnupg.pinentry-qt": true,
            "org.kde.polkit-kde-authentication-agent-1": true,
            "org.quickshell": true,
            "qt5ct": true,
            "qt6ct": true,
            "qv4l2": true,
            "qvidcap": true,
            "rofi": true,
            "rofi-theme-selector": true,
            "scrcpy-console": true,
            "uuctl": true,
            "vkcube": true,
            "vkcubepp": true,
            "xdg-desktop-portal-gtk": true,
            "xgps": true,
            "xgpsspeed": true
        })

    readonly property var apps: {
        const seen = {};
        const list = [];
        for (const app of DesktopEntries.applications.values) {
            if (!app.name || app.noDisplay || hiddenApps[app.id])
                continue;
            // MacDots apps already live in `actions` with native icons and translations.
            if (app.id.startsWith("dev.macorredor.MacDots.") || app.id.startsWith("userapp-"))
                continue;
            const norm = app.name.toLowerCase();
            if (seen[norm])
                continue;
            seen[norm] = true;
            list.push({
                key: app.id,
                text: app.name,
                detail: app.genericName,
                words: app.keywords.join(" "),
                image: app.icon ? Quickshell.iconPath(app.icon, true) : "",
                icon: "desktop",
                run: () => app.runInTerminal ? Quickshell.execDetached(["kitty", "-e", ...app.command]) : app.execute()
            });
        }
        return list.sort((a, b) => a.text.localeCompare(b.text));
    }

    // "New private window" and the like, that each application declares.
    readonly property var tasks: [].concat(...DesktopEntries.applications.values.filter(app => app.name && !app.noDisplay && !hiddenApps[app.id] && !app.id.startsWith("dev.macorredor.MacDots.")).map(app => app.actions.map(action => ({
                    key: `${app.id}/${action.id}`,
                    text: action.name,
                    detail: app.name,
                    image: app.icon ? Quickshell.iconPath(app.icon, true) : "",
                    icon: "desktop",
                    run: () => action.execute()
                }))))

    // The last one used first, and at the end the one in front: Enter goes to the previous.
    readonly property var windows: Hyprland.toplevels.values.filter(window => window.wayland).map(window => ({
                key: `window/${window.address}`,
                text: window.title || window.wayland.appId,
                detail: I18n.tr("home.window", window.workspace?.name ?? ""),
                words: `${window.wayland.appId} ${Apps.title(window.wayland.appId)}`,
                image: Apps.icon(window.wayland.appId),
                icon: "desktop",
                order: window.activated ? Infinity : window.lastIpcObject.focusHistoryID ?? 0,
                run: () => after = () => window.wayland.activate()
            })).sort((a, b) => a.order - b.order)

    readonly property var actions: [...[["desktop", "desktop"], ["bar", "bar"], ["displays", "display"], ["input", "keyboard"], ["lock", "lock"], ["terminal", "terminal"], ["sound", "vol"], ["network", "wifi"], ["session", "power"], ["security", "shield"], ["community", "chat"], ["diagnostics", "pulse"], ["about", "info"]].map(([page, icon]) => action(`settings.${page}`, icon, "settings.title", () => Windows.openApp("settings", page))), action("settings.title", "settings", "", () => Windows.show("settings")), action("wallpapers.title", "image", "", () => Windows.show("wallpapers")), action("tasks.title", "cpu", "", () => Windows.show("tasks")), action("updates.title", "download", "", () => Windows.show("updater")), action("help.title", "help", "", () => Windows.show("welcome")), action("chat.title", "chat", "", () => Windows.show("chat")), action("system.title", "pulse", "", () => Popovers.toggleOn("system", screen)), action("notifications.title", "bell", "", () => Popovers.toggleOn("notifications", screen)), action("shortcuts.clipboard", "copy", "", () => open("clipboard")), action("shortcuts.random", "shuffle", "wallpapers.title", () => Macd.send("random_wallpaper", {})), action("settings.dnd", "bell-off", "", () => Macd.set("dnd", !Macd.settings.dnd)), action("settings.nightLight", "moon", "", () => Macd.set("nightLight", !Macd.settings.nightLight)), shot("shortcuts.region", ["mac", "screenshot", "region"]), shot("shortcuts.screen", ["mac", "screenshot", "full"]), shot("shortcuts.annotate", ["mac", "anotar"]), shot("shortcuts.record", ["mac", "grabar"]), shot("shortcuts.color", ["mac", "color"]), action("menu.lock", "lock", "", () => Quickshell.execDetached(["mac", "shell", "lock"])), action("session.suspend", "moon", "", () => ask("suspend")), action("session.reboot", "refresh", "", () => ask("reboot")), action("session.off", "power", "", () => ask("poweroff")), action("session.exit", "power", "", () => ask("exit"))]

    // "No" is the one chosen: holding Enter down must not turn the computer off.
    readonly property var answers: [
        {
            key: "no",
            text: I18n.tr("common.no"),
            run: () => {}
        },
        {
            key: "yes",
            text: I18n.tr("common.yes"),
            run: () => asking === "exit" ? Hyprland.dispatch("hl.dsp.exit()") : Quickshell.execDetached(["systemctl", asking])
        }
    ]

    function action(text: string, icon: string, detail: string, run: var): var {
        return {
            key: text,
            text: I18n.tr(text),
            detail: detail ? I18n.tr(detail) : "",
            icon,
            run
        };
    }

    function shot(text: string, command: list<string>): var {
        return action(text, "display", "shortcuts.capture", () => after = () => Quickshell.execDetached(command));
    }

    function open(mode: string): void {
        Popovers.close();
        Workspaces.refreshWindows();
        screen = Screens.focused;
        query = "";
        asking = "";
        root.mode = mode;
        if (mode === "clipboard")
            history.running = true;
        opened = true;
    }

    function close(): void {
        opened = false;
    }

    function toggle(mode: string): void {
        if (opened && root.mode === mode)
            close();
        else
            open(mode);
    }

    // One step back: the question, what is typed, the list, and out.
    function back(): void {
        if (asking)
            asking = "";
        else if (query)
            query = "";
        else
            close();
    }

    function ask(what: string): void {
        query = "";
        asking = what;
        opened = true;
    }

    function run(entry: var): void {
        // It closes first: what it runs may open it again, with a question or a list.
        const action = entry.run;
        close();
        action();
        if (asking || mode === "clipboard" || entry.key.startsWith("window/"))
            return;
        uses = Object.assign({}, uses, {
            [entry.key]: (uses[entry.key] ?? 0) + 1
        });
        saved.setText(JSON.stringify(uses));
    }

    FileView {
        id: saved

        path: `${Quickshell.env("XDG_STATE_HOME") || `${Quickshell.env("HOME")}/.local/state`}/macdots/home.json`
        // There is none until something is opened.
        printErrors: false

        onLoaded: root.uses = JSON.parse(text())
    }

    Process {
        id: history

        command: ["sh", "-c", "dir=\"${XDG_RUNTIME_DIR:-/tmp}/macdots-clip\"; mkdir -p \"$dir\"; cliphist list | awk -F '\\t' 'NR<=40 {print}' | while IFS=\"$(printf '\\t')\" read -r id rest; do case \"$rest\" in '[[ binary data '*) ext=$(printf '%s' \"$rest\" | awk '{print tolower($(NF-1))}'); f=\"$dir/$id.$ext\"; [ -s \"$f\" ] || printf '%s\\t%s\\n' \"$id\" \"$rest\" | cliphist decode > \"$f\" 2>/dev/null; printf '%s\\t%s\\t%s\\n' \"$id\" \"$rest\" \"$f\" ;; *) printf '%s\\t%s\\t\\n' \"$id\" \"$rest\" ;; esac; done"]
        stdout: StdioCollector {
            onStreamFinished: root.copied = text.split("\n").filter(line => line).map(line => {
                const parts = line.split("\t");
                const id = parts[0] ?? "";
                const content = parts[1] ?? "";
                const thumb = parts[2] ?? "";
                const image = content.match(/^\[\[ binary data (.+) (\w+) (\d+)x(\d+) \]\]$/);
                return {
                    key: `copy/${id}`,
                    text: image ? I18n.tr("home.image", image[3], image[4]) : content.trim(),
                    detail: image ? image[2].toUpperCase() : "",
                    preview: image && thumb ? `file://${thumb}` : "",
                    icon: image ? "image" : "",
                    run: () => Quickshell.execDetached(["mac", "clipboard", id])
                };
            })
        }
    }
}
