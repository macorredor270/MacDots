import { tx } from "../i18n"
import GLib from "gi://GLib"
import { Gtk } from "ags/gtk4"
import { createState } from "ags"
import { execAsync, subprocess, Process } from "ags/process"
import { refreshConnectivity, setWifiPassSsid, wifiPassSsid } from "./network"

const HOME_DIR = GLib.get_home_dir()
// SRC es la carpeta de app.tsx (la define `ags run`): vale en cualquier ruta.
export const PROJECT_DIR = GLib.getenv("MACDOTS_DIR") || SRC
export const CORE_BIN = `${PROJECT_DIR}/target/release/shell-core`
export const FONDO_BIN = `${GLib.get_home_dir()}/.local/bin/fondo`
export const ICONS_DIR = `${PROJECT_DIR}/assets/icons`

export interface ShellState {
  active_ws: number
  occupied_ws: number[]
  ws_windows: Record<string, number>
  ws_apps: Record<string, string[]>
  cpu: number
  temp: number
  mem_pct: number
  mem_used_gb: number
  mem_total_gb: number
  disk_pct: number
  net_text: string
  vol: number
  muted: boolean
  battery_pct: number | null
  battery_charging: boolean
}

const DEFAULT_SHELL_STATE: ShellState = {
  active_ws: 1,
  occupied_ws: [1],
  ws_windows: {},
  ws_apps: {},
  cpu: 0,
  temp: 0,
  mem_pct: 0,
  mem_used_gb: 0,
  mem_total_gb: 32,
  disk_pct: 0,
  net_text: "0 B/s",
  vol: 50,
  muted: false,
  battery_pct: null,
  battery_charging: false,
}

export const [state, setState] = createState<ShellState>(DEFAULT_SHELL_STATE)

let coreProc: Process | null = null
let coreBackoffMs = 1000
let coreRestartTimer: number | null = null

function startShellCore() {
  if (!GLib.file_test(CORE_BIN, GLib.FileTest.IS_EXECUTABLE)) {
    console.error(
      `[typetest] no existe el backend en ${CORE_BIN} (¿cargo build --release?); valores por defecto`,
    )
    return
  }
  if (coreRestartTimer !== null) {
    GLib.source_remove(coreRestartTimer)
    coreRestartTimer = null
  }
  coreProc = subprocess(
    [CORE_BIN],
    (out) => {
      try {
        const parsed = JSON.parse(out) as ShellState
        setState(parsed)
        coreBackoffMs = 1000
      } catch {
        // Conservar el último estado válido ante líneas parciales/corruptas.
      }
    },
    (err) => {
      if (err) console.error(`[typetest] shell-core:`, err)
    },
  )
  coreProc.connect("exit", (proc, code, signaled) => {
    if (coreProc !== proc) return
    coreProc = null
    console.warn(
      `[typetest] shell-core terminó (code=${code}, signaled=${signaled}); reiniciando en ${coreBackoffMs}ms`,
    )
    const delay = coreBackoffMs
    coreBackoffMs = Math.min(10000, coreBackoffMs * 2)
    coreRestartTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, delay, () => {
      coreRestartTimer = null
      startShellCore()
      return GLib.SOURCE_REMOVE
    })
  })
}

startShellCore()

export const [volState, setVolState] = createState({ vol: 50, muted: false })
let volLockUntil = 0
let audioBusy = false
let pendingVolTarget: number | null = null
let pendingMuteToggle = false

state.subscribe(() => {
  if (
    Date.now() < volLockUntil ||
    audioBusy ||
    pendingVolTarget !== null ||
    pendingMuteToggle
  )
    return
  const s = state.get()
  setVolState({ vol: s.vol, muted: s.muted })
})

const PA_VOL_NORM = 65536
const VOL_MIN_DB = -36.0

/**
 * Curva perceptual compartida con `mac vol` y `shell-core`:
 *   - 0%       -> 0 (silencio)
 *   - 5%..100% -> -36 dB .. 0 dB lineales en dB (+1.89 dB por paso de 5%)
 *   - 100%     -> 65536 (0.00 dB exacto, sin saturación)
 */
function uiVolToPa(pct: number): number {
  const clamped = Math.max(0, Math.min(100, Math.round(pct)))
  if (clamped === 0) return 0
  if (clamped >= 100) return PA_VOL_NORM
  const pa5 = PA_VOL_NORM * Math.pow(10, VOL_MIN_DB / 60)
  if (clamped < 5) {
    return Math.max(1, Math.min(Math.round(pa5), Math.round((pa5 * clamped) / 5)))
  }
  const db = (VOL_MIN_DB * (100 - clamped)) / 95
  return Math.max(
    1,
    Math.min(PA_VOL_NORM, Math.round(PA_VOL_NORM * Math.pow(10, db / 60))),
  )
}

// Una sola cola para volumen y mute: nunca corren en paralelo, así el
// estado optimista y el real no se cruzan en orden.
function pumpAudio() {
  if (audioBusy) return
  if (pendingVolTarget !== null) {
    const target = pendingVolTarget
    pendingVolTarget = null
    audioBusy = true
    const paVal = String(uiVolToPa(target))
    execAsync(["pactl", "set-sink-volume", "@DEFAULT_SINK@", paVal])
      .catch(() => {})
      .finally(() => {
        audioBusy = false
        volLockUntil = Date.now() + 250
        pumpAudio()
      })
    return
  }
  if (pendingMuteToggle) {
    pendingMuteToggle = false
    audioBusy = true
    execAsync(["pactl", "set-sink-mute", "@DEFAULT_SINK@", "toggle"])
      .catch(() => {})
      .finally(() => {
        audioBusy = false
        volLockUntil = Date.now() + 250
        pumpAudio()
      })
  }
}

export function setVolumeLive(pct: number) {
  const clamped = Math.max(0, Math.min(100, Math.round(pct)))
  setVolState((curr) => ({ ...curr, vol: clamped }))
  pendingVolTarget = clamped
  pumpAudio()
}

export function stepVolumeLive(delta: number) {
  const step = Math.max(1, Math.abs(Math.round(delta)))
  const cur = volState.get().vol
  let next: number
  if (delta > 0) {
    next = Math.min(100, (Math.floor(cur / step) + 1) * step)
    if (volState.get().muted && next > 0) {
      setVolState((c) => ({ ...c, muted: false }))
      execAsync(["pactl", "set-sink-mute", "@DEFAULT_SINK@", "0"]).catch(
        () => {},
      )
    }
  } else {
    next =
      cur === 0
        ? 0
        : cur % step === 0
          ? Math.max(0, cur - step)
          : Math.floor(cur / step) * step
  }
  setVolumeLive(next)
}

export function toggleMuteLive() {
  setVolState((curr) => ({ ...curr, muted: !curr.muted }))
  // Dos toggles rápidos se cancelan, manteniendo paridad con la UI.
  pendingMuteToggle = !pendingMuteToggle
  pumpAudio()
}

function buildClockSnapshot() {
  const now = new Date()
  const days = [tx("dom"), tx("lun"), tx("mar|martes"), tx("mié"), tx("jue"), tx("vie"), tx("sáb")]
  const months = [
    tx("ene"),
    tx("feb"),
    tx("mar"),
    tx("abr"),
    tx("may"),
    tx("jun"),
    tx("jul"),
    tx("ago"),
    tx("sep"),
    tx("oct"),
    tx("nov"),
    tx("dic"),
  ]
  const fullMonths = [
    tx("Enero"),
    tx("Febrero"),
    tx("Marzo"),
    tx("Abril"),
    tx("Mayo"),
    tx("Junio"),
    tx("Julio"),
    tx("Agosto"),
    tx("Septiembre"),
    tx("Octubre"),
    tx("Noviembre"),
    tx("Diciembre"),
  ]
  return {
    date: tx("{0} {1} {2}|fecha corta", days[now.getDay()], String(now.getDate()).padStart(2, "0"), months[now.getMonth()]),
    time: `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`,
    monthHeader: tx("{0} {1}|mes y año", fullMonths[now.getMonth()], now.getFullYear()),
  }
}

// Solo emite cuando cambia HH:MM (reduce en un ~98% los repintados de GTK).
export const [clockState, setClockState] = createState(buildClockSnapshot())
function scheduleNextMinuteTick() {
  const now = new Date()
  const msToNextMin =
    (60 - now.getSeconds()) * 1000 - now.getMilliseconds() + 50
  GLib.timeout_add(GLib.PRIORITY_DEFAULT, Math.max(500, msToNextMin), () => {
    const next = buildClockSnapshot()
    const prev = clockState.get()
    if (next.time !== prev.time || next.date !== prev.date) {
      setClockState(next)
    }
    scheduleNextMinuteTick()
    return GLib.SOURCE_REMOVE
  })
}
scheduleNextMinuteTick()

export type ModuleKey =
  "clock" | "system" | "io" | "media" | "workspaces" | "menu"
export interface ActiveModule {
  id: ModuleKey
  connector: string
}
export type ModuleId = ActiveModule | null

export const [activeModule, setActiveModule] = createState<ModuleId>(null)
export const [systemMarginRight, setSystemMarginRight] = createState(196)

// Caja IO por monitor (conector): el margen del popover "system" se mide
// en el monitor correcto, no en el último Bar construido.
const ioBoxes = new Map<string, Gtk.Box>()
export function setIoBoxRef(box: Gtk.Box, connector: string) {
  ioBoxes.set(connector, box)
}
export function removeIoBoxRef(connector: string) {
  ioBoxes.delete(connector)
}

let hoveredBar: ModuleId = null
let hoveredCard: ModuleId = null
let openTimer: number | null = null
let closeTimer: number | null = null
let openedAt = 0

function sameModule(a: ModuleId, b: ModuleId): boolean {
  return (
    a !== null && b !== null && a.id === b.id && a.connector === b.connector
  )
}

function clearTimers() {
  if (openTimer !== null) {
    GLib.source_remove(openTimer)
    openTimer = null
  }
  if (closeTimer !== null) {
    GLib.source_remove(closeTimer)
    closeTimer = null
  }
}

export function closeAllModules() {
  clearTimers()
  hoveredBar = null
  hoveredCard = null
  setWifiPassSsid(null)
  setActiveModule(null)
}

export function openModule(id: ModuleKey, connector = "") {
  clearTimers()
  hoveredBar = { id, connector }
  showModule(id, connector)
}

export function toggleModule(id: ModuleKey, connector = "") {
  clearTimers()
  hoveredBar = null
  hoveredCard = null
  const curr = activeModule.get()
  if (curr !== null && curr.id === id && curr.connector === connector) {
    // Si el popover se acaba de abrir por hover al acercar el cursor para hacer clic,
    // no lo cierres en la cara del usuario.
    if (Date.now() - openedAt < 400) return
    setActiveModule(null)
  } else {
    showModule(id, connector)
  }
}

function showModule(id: ModuleKey, connector = "") {
  openedAt = Date.now()
  if (id === "system") {
    const box = ioBoxes.get(connector) ?? ioBoxes.values().next().value
    const w = box?.get_width() ?? 0
    if (w > 40) setSystemMarginRight(w + 42)
  }
  if (id === "io") {
    refreshConnectivity()
  }
  setActiveModule({ id, connector })
}

export function onBarHover(id: ModuleKey, inside: boolean, connector = "") {
  const target: ActiveModule = { id, connector }
  if (inside) {
    hoveredBar = target
    clearTimers()
    const curr = activeModule.get()
    if (curr !== null) {
      if (!sameModule(curr, target) && wifiPassSsid.get() === null) {
        hoveredCard = null
        showModule(id, connector)
      }
      return
    }
    openTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 60, () => {
      openTimer = null
      if (sameModule(hoveredBar, target)) showModule(id, connector)
      return GLib.SOURCE_REMOVE
    })
  } else {
    if (sameModule(hoveredBar, target)) hoveredBar = null
    scheduleClose(id)
  }
}

export function onCardHover(id: ModuleKey, inside: boolean, connector = "") {
  const target: ActiveModule = { id, connector }
  if (inside) {
    hoveredCard = target
    clearTimers()
  } else {
    if (sameModule(hoveredCard, target)) hoveredCard = null
    scheduleClose(id)
  }
}

function scheduleClose(id: ModuleKey) {
  // Del icono de la M al menú hay un hueco más largo que en las demás islas.
  const delay = id === "menu" ? 350 : 110
  if (closeTimer !== null) GLib.source_remove(closeTimer)
  closeTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, delay, () => {
    closeTimer = null
    if (
      hoveredBar === null &&
      hoveredCard === null &&
      wifiPassSsid.get() === null
    ) {
      setActiveModule(null)
    }
    return GLib.SOURCE_REMOVE
  })
}

export function bindMotion(
  ctrl: Gtk.EventControllerMotion,
  onChange: (inside: boolean) => void,
) {
  ctrl.connect("notify::contains-pointer", () =>
    onChange(ctrl.contains_pointer),
  )
}

// Sincronizar estado inicial de Wi-Fi y Bluetooth al arrancar
refreshConnectivity()
