import { tx } from "../i18n"
// Inactividad, luz nocturna, aviso de batería y contador de actualizaciones.
import GLib from "gi://GLib"
import Gio from "gi://Gio"
import { createState } from "ags"
import { execAsync } from "ags/process"
import { state } from "./state"
import { userSettings } from "./settings"

// ── Inactividad (hypridle) ───────────────────────────────────────────────
const IDLE_DIR = `${GLib.get_home_dir()}/.config/macdots`
const IDLE_CONF = `${IDLE_DIR}/hypridle.conf`

function dpms(action: "enable" | "disable"): string {
  return `hyprctl eval 'hl.dispatch(hl.dsp.dpms({ action = "${action}" }))'`
}

/** Con batería, la tapa suspende: hay que bloquear antes de dormir. */
function esPortatil(): boolean {
  try {
    const dir = GLib.Dir.open("/sys/class/power_supply", 0)
    for (let n = dir.read_name(); n !== null; n = dir.read_name()) {
      if (n.startsWith("BAT")) return true
    }
  } catch {}
  return false
}

function idleConfig(offMin: number, lockMin: number): string {
  const lock = "pidof hyprlock || ags request -i typetest lock || hyprlock"
  const antes = esPortatil() ? `\n    before_sleep_cmd = ${lock}` : ""
  const listeners: string[] = []
  if (lockMin > 0) {
    listeners.push(
      `listener {\n    timeout = ${lockMin * 60}\n    on-timeout = ${lock}\n}`,
    )
  }
  if (offMin > 0) {
    listeners.push(
      `listener {\n    timeout = ${offMin * 60}\n    on-timeout = ${dpms("disable")}\n    on-resume = ${dpms("enable")}\n}`,
    )
  }
  return [
    "# Generado desde Ajustes → Sistema. No editar a mano.",
    `general {${antes}\n    after_sleep_cmd = ${dpms("enable")}\n}`,
    ...listeners,
    "",
  ].join("\n")
}

/** Escribe la configuración elegida y reinicia hypridle con ella. */
export function applyIdle() {
  const { idleOffMin, idleLockMin } = userSettings.get()
  try {
    GLib.mkdir_with_parents(IDLE_DIR, 0o755)
    GLib.file_set_contents(IDLE_CONF, idleConfig(idleOffMin, idleLockMin))
  } catch (e) {
    console.error("[typetest] hypridle.conf:", String(e))
    return
  }
  execAsync([
    "sh",
    "-c",
    'pkill -x hypridle; command -v hypridle >/dev/null && setsid -f hypridle -c "$1" >/dev/null 2>&1',
    "sh",
    IDLE_CONF,
  ]).catch(() => {})
}

// ── Luz nocturna (hyprsunset) ────────────────────────────────────────────
export const HAS_NIGHT_LIGHT = GLib.find_program_in_path("hyprsunset") !== null
let sunset: Gio.Subprocess | null = null

export function applyNightLight(on: boolean) {
  if (!HAS_NIGHT_LIGHT) return
  if (!on) {
    sunset?.send_signal(15) // SIGTERM: hyprsunset restaura el color al salir
    sunset = null
    return
  }
  if (sunset) return
  try {
    // pdeathsig: si la shell muere, hyprsunset no se queda huérfano.
    sunset = Gio.Subprocess.new(
      ["setpriv", "--pdeathsig", "TERM", "hyprsunset", "-t", "4200"],
      Gio.SubprocessFlags.STDOUT_SILENCE | Gio.SubprocessFlags.STDERR_SILENCE,
    )
  } catch (e) {
    console.error("[typetest] hyprsunset:", String(e))
  }
}

// ── Batería baja ─────────────────────────────────────────────────────────
const BATTERY_LEVELS = [5, 10, 20]

/** Umbral que toca avisar (una sola vez por descarga) o null. */
export function batteryWarning(
  pct: number | null,
  charging: boolean,
  warned: number,
): { notify: number | null; warned: number } {
  if (pct === null || charging) return { notify: null, warned: 101 }
  const level = BATTERY_LEVELS.find((l) => pct <= l)
  if (level === undefined) return { notify: null, warned: 101 }
  if (level >= warned) return { notify: null, warned }
  return { notify: level, warned: level }
}

function watchBattery() {
  let warned = 101
  state.subscribe(() => {
    const s = state.get()
    const next = batteryWarning(s.battery_pct, s.battery_charging, warned)
    warned = next.warned
    if (next.notify === null) return
    execAsync([
      "notify-send",
      "-u",
      next.notify <= 10 ? "critical" : "normal",
      tx("Batería baja"),
      tx("Queda un {0}%. Conecta el cargador.", s.battery_pct),
    ]).catch(() => {})
  })
}

// ── Actualizaciones pendientes ───────────────────────────────────────────
export const [pendingUpdates, setPendingUpdates] = createState(0)

// Sin `sync` mira la última lista descargada: es local y no toca los servidores.
export function refreshPendingUpdates(sync = true) {
  // checkupdates usa una base temporal: no toca la del sistema ni pide clave.
  // Sale con código 2 cuando no hay nada pendiente.
  execAsync(["checkupdates", "--nocolor", ...(sync ? [] : ["--nosync"])])
    .then((out) =>
      setPendingUpdates(out.split("\n").filter((l) => l.trim()).length),
    )
    .catch(() => setPendingUpdates(0))
}

export function initDesktopServices() {
  const s = userSettings.get()
  if (s.idleOffMin > 0 || s.idleLockMin > 0 || esPortatil()) applyIdle()
  if (s.nightLight) applyNightLight(true)
  watchBattery()
  if (GLib.find_program_in_path("checkupdates")) {
    // Se revisa cada 30 s; la lista se descarga con calma al arrancar y cada
    // 30 min, que pedirla más a menudo carga los servidores de Arch.
    GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 90, () => {
      refreshPendingUpdates()
      return GLib.SOURCE_REMOVE
    })
    GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 1800, () => {
      refreshPendingUpdates()
      return GLib.SOURCE_CONTINUE
    })
    GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 30, () => {
      refreshPendingUpdates(false)
      return GLib.SOURCE_CONTINUE
    })
  }
}
