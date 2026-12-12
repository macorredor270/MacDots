import GLib from "gi://GLib"
import app from "ags/gtk4/app"
import { Astal, Gdk } from "ags/gtk4"
import style from "./style.css"
import { Bar } from "./src/Bar"
import { Popovers } from "./src/Popovers"
import { removeIoBoxRef } from "./src/state"
import { LockScreen, openLockScreen } from "./src/LockScreen"
import { Fondos, applyRandomWallpaper, openFondosModal, setFondosMonitor, toggleFondosModal } from "./src/Fondos"

const monitorWindows = new Map<string, Astal.Window[]>()
let fondosCreated = false

function monitorKey(monitor: Gdk.Monitor, idx: number): string {
    return monitor.get_connector() ?? `monitor-${idx}`
}

function addMonitorWindows(monitor: Gdk.Monitor, idx: number) {
    const key = monitorKey(monitor, idx)
    if (monitorWindows.has(key)) return
    const wins: Astal.Window[] = [Bar(monitor), ...Popovers(monitor)]
    monitorWindows.set(key, wins)
    if (!fondosCreated) {
        fondosCreated = true
        Fondos(monitor)
    }
}

function removeMonitorWindows(key: string) {
    const wins = monitorWindows.get(key)
    if (!wins) return
    for (const win of wins) {
        try {
            win.close()
        } catch {}
    }
    monitorWindows.delete(key)
    removeIoBoxRef(key)
}

app.start({
    instanceName: "typetest",
    css: style,
    main() {
        app.get_monitors().forEach((monitor, idx) => addMonitorWindows(monitor, idx))
        LockScreen()

        // Hotplug por reconciliación periódica: en este stack no hay
        // señal usable (GdkWaylandDisplay no emite monitor-added y
        // app.get_monitors() es un array JS sin connect). Cada 5s se
        // compara el conjunto actual de conectores con monitorWindows.
        const reconcile = () => {
            const monitors = app.get_monitors()
            const current = new Set<string>()
            monitors.forEach((monitor, idx) => {
                current.add(monitorKey(monitor, idx))
                addMonitorWindows(monitor, idx)
            })
            for (const key of [...monitorWindows.keys()]) {
                if (!current.has(key)) removeMonitorWindows(key)
            }
            if (monitors.length > 0) {
                setFondosMonitor(monitors[0])
            }
        }
        GLib.timeout_add(GLib.PRIORITY_DEFAULT, 5000, () => {
            reconcile()
            return GLib.SOURCE_CONTINUE
        })
    },
    requestHandler(request, res) {
        const cmd = (Array.isArray(request) ? request.join(" ") : String(request)).trim()
        const [verb, arg] = cmd.split(/\s+/)
        if (cmd === "lock") {
            openLockScreen()
            return res("locked")
        }
        if (cmd === "fondos") {
            openFondosModal()
            return res("fondos-open")
        }
        if (verb === "toggle-fondos" && arg === "aleatorio") {
            void applyRandomWallpaper()
            return res("fondo-aleatorio")
        }
        if (cmd === "toggle-fondos") {
            toggleFondosModal()
            return res("fondos-toggled")
        }
        return res("unknown")
    },
})
