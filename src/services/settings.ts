import { tx } from "../i18n"
import GLib from "gi://GLib"
import Gio from "gi://Gio"
import app from "ags/gtk4/app"
import { createState } from "ags"
import { execAsync } from "ags/process"
import { PROJECT_DIR, volState } from "./state"
import { systemLayout, withLatin } from "./keyboard"

export interface UserSettings {
  // Apariencia / Hyprland en vivo
  blur: boolean
  blurSize: number
  blurPasses: number
  gapsIn: number
  gapsOut: number
  rounding: number
  borderSize: number
  animations: boolean
  // Interfaz / Barra en vivo
  highOpacity: boolean
  reducedMotion: boolean
  osdEnabled: boolean
  showMediaChip: boolean
  showCpu: boolean
  showTemp: boolean
  showMem: boolean
  showNet: boolean
  clock24h: boolean
  // Entrada
  kbLayout: string
  mouseSens: number
  naturalScroll: boolean
  // Modos
  gameMode: boolean
  dnd: boolean
  nightLight: boolean
  idleOffMin: number
  idleLockMin: number
  // Comunidad: apagada de fábrica
  community: boolean
  nick: string
  frase: string
  // Abrir la ayuda (Super+H) al encender el equipo
  welcomeOnBoot: boolean
  // Pantalla de bloqueo (y SDDM, que la copia)
  lockWallpaper: string // "" = el fondo del escritorio difuminado
  lockFont: string
  lockClockSize: number
  lockClockWeight: number
  lockNotifs: string // "titulo" | "todo" | "numero" | "nada"
  // Zona horaria según dónde estés (por la IP, al arrancar y al cambiar de red)
  autoTimezone: boolean
  powerProfile?: string
}

export const DEFAULT_SETTINGS: UserSettings = {
  blur: true,
  blurSize: 6,
  blurPasses: 2,
  gapsIn: 4,
  gapsOut: 8,
  rounding: 10,
  borderSize: 1,
  animations: true,
  highOpacity: false,
  reducedMotion: false,
  osdEnabled: true,
  showMediaChip: true,
  showCpu: true,
  showTemp: true,
  showMem: true,
  showNet: true,
  clock24h: true,
  kbLayout: systemLayout(),
  mouseSens: 0,
  naturalScroll: false,
  gameMode: false,
  dnd: false,
  nightLight: false,
  idleOffMin: 0,
  idleLockMin: 0,
  community: false,
  welcomeOnBoot: true,
  lockWallpaper: "",
  lockFont: "Inter",
  lockClockSize: 160,
  lockClockWeight: 300,
  lockNotifs: "titulo",
  autoTimezone: true,
  nick: "",
  frase: "",
}

const SETTINGS_DIR = `${GLib.get_home_dir()}/.config/typetest`
const SETTINGS_FILE = `${SETTINGS_DIR}/settings.json`

// settings.json es editable a mano y sus valores acaban dentro de Lua
// (hyprctl eval): se descarta lo que no tenga el tipo o rango esperado.
const NUMBER_RANGES: Partial<Record<keyof UserSettings, [number, number]>> = {
  blurSize: [1, 16],
  blurPasses: [1, 5],
  gapsIn: [0, 20],
  gapsOut: [0, 28],
  rounding: [0, 20],
  borderSize: [0, 4],
  mouseSens: [-1, 1],
  idleOffMin: [0, 240],
  idleLockMin: [0, 240],
  lockClockSize: [72, 240],
  lockClockWeight: [100, 900],
}

function sanitizeSettings(raw: unknown): UserSettings {
  const out: Record<string, unknown> = { ...DEFAULT_SETTINGS }
  const src = (raw && typeof raw === "object" ? raw : {}) as Record<
    string,
    unknown
  >
  for (const [key, def] of Object.entries(DEFAULT_SETTINGS)) {
    const value = src[key]
    if (typeof value !== typeof def) continue
    const range = NUMBER_RANGES[key as keyof UserSettings]
    if (typeof value === "number") {
      if (!Number.isFinite(value)) continue
      out[key] = range
        ? Math.max(range[0], Math.min(range[1], value))
        : value
    } else {
      out[key] = value
    }
  }
  out.nick = String(out.nick).slice(0, 16)
  out.frase = String(out.frase).slice(0, 80)
  out.kbLayout = String(out.kbLayout).replace(/[^a-zA-Z0-9,_-]/g, "")
  // Van a CSS y a la configuración de SDDM: solo caracteres seguros.
  out.lockFont = String(out.lockFont).replace(/[^\p{L}\p{N} ._-]/gu, "").slice(0, 60) || "Inter"
  if (!/^(titulo|todo|numero|nada)$/.test(String(out.lockNotifs))) out.lockNotifs = "titulo"
  const wall = String(out.lockWallpaper)
  out.lockWallpaper = wall.startsWith("/") && !/["\n\\]/.test(wall) ? wall : ""
  out.lockClockWeight = Math.round(Number(out.lockClockWeight) / 100) * 100
  if (
    typeof src.powerProfile === "string" &&
    /^(power-saver|balanced|performance)$/.test(src.powerProfile)
  ) {
    out.powerProfile = src.powerProfile
  }
  return out as unknown as UserSettings
}

function loadSettingsFromDisk(): UserSettings {
  try {
    const [ok, bytes] = GLib.file_get_contents(SETTINGS_FILE)
    if (ok && bytes) {
      const txt = new TextDecoder().decode(bytes)
      const parsed = JSON.parse(txt) as Partial<UserSettings>
      return sanitizeSettings(parsed)
    }
  } catch {}
  return { ...DEFAULT_SETTINGS }
}

function saveSettingsToDisk(s: UserSettings) {
  try {
    GLib.mkdir_with_parents(SETTINGS_DIR, 0o755)
    GLib.file_set_contents(SETTINGS_FILE, JSON.stringify(s, null, 2) + "\n")
  } catch {}
}

export const [userSettings, setUserSettings] = createState<UserSettings>(
  loadSettingsFromDisk(),
)
export const [savedNotice, setSavedNotice] = createState(false)
let savedTimer: number | null = null

export function updateSettings(patch: Partial<UserSettings>): UserSettings {
  const next = { ...userSettings.get(), ...patch }
  setUserSettings(next)
  saveSettingsToDisk(next)
  flashSaved()
  return next
}

function flashSaved() {
  setSavedNotice(true)
  if (savedTimer !== null) GLib.source_remove(savedTimer)
  savedTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1400, () => {
    savedTimer = null
    setSavedNotice(false)
    return GLib.SOURCE_REMOVE
  })
}

export function applyWindowClasses(s: UserSettings) {
  for (const w of app.get_windows()) {
    if (s.reducedMotion) w.add_css_class("reduced-motion")
    else w.remove_css_class("reduced-motion")

    if (s.highOpacity || !s.blur) w.add_css_class("reduced-transparency")
    else w.remove_css_class("reduced-transparency")
  }
}

function hyprEval(lua: string) {
  execAsync(["hyprctl", "eval", lua]).catch((e) =>
    console.error("[typetest] hyprctl eval:", String(e)),
  )
}

function applyHyprlandSettings(s: UserSettings) {
  if (s.gameMode) {
    hyprEval(
      "hl.config({ animations = { enabled = false }, decoration = { rounding = 0, blur = { enabled = false }, shadow = { enabled = false } }, general = { gaps_in = 0, gaps_out = 0 } })",
    )
    return
  }
  hyprEval(
    `hl.config({` +
      ` decoration = { rounding = ${s.rounding}, blur = { enabled = ${s.blur}, size = ${s.blurSize}, passes = ${s.blurPasses} } },` +
      ` general = { gaps_in = ${s.gapsIn}, gaps_out = ${s.gapsOut}, border_size = ${s.borderSize} },` +
      ` animations = { enabled = ${s.animations} },` +
      ` input = { ${kbInput(s.kbLayout)}, sensitivity = ${s.mouseSens.toFixed(2)}, touchpad = { natural_scroll = ${s.naturalScroll} } }` +
      ` })`,
  )
}

export function initSettingsRuntime() {
  const s = userSettings.get()
  applyWindowClasses(s)
  applyHyprlandSettings(s)
  if (s.dnd) {
    execAsync(["makoctl", "mode", "-a", "no-molestar"]).catch(() => {})
  }
  if (s.powerProfile) void setPpdProfile(s.powerProfile)
}

export async function syncLiveSettings() {
  const cur = userSettings.get()
  let dnd = cur.dnd
  try {
    const modes = await execAsync(["makoctl", "mode"])
    dnd = modes
      .split("\n")
      .map((l) => l.trim())
      .includes("no-molestar")
  } catch {}
  if (dnd !== cur.dnd) {
    updateSettings({ dnd })
  }
}

export function resetHyprlandDefaults() {
  const next = updateSettings({
    blur: DEFAULT_SETTINGS.blur,
    blurSize: DEFAULT_SETTINGS.blurSize,
    blurPasses: DEFAULT_SETTINGS.blurPasses,
    gapsIn: DEFAULT_SETTINGS.gapsIn,
    gapsOut: DEFAULT_SETTINGS.gapsOut,
    rounding: DEFAULT_SETTINGS.rounding,
    borderSize: DEFAULT_SETTINGS.borderSize,
    animations: DEFAULT_SETTINGS.animations,
    gameMode: false,
  })
  applyWindowClasses(next)
  execAsync(["hyprctl", "reload"])
    .then(() => applyHyprlandSettings(next))
    .catch(() => {})
}

// ── Setters en tiempo real (aplican + guardan al instante vía hyprctl eval) ─
export function setBlurEnabled(enabled: boolean) {
  const next = updateSettings({ blur: enabled })
  applyWindowClasses(next)
  hyprEval(`hl.config({ decoration = { blur = { enabled = ${enabled} } } })`)
}

export function setBlurSize(v: number) {
  const blurSize = Math.max(1, Math.min(16, Math.round(v)))
  updateSettings({ blurSize })
  hyprEval(`hl.config({ decoration = { blur = { size = ${blurSize} } } })`)
}

export function setBlurPasses(v: number) {
  const blurPasses = Math.max(1, Math.min(5, Math.round(v)))
  updateSettings({ blurPasses })
  hyprEval(`hl.config({ decoration = { blur = { passes = ${blurPasses} } } })`)
}

export function setGapsIn(v: number) {
  const gapsIn = Math.max(0, Math.min(20, Math.round(v)))
  updateSettings({ gapsIn })
  hyprEval(`hl.config({ general = { gaps_in = ${gapsIn} } })`)
}

export function setGapsOut(v: number) {
  const gapsOut = Math.max(0, Math.min(28, Math.round(v)))
  updateSettings({ gapsOut })
  hyprEval(`hl.config({ general = { gaps_out = ${gapsOut} } })`)
}

export function setRounding(v: number) {
  const rounding = Math.max(0, Math.min(20, Math.round(v)))
  updateSettings({ rounding })
  hyprEval(`hl.config({ decoration = { rounding = ${rounding} } })`)
}

export function setBorderSize(v: number) {
  const borderSize = Math.max(0, Math.min(4, Math.round(v)))
  updateSettings({ borderSize })
  hyprEval(`hl.config({ general = { border_size = ${borderSize} } })`)
}

export function setAnimationsEnabled(enabled: boolean) {
  updateSettings({ animations: enabled })
  hyprEval(`hl.config({ animations = { enabled = ${enabled} } })`)
}

export function setReducedMotion(enabled: boolean) {
  const next = updateSettings({ reducedMotion: enabled })
  applyWindowClasses(next)
}

export function setHighOpacity(enabled: boolean) {
  const next = updateSettings({ highOpacity: enabled })
  applyWindowClasses(next)
}

export function setOsdEnabled(enabled: boolean) {
  updateSettings({ osdEnabled: enabled })
}

export function setBarOption(
  key:
    | "showMediaChip"
    | "showCpu"
    | "showTemp"
    | "showMem"
    | "showNet"
    | "clock24h",
  enabled: boolean,
) {
  updateSettings({ [key]: enabled })
}

// Con la del sistema no se tocan variante ni opciones (son las del usuario).
function kbInput(layout: string): string {
  const kb = `kb_layout = "${layout.replace(/[^a-zA-Z0-9,_-]/g, "")}"`
  if (layout === systemLayout()) return kb
  const alternar = layout.includes(",") ? `, kb_options = "grp:alt_shift_toggle"` : ""
  return `${kb}, kb_variant = ""${alternar}`
}

export async function setKbLayout(id: string) {
  const layout = await withLatin(id.replace(/[^a-zA-Z0-9_-]/g, ""))
  updateSettings({ kbLayout: layout })
  hyprEval(`hl.config({ input = { ${kbInput(layout)} } })`)
}

export function setMouseSens(v: number) {
  const mouseSens = Math.max(-1, Math.min(1, Math.round(v * 20) / 20))
  updateSettings({ mouseSens })
  hyprEval(`hl.config({ input = { sensitivity = ${mouseSens.toFixed(2)} } })`)
}

export function setNaturalScroll(enabled: boolean) {
  updateSettings({ naturalScroll: enabled })
  hyprEval(
    `hl.config({ input = { touchpad = { natural_scroll = ${enabled} } } })`,
  )
}

export function setGameMode(enabled: boolean) {
  const next = updateSettings({ gameMode: enabled })
  if (enabled) {
    applyHyprlandSettings(next)
  } else {
    execAsync(["hyprctl", "reload"])
      .then(() => applyHyprlandSettings(userSettings.get()))
      .catch(() => {})
  }
}

export function setDndEnabled(enabled: boolean) {
  updateSettings({ dnd: enabled })
  execAsync(["makoctl", "mode", enabled ? "-a" : "-r", "no-molestar"]).catch(
    () => {},
  )
}

// ── Monitores en vivo (hyprctl monitors -j) ──────────────────────────────
export interface MonitorItem {
  name: string
  width: number
  height: number
  refreshRate: number
  scale: number
  /** Resoluciones distintas que anuncia el monitor ("1920x1080"), de mayor a menor. */
  modes: string[]
}

export const [monitorsList, setMonitorsList] = createState<MonitorItem[]>([])

function uniqueModes(available: string[]): string[] {
  const seen = new Set<string>()
  for (const m of available) {
    const res = /^(\d+)x(\d+)/.exec(m)
    if (res) seen.add(`${res[1]}x${res[2]}`)
  }
  return [...seen].sort((a, b) => {
    const [aw, ah] = a.split("x").map(Number)
    const [bw, bh] = b.split("x").map(Number)
    return bw * bh - aw * ah
  })
}

export async function refreshMonitors() {
  try {
    const out = await execAsync(["hyprctl", "monitors", "-j"])
    const raw = JSON.parse(out) as Array<{
      name?: string
      width?: number
      height?: number
      refreshRate?: number
      scale?: number
      availableModes?: string[]
    }>
    setMonitorsList(
      raw
        .filter((m) => typeof m.name === "string")
        .map((m) => ({
          name: m.name!,
          width: m.width ?? 1920,
          height: m.height ?? 1080,
          refreshRate: Math.round(m.refreshRate ?? 60),
          scale: Math.round((m.scale ?? 1) * 100) / 100,
          modes: uniqueModes(m.availableModes ?? []),
        })),
    )
  } catch {
    setMonitorsList([])
  }
}

export function setMonitorScale(mon: MonitorItem, scale: number) {
  const safeName = mon.name.replace(/[^a-zA-Z0-9._-]/g, "")
  execAsync([
    "hyprctl",
    "eval",
    `hl.monitor({ output = "${safeName}", mode = "${mon.width}x${mon.height}@${mon.refreshRate}", position = "auto", scale = ${scale} })`,
  ])
    .then(() => {
      GLib.timeout_add(GLib.PRIORITY_DEFAULT, 250, () => {
        void refreshMonitors()
        return GLib.SOURCE_REMOVE
      })
    })
    .catch(() => {})
}

// ── Resolución exacta (con vuelta atrás automática) ─────────────────────
export const RES_MIN = 320
export const RES_MAX = 16384
export const REVERT_SECONDS = 15

export interface PendingRes {
  name: string
  previous: string
  next: string
  left: number
}

/** Cambio de resolución a la espera de que lo confirmes; si no, se deshace solo. */
export const [pendingRes, setPendingRes] = createState<PendingRes | null>(null)
export const [resError, setResError] = createState("")
let revertTimer = 0

/** Valida "ancho × alto @ Hz" escritos a mano. Devuelve el modo de Hyprland o un error legible. */
export function parseResolution(w: string, h: string, hz: string): { mode: string } | { error: string } {
  const W = Number(w.trim())
  const H = Number(h.trim())
  const R = hz.trim() === "" ? 0 : Number(hz.trim().replace(",", "."))
  if (!Number.isInteger(W) || !Number.isInteger(H)) return { error: "Ancho y alto deben ser números enteros de píxeles." }
  if (W < RES_MIN || H < RES_MIN || W > RES_MAX || H > RES_MAX) return { error: `Entre ${RES_MIN} y ${RES_MAX} px.` }
  if (!Number.isFinite(R) || R < 0 || (R !== 0 && (R < 24 || R > 540))) return { error: "Los Hz deben estar entre 24 y 540 (o vacío para el máximo)." }
  return { mode: R ? `${W}x${H}@${R}` : `${W}x${H}` }
}

function applyMode(name: string, mode: string, scale: number) {
  return execAsync([
    "hyprctl",
    "eval",
    `hl.monitor({ output = "${name}", mode = "${mode}", position = "auto", scale = ${scale} })`,
  ])
}

function cancelRevert() {
  if (revertTimer) GLib.source_remove(revertTimer)
  revertTimer = 0
}

export function keepResolution() {
  cancelRevert()
  setPendingRes(null)
}

export function revertResolution() {
  const p = pendingRes.get()
  cancelRevert()
  setPendingRes(null)
  if (!p) return
  applyMode(p.name, p.previous, monitorsList.get().find((m) => m.name === p.name)?.scale ?? 1)
    .catch(() => {})
    .finally(() => void refreshMonitors())
}

/** Cambia la resolución de un monitor. Pide confirmar y vuelve sola a la anterior a los 15 s. */
export function setMonitorResolution(mon: MonitorItem, mode: string) {
  const name = mon.name.replace(/[^a-zA-Z0-9._-]/g, "")
  setResError("")
  const previous = pendingRes.get()?.previous ?? `${mon.width}x${mon.height}@${mon.refreshRate}`
  cancelRevert()
  applyMode(name, mode, mon.scale)
    .then(() => {
      setPendingRes({ name, previous, next: mode, left: REVERT_SECONDS })
      revertTimer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 1, () => {
        const p = pendingRes.get()
        if (!p) return GLib.SOURCE_REMOVE
        if (p.left <= 1) {
          revertTimer = 0
          revertResolution()
          return GLib.SOURCE_REMOVE
        }
        setPendingRes({ ...p, left: p.left - 1 })
        return GLib.SOURCE_CONTINUE
      })
      GLib.timeout_add(GLib.PRIORITY_DEFAULT, 700, () => {
        void refreshMonitors().then(() => {
          const [rw, rh] = mode.split("@")[0].split("x").map(Number)
          const now = monitorsList.get().find((m) => m.name === name)
          if (now && (now.width !== rw || now.height !== rh)) {
            keepResolution()
            setResError(`El monitor no admite ${rw}×${rh}; se queda en ${now.width}×${now.height}.`)
          }
        })
        return GLib.SOURCE_REMOVE
      })
    })
    .catch(() => setResError("Hyprland rechazó esa resolución. Prueba con una de la lista."))
}

// ── Brillo (solo dispositivos de clase backlight reales) ─────────────────
export const [brightnessPct, setBrightnessPct] = createState<number | null>(
  null,
)

export async function refreshBrightness(): Promise<number | null> {
  try {
    const [cur, max] = await Promise.all([
      execAsync(["brightnessctl", "-c", "backlight", "g"]),
      execAsync(["brightnessctl", "-c", "backlight", "m"]),
    ])
    const c = parseFloat(cur.trim())
    const m = parseFloat(max.trim())
    if (Number.isFinite(c) && Number.isFinite(m) && m > 0) {
      const pct = Math.max(0, Math.min(100, Math.round((c / m) * 100)))
      setBrightnessPct(pct)
      return pct
    }
  } catch {}
  setBrightnessPct(null)
  return null
}

export function setBrightness(pct: number) {
  const clamped = Math.max(5, Math.min(100, Math.round(pct)))
  setBrightnessPct(clamped)
  execAsync(["brightnessctl", "-c", "backlight", "set", `${clamped}%`]).catch(
    () => {},
  )
}

// ── Modo de energía (power-profiles-daemon o tuned-ppd) ─────────────────
// null = no hay demonio; la página de Ajustes ofrece instalarlo.
export const [powerProfile, setPowerProfileState] = createState<string | null>(
  null,
)
export const [powerProfiles, setPowerProfiles] = createState<string[]>([])

// Se habla con el demonio por D-Bus: `powerprofilesctl` es Python y en Arch
// necesita python-gobject, que es opcional y suele faltar.
const PPD_SERVICES = [
  ["org.freedesktop.UPower.PowerProfiles", "/org/freedesktop/UPower/PowerProfiles"],
  ["net.hadess.PowerProfiles", "/net/hadess/PowerProfiles"],
] as const

function dbusCall(name: string, path: string, method: string, params: GLib.Variant): Promise<GLib.Variant> {
  return new Promise((resolve, reject) => {
    Gio.DBus.system.call(
      name, path, "org.freedesktop.DBus.Properties", method, params, null,
      Gio.DBusCallFlags.NONE, 3000, null,
      (_c, res) => {
        try {
          resolve(Gio.DBus.system.call_finish(res))
        } catch (e) {
          reject(e)
        }
      },
    )
  })
}

/** Perfil activo y perfiles disponibles; null si no hay demonio. */
async function readPpd(): Promise<{ active: string; profiles: string[] } | null> {
  for (const [name, path] of PPD_SERVICES) {
    try {
      const out = await dbusCall(name, path, "GetAll", new GLib.Variant("(s)", [name]))
      const props = (out.recursiveUnpack() as unknown[])[0] as { ActiveProfile?: string; Profiles?: { Profile?: string }[] }
      const profiles = (props.Profiles ?? []).map((p) => p.Profile ?? "").filter(Boolean)
      if (props.ActiveProfile) return { active: props.ActiveProfile, profiles }
    } catch {
      // Ese nombre no existe en esta versión del demonio: se prueba el otro.
    }
  }
  return null
}

async function setPpdProfile(profile: string): Promise<boolean> {
  for (const [name, path] of PPD_SERVICES) {
    try {
      await dbusCall(name, path, "Set", new GLib.Variant("(ssv)", [name, "ActiveProfile", new GLib.Variant("s", profile)]))
      return true
    } catch {
      // siguiente nombre
    }
  }
  return false
}

export async function refreshPowerProfile() {
  const ppd = await readPpd()
  setPowerProfiles(ppd?.profiles ?? [])
  setPowerProfileState(ppd?.active ?? null)
}

// En silencioso el brillo baja al 50 % (si estaba más alto) y vuelve al salir.
const BRIGHT_SAVED = `${GLib.get_user_state_dir()}/typetest/brillo-antes-de-ahorro`

export function applyPowerProfile(profile: string) {
  const prev = powerProfile.get()
  setPowerProfileState(profile)
  updateSettings({ powerProfile: profile })
  void setPpdProfile(profile).finally(() => void refreshPowerProfile())
  const b = brightnessPct.get()
  if (b === null || prev === profile) return
  if (profile === "power-saver" && b > 50) {
    try {
      GLib.mkdir_with_parents(GLib.path_get_dirname(BRIGHT_SAVED), 0o755)
      GLib.file_set_contents(BRIGHT_SAVED, String(b))
    } catch {}
    setBrightness(50)
  } else if (prev === "power-saver" && profile !== "power-saver") {
    try {
      const [ok, raw] = GLib.file_get_contents(BRIGHT_SAVED)
      const before = ok ? Number(new TextDecoder().decode(raw)) : NaN
      // Solo se restaura si el usuario no lo ha tocado mientras tanto.
      if (before > 0 && brightnessPct.get() === 50) setBrightness(before)
      GLib.unlink(BRIGHT_SAVED)
    } catch {}
  }
}

// ── Audio avanzado (salidas, micrófono y mezclador por aplicación) ───────
export interface AudioDevice {
  name: string
  desc: string
  active: boolean
}

export interface AudioAppStream {
  id: number
  name: string
  vol: number
  muted: boolean
}

export const [audioSinks, setAudioSinks] = createState<AudioDevice[]>([])
export const [audioSources, setAudioSources] = createState<AudioDevice[]>([])
export const [audioApps, setAudioApps] = createState<AudioAppStream[]>([])
export const [micVol, setMicVolState] = createState(50)
export const [micMuted, setMicMutedState] = createState(false)

async function parsePactlDevices(
  kind: "sinks" | "sources",
  defaultCmd: "get-default-sink" | "get-default-source",
): Promise<AudioDevice[]> {
  try {
    const [defOut, listOut] = await Promise.all([
      execAsync(["env", "LC_ALL=C", "pactl", defaultCmd]),
      execAsync(["env", "LC_ALL=C", "pactl", "list", kind]),
    ])
    const defName = defOut.trim()
    const out: AudioDevice[] = []
    let curName = ""
    let curDesc = ""
    for (const line of listOut.split("\n")) {
      const t = line.trim()
      if (t.startsWith("Name:")) {
        if (curName && !curName.endsWith(".monitor")) {
          out.push({
            name: curName,
            desc: curDesc || curName,
            active: curName === defName,
          })
        }
        curName = t.slice(5).trim()
        curDesc = ""
      } else if (t.startsWith("Description:")) {
        curDesc = t.slice(12).trim()
      }
    }
    if (curName && !curName.endsWith(".monitor")) {
      out.push({
        name: curName,
        desc: curDesc || curName,
        active: curName === defName,
      })
    }
    return out
  } catch {
    return []
  }
}

export async function refreshAudioApps() {
  try {
    const out = await execAsync([
      "env",
      "LC_ALL=C",
      "pactl",
      "list",
      "sink-inputs",
    ])
    const blocks = out.split(/Sink Input #/).slice(1)
    const apps: AudioAppStream[] = []
    for (const b of blocks) {
      const idMatch = b.match(/^(\d+)/)
      if (!idMatch) continue
      // Ignorar el flujo interno del ecualizador PipeWire (mac_eq_out)
      if (
        /node\.name\s*=\s*"mac_eq_out"/i.test(b) ||
        /media\.name\s*=\s*"MAC EQ"/i.test(b)
      ) {
        continue
      }
      const id = parseInt(idMatch[1], 10)
      const muted = /Mute:\s*yes/i.test(b)
      const volMatch = b.match(/Volume:[^\n]*?(\d+)%/)
      const vol = volMatch ? Math.min(150, parseInt(volMatch[1], 10)) : 100
      const nameMatch =
        b.match(/application\.name\s*=\s*"([^"]+)"/) ||
        b.match(/media\.name\s*=\s*"([^"]+)"/)
      const name = nameMatch ? nameMatch[1] : tx("Aplicación #{0}", id)
      apps.push({ id, name, vol, muted })
    }
    setAudioApps(apps)
  } catch {
    setAudioApps([])
  }
}

const appVolQueue = new Map<number, number>()
const appVolBusy = new Set<number>()

function pumpAppVolume(id: number) {
  if (appVolBusy.has(id)) return
  const next = appVolQueue.get(id)
  if (next === undefined) return
  appVolQueue.delete(id)
  appVolBusy.add(id)
  execAsync(["pactl", "set-sink-input-volume", String(id), `${next}%`])
    .catch(() => {})
    .finally(() => {
      appVolBusy.delete(id)
      pumpAppVolume(id)
    })
}

export function setAppVolume(id: number, pct: number) {
  const clamped = Math.max(0, Math.min(150, Math.round(pct)))
  setAudioApps(
    audioApps.get().map((a) => (a.id === id ? { ...a, vol: clamped } : a)),
  )
  appVolQueue.set(id, clamped)
  pumpAppVolume(id)
}

export function toggleAppMute(id: number) {
  execAsync(["pactl", "set-sink-input-mute", String(id), "toggle"])
    .then(() => refreshAudioApps())
    .catch(() => {})
}

export async function refreshAudioDetail() {
  const [sinks, sources] = await Promise.all([
    parsePactlDevices("sinks", "get-default-sink"),
    parsePactlDevices("sources", "get-default-source"),
    refreshAudioApps(),
  ])
  setAudioSinks(sinks)
  setAudioSources(sources)
  try {
    const out = await execAsync([
      "wpctl",
      "get-volume",
      "@DEFAULT_AUDIO_SOURCE@",
    ])
    const m = out.match(/Volume:\s*([0-9.]+)/)
    if (m) setMicVolState(Math.min(100, Math.round(parseFloat(m[1]) * 100)))
    setMicMutedState(out.includes("[MUTED]"))
  } catch {}
}

async function ensureEqBackendUnity() {
  try {
    const out = await execAsync(["pw-link", "-l"])
    let inEq = false
    for (const line of out.split("\n")) {
      if (line.startsWith("mac_eq_out:")) {
        inEq = true
        continue
      }
      if (inEq) {
        const trimmed = line.trim()
        if (trimmed.startsWith("|-> ")) {
          const target = trimmed.slice(4).split(":")[0]
          if (target && target !== "mac_eq") {
            await execAsync(["pactl", "set-sink-mute", target, "0"]).catch(
              () => {},
            )
            await execAsync(["pactl", "set-sink-volume", target, "65536"]).catch(
              () => {},
            )
            return
          }
        } else if (!line.startsWith(" ")) {
          inEq = false
        }
      }
    }
  } catch {}
}

export function selectAudioSink(name: string) {
  const prep =
    name === "mac_eq" ? ensureEqBackendUnity() : Promise.resolve()

  prep
    .then(() => execAsync(["pactl", "set-default-sink", name]))
    .then(() => refreshAudioDetail())
    .catch(() => {})
}

export const [eqServiceActive, setEqServiceActive] = createState(false)

export async function refreshEqStatus() {
  try {
    const out = await execAsync([
      "systemctl",
      "--user",
      "is-active",
      "filter-chain.service",
    ])
    setEqServiceActive(out.trim() === "active")
  } catch {
    setEqServiceActive(false)
  }
}

// ── Perfiles del MAC EQ: el enlace de PipeWire apunta al perfil elegido ────
export const EQ_PROFILES = [
  { id: "musical", label: tx("Musical") },
  { id: "plano", label: tx("Plano") },
  { id: "graves", label: tx("Graves") },
  { id: "voz", label: tx("Voz") },
  { id: "juego", label: tx("Juego") },
] as const
export type EqProfile = (typeof EQ_PROFILES)[number]["id"]

const EQ_CONF_DIR = `${GLib.get_home_dir()}/.config/pipewire/filter-chain.conf.d`
const EQ_LINK = `${EQ_CONF_DIR}/mac-eq.conf`

function readEqProfile(): EqProfile {
  try {
    const name = /perfiles\/(\w+)\.conf$/.exec(GLib.file_read_link(EQ_LINK))?.[1]
    return EQ_PROFILES.find((p) => p.id === name)?.id ?? "musical"
  } catch {
    return "musical"
  }
}

export const [eqProfile, setEqProfileState] = createState<EqProfile>(
  readEqProfile(),
)

export async function setEqProfile(id: EqProfile) {
  const source =
    id === "musical"
      ? `${PROJECT_DIR}/extras/pipewire/mac-eq.conf`
      : `${PROJECT_DIR}/extras/pipewire/perfiles/${id}.conf`
  try {
    GLib.mkdir_with_parents(EQ_CONF_DIR, 0o755)
    await execAsync(["ln", "-sfn", source, EQ_LINK])
    setEqProfileState(id)
    if (eqServiceActive.get()) {
      await execAsync(["systemctl", "--user", "restart", "filter-chain.service"])
      await new Promise<void>((done) =>
        GLib.timeout_add(GLib.PRIORITY_DEFAULT, 450, () => {
          done()
          return GLib.SOURCE_REMOVE
        }),
      )
      await ensureEqBackendUnity()
      await execAsync(["pactl", "set-default-sink", "mac_eq"]).catch(() => {})
      await refreshAudioDetail()
    }
    flashSaved()
  } catch (e) {
    console.error("[typetest] perfil de ecualizador:", String(e))
  }
}

export function toggleMacEq(enable: boolean) {
  setEqServiceActive(enable)
  const action = enable ? "enable" : "disable"
  execAsync([
    "systemctl",
    "--user",
    action,
    "--now",
    "filter-chain.service",
  ])
    .then(async () => {
      if (enable) {
        await new Promise((r) => GLib.timeout_add(GLib.PRIORITY_DEFAULT, 450, () => { r(null); return GLib.SOURCE_REMOVE }))
        await ensureEqBackendUnity()
        await execAsync(["pactl", "set-default-sink", "mac_eq"]).catch(() => {})
      }
      await refreshEqStatus()
      await refreshAudioDetail()
      flashSaved()
    })
    .catch(() => {
      void refreshEqStatus()
    })
}

export function selectAudioSource(name: string) {
  execAsync(["pactl", "set-default-source", name])
    .then(() => refreshAudioDetail())
    .catch(() => {})
}

export function setMicVolume(pct: number) {
  const clamped = Math.max(0, Math.min(100, Math.round(pct)))
  setMicVolState(clamped)
  execAsync([
    "wpctl",
    "set-volume",
    "@DEFAULT_AUDIO_SOURCE@",
    `${clamped}%`,
  ]).catch(() => {})
}

export function toggleMicMute() {
  execAsync(["wpctl", "set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"])
    .then(async () => {
      await refreshAudioDetail()
      showOsd("mic", micVol.get(), micMuted.get())
    })
    .catch(() => {})
}

// ── Red avanzada ─────────────────────────────────────────────────────────
export interface NetSummary {
  ip: string
  iface: string
  savedWifi: string[]
}

export const [netSummary, setNetSummary] = createState<NetSummary>({
  ip: "—",
  iface: "—",
  savedWifi: [],
})

export async function refreshNetSummary() {
  let ip = "—"
  let iface = "—"
  let savedWifi: string[] = []
  try {
    const route = await execAsync(["ip", "-4", "route", "get", "1.1.1.1"])
    const mDev = route.match(/dev\s+(\S+)/)
    const mSrc = route.match(/src\s+(\S+)/)
    if (mDev) iface = mDev[1]
    if (mSrc) ip = mSrc[1]
  } catch {}
  try {
    const out = await execAsync([
      "nmcli",
      "-t",
      "-f",
      "NAME,TYPE",
      "connection",
      "show",
    ])
    savedWifi = out
      .split("\n")
      .map((l) => l.split(":"))
      .filter((p) => p[1] === "802-11-wireless" && p[0])
      .map((p) => p[0])
  } catch {}
  setNetSummary({ ip, iface, savedWifi })
}

export function forgetSavedWifi(name: string) {
  execAsync(["nmcli", "connection", "delete", name])
    .then(() => refreshNetSummary())
    .catch(() => {})
}

// ── Bluetooth escaneo ────────────────────────────────────────────────────
export const [btScanning, setBtScanning] = createState(false)

export function startBtScan(onDone: () => void) {
  if (btScanning.get()) return
  setBtScanning(true)
  execAsync(["bluetoothctl", "--timeout", "6", "scan", "on"])
    .catch(() => {})
    .finally(() => {
      setBtScanning(false)
      onDone()
    })
}

export function forgetBtDevice(mac: string, onDone: () => void) {
  execAsync(["bluetoothctl", "remove", mac])
    .catch(() => {})
    .finally(() => onDone())
}

// ── Acerca de ────────────────────────────────────────────────────────────
export interface AboutInfo {
  os: string
  kernel: string
  cpu: string
  gpu: string
  ram: string
  hypr: string
  uptime: string
}

export const [aboutInfo, setAboutInfo] = createState<AboutInfo>({
  os: "Arch Linux",
  kernel: "—",
  cpu: "—",
  gpu: "—",
  ram: "—",
  hypr: "—",
  uptime: "—",
})

export async function refreshAboutInfo() {
  const safe = async (cmd: string[]) => {
    try {
      return (await execAsync(cmd)).trim()
    } catch {
      return "—"
    }
  }
  const [os, kernel, cpu, gpu, ram, hypr, uptime] = await Promise.all([
    safe([
      "sh",
      "-c",
      "grep '^PRETTY_NAME=' /etc/os-release | cut -d= -f2 | tr -d '\"'",
    ]),
    safe(["uname", "-r"]),
    safe([
      "sh",
      "-c",
      "grep -m1 'model name' /proc/cpuinfo | cut -d: -f2 | xargs",
    ]),
    safe(["sh", "-c", "lspci | grep -iE 'vga|3d' | head -n1 | sed -E 's/.*: //; s/ \\(rev .*//; s/.*\\[([^]]+)\\]$/\\1/'"]),
    safe([
      "awk",
      '/MemTotal/{t=$2} /MemAvailable/{a=$2} END{printf "%.1f / %.1f GiB", (t-a)/1048576, t/1048576}',
      "/proc/meminfo",
    ]),
    safe(["sh", "-c", "hyprctl version | head -n1 | awk '{print $2}'"]),
    safe([
      "awk",
      '{d=int($1/86400); h=int($1%86400/3600); m=int($1%3600/60); if (d) printf "%d d ", d; printf "%d h %d min", h, m}',
      "/proc/uptime",
    ]),
  ])
  setAboutInfo({
    os: os || "Arch Linux",
    kernel,
    cpu,
    gpu,
    ram,
    hypr: hypr ? tx("Hyprland {0}", hypr) : "Hyprland",
    uptime,
  })
}

export function launchUpdaterInTerminal(): Promise<unknown> {
  return execAsync([
    "kitty",
    "--title",
    tx("MacDots · Actualizar"),
    "sh",
    "-c",
    // la ruta va como $1: no se interpola en el script
    `"$1/actualizar.sh"; echo ''; printf '%s' "$2"; read -r _`,
    "sh",
    PROJECT_DIR,
    tx("Pulsa Enter para cerrar..."),
  ]).catch(() => {})
}

// ── OSD flotante ─────────────────────────────────────────────────────────
export type OsdKind = "vol" | "brightness" | "mic"

export interface OsdData {
  visible: boolean
  kind: OsdKind
  value: number
  muted: boolean
}

export const [osdState, setOsdState] = createState<OsdData>({
  visible: false,
  kind: "vol",
  value: 50,
  muted: false,
})

let osdTimer: number | null = null
let osdReady = false

export function showOsd(kind: OsdKind, value: number, muted = false) {
  if (!userSettings.get().osdEnabled) return
  setOsdState({
    visible: true,
    kind,
    value: Math.max(0, Math.min(100, Math.round(value))),
    muted,
  })
  if (osdTimer !== null) {
    GLib.source_remove(osdTimer)
  }
  osdTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1450, () => {
    osdTimer = null
    setOsdState({ ...osdState.get(), visible: false })
    return GLib.SOURCE_REMOVE
  })
}

GLib.timeout_add(GLib.PRIORITY_DEFAULT, 2000, () => {
  osdReady = true
  return GLib.SOURCE_REMOVE
})

let lastVolKey = ""
volState.subscribe(() => {
  const v = volState.get()
  const key = `${v.vol}:${v.muted}`
  if (!osdReady) {
    lastVolKey = key
    return
  }
  if (key !== lastVolKey) {
    lastVolKey = key
    showOsd("vol", v.vol, v.muted)
  }
})
