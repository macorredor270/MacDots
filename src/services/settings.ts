import GLib from "gi://GLib"
import app from "ags/gtk4/app"
import { createState } from "ags"
import { execAsync } from "ags/process"
import { PROJECT_DIR, volState } from "./state"

export interface UserSettings {
  blur: boolean
  reducedMotion: boolean
  highOpacity: boolean
  gameMode: boolean
  dnd: boolean
  osdEnabled: boolean
  powerProfile?: string
}

const DEFAULT_SETTINGS: UserSettings = {
  blur: true,
  reducedMotion: false,
  highOpacity: false,
  gameMode: false,
  dnd: false,
  osdEnabled: true,
}

const SETTINGS_DIR = `${GLib.get_home_dir()}/.config/typetest`
const SETTINGS_FILE = `${SETTINGS_DIR}/settings.json`

function loadSettingsFromDisk(): UserSettings {
  try {
    const [ok, bytes] = GLib.file_get_contents(SETTINGS_FILE)
    if (ok && bytes) {
      const txt = new TextDecoder().decode(bytes)
      const parsed = JSON.parse(txt) as Partial<UserSettings>
      return { ...DEFAULT_SETTINGS, ...parsed }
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

export function applyWindowClasses(s: UserSettings) {
  for (const w of app.get_windows()) {
    if (s.reducedMotion) w.add_css_class("reduced-motion")
    else w.remove_css_class("reduced-motion")

    if (s.highOpacity || !s.blur) w.add_css_class("reduced-transparency")
    else w.remove_css_class("reduced-transparency")
  }
}

export function initSettingsRuntime() {
  const s = userSettings.get()
  applyWindowClasses(s)
  if (s.gameMode) {
    execAsync([
      "hyprctl",
      "--batch",
      "keyword animations:enabled 0; keyword decoration:blur:enabled 0; keyword decoration:shadow:enabled 0; keyword general:gaps_in 0; keyword general:gaps_out 0; keyword decoration:rounding 0",
    ]).catch(() => {})
  } else if (!s.blur) {
    execAsync(["hyprctl", "keyword", "decoration:blur:enabled", "0"]).catch(
      () => {},
    )
  }
  if (s.dnd) {
    execAsync(["makoctl", "mode", "-a", "no-molestar"]).catch(() => {})
  }
  if (s.powerProfile) {
    execAsync(["powerprofilesctl", "set", s.powerProfile]).catch(() => {})
  }
}

/** Sincroniza el estado real de Hyprland y Mako al abrir el panel de Ajustes. */
export async function syncLiveSettings() {
  const cur = userSettings.get()
  let blur = cur.blur
  let dnd = cur.dnd
  try {
    const out = await execAsync([
      "hyprctl",
      "getoption",
      "decoration:blur:enabled",
    ])
    if (out.includes("int: 0")) blur = false
    else if (out.includes("int: 1")) blur = true
  } catch {}
  try {
    const modes = await execAsync(["makoctl", "mode"])
    dnd = modes
      .split("\n")
      .map((l) => l.trim())
      .includes("no-molestar")
  } catch {}
  if (blur !== cur.blur || dnd !== cur.dnd) {
    const next = { ...cur, blur, dnd }
    setUserSettings(next)
    saveSettingsToDisk(next)
    applyWindowClasses(next)
  }
}

export function setBlurEnabled(enabled: boolean) {
  const next = { ...userSettings.get(), blur: enabled }
  setUserSettings(next)
  saveSettingsToDisk(next)
  applyWindowClasses(next)
  execAsync([
    "hyprctl",
    "keyword",
    "decoration:blur:enabled",
    enabled ? "1" : "0",
  ]).catch(() => {})
}

export function setReducedMotion(enabled: boolean) {
  const next = { ...userSettings.get(), reducedMotion: enabled }
  setUserSettings(next)
  saveSettingsToDisk(next)
  applyWindowClasses(next)
}

export function setHighOpacity(enabled: boolean) {
  const next = { ...userSettings.get(), highOpacity: enabled }
  setUserSettings(next)
  saveSettingsToDisk(next)
  applyWindowClasses(next)
}

export function setOsdEnabled(enabled: boolean) {
  const next = { ...userSettings.get(), osdEnabled: enabled }
  setUserSettings(next)
  saveSettingsToDisk(next)
}

export function setGameMode(enabled: boolean) {
  const next = { ...userSettings.get(), gameMode: enabled }
  setUserSettings(next)
  saveSettingsToDisk(next)
  if (enabled) {
    execAsync([
      "hyprctl",
      "--batch",
      "keyword animations:enabled 0; keyword decoration:blur:enabled 0; keyword decoration:shadow:enabled 0; keyword general:gaps_in 0; keyword general:gaps_out 0; keyword decoration:rounding 0",
    ]).catch(() => {})
  } else {
    execAsync(["hyprctl", "reload"])
      .then(() => {
        if (!userSettings.get().blur) {
          return execAsync([
            "hyprctl",
            "keyword",
            "decoration:blur:enabled",
            "0",
          ])
        }
      })
      .catch(() => {})
  }
}

export function setDndEnabled(enabled: boolean) {
  const next = { ...userSettings.get(), dnd: enabled }
  setUserSettings(next)
  saveSettingsToDisk(next)
  execAsync([
    "makoctl",
    "mode",
    enabled ? "-a" : "-r",
    "no-molestar",
  ]).catch(() => {})
}

// ── Brillo (solo en equipos con backlight) ───────────────────────────────
export const [brightnessPct, setBrightnessPct] = createState<number | null>(
  null,
)

export async function refreshBrightness(): Promise<number | null> {
  try {
    const [cur, max] = await Promise.all([
      execAsync(["brightnessctl", "g"]),
      execAsync(["brightnessctl", "m"]),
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
  execAsync(["brightnessctl", "set", `${clamped}%`]).catch(() => {})
}

// ── Perfil de energía (power-profiles-daemon en portátiles) ──────────────
export const [powerProfile, setPowerProfileState] = createState<string | null>(
  null,
)

export async function refreshPowerProfile() {
  try {
    const out = (await execAsync(["powerprofilesctl", "get"])).trim()
    if (out) setPowerProfileState(out)
  } catch {
    setPowerProfileState(null)
  }
}

export function applyPowerProfile(profile: string) {
  setPowerProfileState(profile)
  const next = { ...userSettings.get(), powerProfile: profile }
  setUserSettings(next)
  saveSettingsToDisk(next)
  execAsync(["powerprofilesctl", "set", profile]).catch(() => {})
}

// ── Audio avanzado (salidas + micrófono) ─────────────────────────────────
export interface AudioDevice {
  name: string
  desc: string
  active: boolean
}

export const [audioSinks, setAudioSinks] = createState<AudioDevice[]>([])
export const [audioSources, setAudioSources] = createState<AudioDevice[]>([])
export const [micVol, setMicVolState] = createState(50)
export const [micMuted, setMicMutedState] = createState(false)

async function parsePactlDevices(
  kind: "sinks" | "sources",
  defaultCmd: "get-default-sink" | "get-default-source",
): Promise<AudioDevice[]> {
  try {
    const [defOut, listOut] = await Promise.all([
      execAsync(["pactl", defaultCmd]),
      execAsync(["pactl", "list", kind]),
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

export async function refreshAudioDetail() {
  const [sinks, sources] = await Promise.all([
    parsePactlDevices("sinks", "get-default-sink"),
    parsePactlDevices("sources", "get-default-source"),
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

export function selectAudioSink(name: string) {
  execAsync(["pactl", "set-default-sink", name])
    .then(() => refreshAudioDetail())
    .catch(() => {})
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

// ── Red avanzada (IP, Ethernet, guardadas) ───────────────────────────────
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

// ── Acerca de (hardware & sistema) ───────────────────────────────────────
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
    safe([
      "sh",
      "-c",
      "lspci | grep -iE 'vga|3d' | head -n1 | sed 's/.*: //'",
    ]),
    safe(["sh", "-c", "free -h | awk '/Mem:/ {print $3 \" / \" $2}'"]),
    safe([
      "sh",
      "-c",
      "hyprctl version | head -n1 | awk '{print $2}'",
    ]),
    safe(["uptime", "-p"]),
  ])
  setAboutInfo({
    os: os || "Arch Linux",
    kernel,
    cpu,
    gpu,
    ram,
    hypr: hypr ? `Hyprland ${hypr}` : "Hyprland",
    uptime: uptime.replace(/^up\s+/, ""),
  })
}

export function launchUpdaterInTerminal() {
  execAsync([
    "kitty",
    "--title",
    "TypeTest · Actualizar",
    "sh",
    "-c",
    `'${PROJECT_DIR}/actualizar.sh'; echo ''; read -r -p 'Pulsa Enter para cerrar...' _`,
  ]).catch(() => {})
}

// ── OSD flotante (volumen, brillo, micro) ────────────────────────────────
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

// Habilitar disparo automático de OSD por volumen tras 2 s del arranque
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
