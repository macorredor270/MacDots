import { tx } from "../i18n"
import GLib from "gi://GLib"
import { createState } from "ags"
import { execAsync } from "ags/process"
import { PROJECT_DIR } from "./state"
import { userSettings } from "./settings"

export interface UpdateStatus {
  available: boolean
  localSha: string
  remoteSha: string
  checkedAt: string
  changes: string[]
}

const STATE_DIR = `${GLib.get_home_dir()}/.local/state/macdots`
const WELCOMED_FILE = `${STATE_DIR}/welcomed_sha`
const NOTIFIED_FILE = `${STATE_DIR}/notified_sha`

export const [updateStatus, setUpdateStatus] = createState<UpdateStatus>({
  available: false,
  localSha: "",
  remoteSha: "",
  checkedAt: "",
  changes: [],
})

function readTextFile(path: string): string {
  try {
    const [ok, bytes] = GLib.file_get_contents(path)
    if (ok && bytes) return new TextDecoder().decode(bytes).trim()
  } catch {}
  return ""
}

function writeTextFile(path: string, content: string) {
  try {
    GLib.mkdir_with_parents(STATE_DIR, 0o755)
    GLib.file_set_contents(path, content.trim() + "\n")
  } catch {}
}

export async function getLocalHeadSha(): Promise<string> {
  try {
    return (
      await execAsync([
        "git",
        "-C",
        PROJECT_DIR,
        "rev-parse",
        "--short",
        "HEAD",
      ])
    ).trim()
  } catch {
    return ""
  }
}

export async function getRecentChangelog(limit = 12): Promise<string[]> {
  try {
    const out = await execAsync([
      "git",
      "-C",
      PROJECT_DIR,
      "log",
      `-${limit}`,
      "--pretty=format:%h · %s (%cr)",
    ])
    return out
      .split("\n")
      .map((l) => l.trim())
      .filter((l) => l.length > 0)
  } catch {
    return []
  }
}

/** Comprueba si es la primera vez o si el repo se acaba de actualizar desde la última visita. */
export async function checkFirstRunOrUpdated(): Promise<
  "first" | "updated" | "none"
> {
  const head = await getLocalHeadSha()
  if (!head) return "none"
  const seen = readTextFile(WELCOMED_FILE)
  if (!seen) return "first"
  if (seen !== head) return "updated"
  return "none"
}

export async function markWelcomeSeen() {
  const head = await getLocalHeadSha()
  if (head) writeTextFile(WELCOMED_FILE, head)
}

const OFFICIAL_REPO_URL = "https://github.com/macorredor270/MacDots.git"

/** Comprueba en segundo plano (1 sola petición ligera git ls-remote) si hay commits nuevos. */
// Devuelve null si no se pudo preguntar: no es lo mismo que «estás al día».
export async function checkRemoteUpdate(silent = false): Promise<boolean | null> {
  try {
    const localFull = (
      await execAsync(["git", "-C", PROJECT_DIR, "rev-parse", "HEAD"])
    ).trim()
    // Sin origin, o si pide una clave que no hay (SSH), vale el oficial.
    const ask = (remote: string) =>
      execAsync(["timeout", "10", "git", "-C", PROJECT_DIR, "ls-remote", remote, "refs/heads/main"])
    const out = await ask("origin").catch(() => ask(OFFICIAL_REPO_URL))
    const remoteFull = out.trim().split(/\s+/)[0] ?? ""
    if (!remoteFull || !localFull) return null

    const localSha = localFull.slice(0, 7)
    const remoteSha = remoteFull.slice(0, 7)
    // Si ese commit ya está dentro de tu copia (vas por delante) no hay nada
    // que actualizar. Un commit desconocido hace fallar la orden: sí lo hay.
    const contained = await execAsync([
      "git",
      "-C",
      PROJECT_DIR,
      "merge-base",
      "--is-ancestor",
      remoteFull,
      "HEAD",
    ])
      .then(() => true)
      .catch(() => false)
    const available = !contained
    const now = new Date()
    const checkedAt = `${String(now.getHours()).padStart(2, "0")}:${String(
      now.getMinutes(),
    ).padStart(2, "0")}`
    const changes = await getRecentChangelog(10)

    setUpdateStatus({
      available,
      localSha,
      remoteSha,
      checkedAt,
      changes,
    })

    if (available && !silent && !userSettings.get().dnd) {
      const notified = readTextFile(NOTIFIED_FILE)
      if (notified !== remoteSha) {
        writeTextFile(NOTIFIED_FILE, remoteSha)
        execAsync([
          "notify-send",
          "-a",
          "MacDots",
          tx("Actualización disponible"),
          tx("Hay cambios nuevos en MacDots ({0}). Pulsa Super + H o abre Ajustes para actualizar.", remoteSha),
        ]).catch(() => {})
      }
    }
    return available
  } catch {
    return null
  }
}

let updaterStarted = false

/**
 * Arranca el daemon silencioso de comprobación de actualizaciones:
 * - Primer chequeo a los 90 s del inicio de sesión.
 * - Siguientes cada 4 horas + jitter aleatorio (5–20 min) para no saturar PC ni red.
 */
export function startUpdateChecker() {
  if (updaterStarted) return
  updaterStarted = true

  GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 90, () => {
    void checkRemoteUpdate(false)
    const scheduleNext = () => {
      const jitterSec = 300 + Math.floor(Math.random() * 900)
      GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 4 * 3600 + jitterSec, () => {
        void checkRemoteUpdate(false)
        scheduleNext()
        return GLib.SOURCE_REMOVE
      })
    }
    scheduleNext()
    return GLib.SOURCE_REMOVE
  })
}
