// Zona horaria según dónde estés: se pregunta por la IP (sin GPS ni permisos)
// al arrancar y al cambiar de red. La hora en sí la corrige NTP.
import GLib from "gi://GLib"
import { createState } from "ags"
import { execAsync } from "ags/process"
import { tx } from "../i18n"
import { userSettings } from "./settings"
import { wifiActiveSsid } from "./network"

const SOURCES = ["https://ipapi.co/timezone/", "https://ipinfo.io/timezone"]
export const [timezone, setTimezone] = createState("")
/** Lo que se rechazó en esta sesión (contraseña cancelada): no se vuelve a pedir. */
const refused = new Set<string>()
let running = false

export function validZone(zone: string): boolean {
  return /^[A-Za-z]+(\/[A-Za-z0-9_+-]+){0,2}$/.test(zone) && GLib.file_test(`/usr/share/zoneinfo/${zone}`, GLib.FileTest.IS_REGULAR)
}

async function current(): Promise<string> {
  const zone = (await execAsync(["timedatectl", "show", "-p", "Timezone", "--value"]).catch(() => "")).trim()
  setTimezone(zone)
  return zone
}

async function detect(): Promise<string> {
  for (const url of SOURCES) {
    const zone = (await execAsync(["curl", "-fsS", "--max-time", "6", url]).catch(() => "")).trim()
    if (validZone(zone)) return zone
  }
  return ""
}

/** Devuelve la zona detectada ("" si no se pudo); la aplica si es distinta. */
export async function syncTimezone(manual = false): Promise<string> {
  if (running || (!manual && !userSettings.get().autoTimezone)) return ""
  running = true
  try {
    const [found, now] = await Promise.all([detect(), current()])
    if (!found || found === now || (!manual && refused.has(found))) return found
    try {
      // timedate1 pide la contraseña con el agente de polkit de la sesión.
      await execAsync(["timedatectl", "set-timezone", found])
      await execAsync(["timedatectl", "set-ntp", "true"]).catch(() => {})
      await current()
      execAsync([
        "notify-send", "-a", "MacDots", "-i", "preferences-system-time",
        tx("Zona horaria actualizada"), tx("{0} → {1}", now || "—", found),
      ]).catch(() => {})
    } catch {
      refused.add(found)
    }
    return found
  } finally {
    running = false
  }
}

export function startTimezoneSync() {
  void current()
  GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 20, () => {
    void syncTimezone()
    return GLib.SOURCE_REMOVE
  })
  // Otra red (otra ciudad, otro país): se vuelve a mirar al rato.
  let last = wifiActiveSsid.get()
  wifiActiveSsid.subscribe(() => {
    const ssid = wifiActiveSsid.get()
    if (!ssid || ssid === last) return
    last = ssid
    GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 8, () => {
      void syncTimezone()
      return GLib.SOURCE_REMOVE
    })
  })
}
