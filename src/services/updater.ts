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

const BOOT_FILE = `${STATE_DIR}/welcome_boot`

/** `true` solo la primera vez que se pregunta en cada arranque del equipo
 * (reiniciar la shell o cerrar sesión no cuenta como arranque). */
export function isNewBoot(): boolean {
  const id = readTextFile("/proc/sys/kernel/random/boot_id")
  if (!id) return false
  if (readTextFile(BOOT_FILE) === id) return false
  writeTextFile(BOOT_FILE, id)
  return true
}

export async function markWelcomeSeen() {
  const head = await getLocalHeadSha()
  if (head) writeTextFile(WELCOMED_FILE, head)
}

// El instalador borra este archivo cuando termina bien.
export function updateUnfinished(): boolean {
  const file = `${GLib.get_home_dir()}/.local/state/macdots/progreso`
  return GLib.file_test(file, GLib.FileTest.EXISTS)
}

// Se avisa una vez por versión y sesión: al volver a entrar se recuerda.
let announced = ""

function announce(remoteSha: string) {
  if (announced === remoteSha || userSettings.get().dnd) return
  announced = remoteSha
  execAsync([
    "notify-send",
    "-a",
    "MacDots",
    tx("Tu MacDots está desactualizado"),
    tx("Hay una versión nueva ({0}). Pulsa la campana para actualizar.", remoteSha),
  ]).catch(() => {})
}

const OFFICIAL_REPO_URL = "https://github.com/macorredor270/MacDots.git"

/** Comprueba en segundo plano (1 sola petición ligera git ls-remote) si hay commits nuevos. */
// Devuelve null si no se pudo preguntar: no es lo mismo que «estás al día».
export async function checkRemoteUpdate(): Promise<boolean | null> {
  try {
    const localFull = (
      await execAsync(["git", "-C", PROJECT_DIR, "rev-parse", "HEAD"])
    ).trim()
    // Sin origin, o si pide una clave que no hay (SSH), vale el oficial.
    const ask = (remote: string) =>
      execAsync([
        // Se pregunta solo y a menudo: nunca puede abrir un diálogo de clave.
        "env",
        "GIT_TERMINAL_PROMPT=0",
        "GIT_SSH_COMMAND=ssh -o BatchMode=yes",
        "SSH_ASKPASS_REQUIRE=never",
        "timeout",
        "10",
        "git",
        "-C",
        PROJECT_DIR,
        "ls-remote",
        remote,
        "refs/heads/main",
      ])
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
    if (available) announce(remoteSha)

    return available
  } catch {
    return null
  }
}

let updaterStarted = false

/** Pregunta cada 30 s si hay versión nueva: una sola petición `git ls-remote`. */
export function startUpdateChecker() {
  if (updaterStarted) return
  updaterStarted = true

  // Si la vez anterior se cortó, se recuerda al entrar.
  if (updateUnfinished() && !userSettings.get().dnd) {
    execAsync([
      "notify-send", "-a", "MacDots",
      tx("La actualización quedó a medias"),
      tx("Al actualizar sigue por donde se quedó"),
    ]).catch(() => {})
  }

  GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 30, () => {
    void checkRemoteUpdate()
    return GLib.SOURCE_CONTINUE
  })
}
