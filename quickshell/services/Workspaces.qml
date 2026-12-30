pragma Singleton
import Quickshell
import Quickshell.Hyprland

Singleton {
    readonly property var usedIds: Hyprland.workspaces.values.map(workspace => workspace.id)

    function activeOn(screen: ShellScreen): int {
        return Hyprland.monitorFor(screen)?.activeWorkspace?.id ?? 0;
    }

    function windows(id: int): var {
        return Hyprland.workspaces.values.find(workspace => workspace.id === id)?.toplevels.values ?? [];
    }

    // Class of the window of each process that has one; built on demand to avoid churn while Tasks is closed.
    function windowClassesMap(): var {
        const map = new Map();
        for (const window of Hyprland.toplevels.values) {
            const ipc = window.lastIpcObject;
            if (ipc?.pid)
                map.set(ipc.pid, ipc.class ?? "");
        }
        return map;
    }

    function refreshWindows(): void {
        Hyprland.refreshToplevels();
    }

    function describe(id: int): string {
        const list = windows(id);
        if (list.length === 0)
            return I18n.tr("bar.workspace.empty", id);
        const names = list.map(window => window.wayland?.appId).filter(name => name);
        const apps = [...new Set(names)].slice(0, 4).join(", ");
        return I18n.tr("bar.workspace.windows", id, list.length, apps ? ` (${apps})` : "");
    }

    // Hyprland 0.57 only takes dispatchers written in Lua.
    function show(id: int): void {
        Hyprland.dispatch(`hl.dsp.focus({ workspace = ${id} })`);
    }

    function step(delta: int): void {
        if (delta === 0)
            return;
        Hyprland.dispatch(`hl.dsp.focus({ workspace = "r${delta < 0 ? "-" : "+"}1" })`);
    }
}
