// Comunidad: perfiles, conectados en tiempo real, chat, directos cifrados y archivos.
// Desactivada de fábrica: hasta que se enciende en Ajustes no se envía nada.
import GLib from "gi://GLib"
import Gio from "gi://Gio"
import { createState } from "ags"
import { execAsync } from "ags/process"
import { tx } from "../i18n"
import { PROJECT_DIR } from "./state"
import { userSettings } from "./settings"
import { VERSION } from "../components/ProjectCard"

export interface Profile {
  uid: string
  apodo: string
  marca: string
  frase: string
  publica: string
  avatar: number
}

export interface Attachment {
  id: string
  name: string
  size: number
  image: boolean
}

export interface Message {
  n: number
  t: number
  from: string
  to: string // "" = canal general
  text: string
  file: Attachment | null
  /** Momento de la última edición (segundos); 0 si nunca se editó. */
  edited: number
}

export type Status = "apagado" | "sin-servidor" | "conectando" | "conectado" | "sin-conexion" | "caido" | "vetado"

export const [status, setStatus] = createState<Status>("apagado")

/** Canales oficiales de soporte: se enseñan cuando el servidor no responde. */
export const SUPPORT = {
  instagram: "https://www.instagram.com/macorredor.dev",
  tiktok: "https://www.tiktok.com/@macorredor.dev",
  issues: "https://github.com/macorredor270/MacDots/issues",
}
/** Aviso que se puede cambiar desde GitHub aunque el servidor esté apagado. */
const STATUS_FILE_URL = "https://raw.githubusercontent.com/macorredor270/MacDots/main/estado.json"
export type Announcement = { text: string; level: "info" | "aviso" | "caida" }
export const [announcement, setAnnouncement] = createState<Announcement>({ text: "", level: "info" })
/** El servidor pide una versión más nueva del cliente. */
export const [outdated, setOutdated] = createState(false)
export const [me, setMe] = createState<Profile | null>(null)
export const [people, setPeople] = createState<Record<string, Profile>>({})
export const [online, setOnline] = createState<string[]>([])
export const [messages, setMessages] = createState<Message[]>([])
export const [blocked, setBlocked] = createState<string[]>([])
export const [notice, setNotice] = createState("")
/** Quién está escribiendo ahora: uid → a quién ("" = canal general) y hasta cuándo se da por válido. */
export const [typing, setTyping] = createState<Record<string, { to: string; until: number }>>({})
export const [unread, setUnread] = createState<Record<string, number>>({})
/** Segundos hasta que una cuenta nueva puede mandar archivos y directos. */
export const [newWait, setNewWait] = createState(0)
/** Sube cuando llega un avatar o una miniatura, para redibujar. */
export const [imagesTick, setImagesTick] = createState(0)

const HOME = GLib.get_home_dir()
const STATE = `${HOME}/.local/state/macdots/comunidad`
const CACHE = `${GLib.get_user_cache_dir()}/macdots/comunidad`
const SECRET = `${STATE}/clave`
const HEADER = `${STATE}/cabecera`
const AGE_KEY = `${STATE}/age.txt`
const READ = `${STATE}/leido.json`
const MAX_FILE = 90 * 1024 * 1024 // el servidor corta aquí: Cloudflare no deja pasar más de 100 MB
const MAX_AVATAR = 2 * 1024 * 1024
export const MAX_TEXT = 2000
const ID = /^[0-9a-f]{32}$/
const UID = /^[0-9a-f]{16}$/

export const hasAge = () => !!GLib.find_program_in_path("age")

function readText(path: string): string {
  try {
    const [ok, bytes] = GLib.file_get_contents(path)
    if (ok && bytes) return new TextDecoder().decode(bytes)
  } catch {}
  return ""
}

function writePrivate(path: string, text: string) {
  GLib.mkdir_with_parents(STATE, 0o700)
  GLib.file_set_contents_full(path, new TextEncoder().encode(text), GLib.FileSetContentsFlags.CONSISTENT, 0o600)
}

/** Primero la dirección propia del equipo; si no, la que trae el proyecto. */
export function serverUrl(): string {
  for (const path of [`${HOME}/.config/macdots/comunidad.url`, `${PROJECT_DIR}/config/comunidad.url`]) {
    const line = readText(path)
      .split("\n")
      .map((l) => l.trim())
      .find((l) => /^https?:\/\/[^\s#]+$/.test(l))
    if (line) return line.replace(/\/+$/, "")
  }
  return ""
}

// La clave identifica a esta persona. Va en un archivo, nunca en la línea de órdenes.
function ensureSecret() {
  if (!/^[0-9a-f]{64}$/.test(readText(SECRET).trim())) {
    const random = GLib.uuid_string_random() + GLib.uuid_string_random()
    writePrivate(SECRET, random.replace(/-/g, "") + "\n")
  }
  writePrivate(HEADER, `Authorization: Bearer ${readText(SECRET).trim()}\n`)
}

function run(argv: string[], stdin: string): Promise<string> {
  return new Promise((resolve, reject) => {
    const proc = Gio.Subprocess.new(
      argv,
      Gio.SubprocessFlags.STDIN_PIPE | Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE,
    )
    proc.communicate_utf8_async(stdin, null, (_p, res) => {
      try {
        const [, out] = proc.communicate_utf8_finish(res)
        if (!proc.get_successful()) return reject(new Error(argv[0]))
        resolve(out ?? "")
      } catch (e) {
        reject(e)
      }
    })
  })
}

async function publicKey(): Promise<string> {
  if (!hasAge()) return ""
  try {
    if (!GLib.file_test(AGE_KEY, GLib.FileTest.EXISTS)) {
      GLib.mkdir_with_parents(STATE, 0o700)
      // Claves X25519: las post-cuánticas por defecto ocupan 2000 caracteres.
      await execAsync(["age-keygen", "-pq=false", "-o", AGE_KEY]).catch(() =>
        execAsync(["age-keygen", "-o", AGE_KEY]),
      )
    }
    return (await execAsync(["age-keygen", "-y", AGE_KEY])).trim()
  } catch (e) {
    console.error("[typetest] clave de directos:", String(e))
    return ""
  }
}

// ── Peticiones ───────────────────────────────────────────────────────────
class ServerError extends Error {
  constructor(public code: number, public reason: string, public wait: number) {
    super(`${code} ${reason}`)
  }
}

async function call(method: string, path: string, extra: string[] = []): Promise<any> {
  const url = serverUrl()
  if (!url) throw new ServerError(0, "sin servidor", 0)
  const out = await execAsync([
    "curl", "-sS", "--max-time", "60", "--connect-timeout", "8",
    "-X", method, "-H", `@${HEADER}`, "-w", "\n%{http_code}", ...extra, url + path,
  ]).catch(() => {
    throw new ServerError(0, "sin conexión", 0)
  })
  const cut = out.lastIndexOf("\n")
  const code = Number(out.slice(cut + 1))
  let data: any = {}
  try {
    data = JSON.parse(out.slice(0, cut))
  } catch {}
  if (code !== 200) throw new ServerError(code, String(data.error ?? ""), Number(data.espera) || 0)
  return data
}

const json = (body: object) => ["-H", "Content-Type: application/json", "--data-binary", JSON.stringify(body)]

/** El motivo del servidor, en el idioma de la barra. */
function explain(e: unknown): string {
  if (!(e instanceof ServerError)) return tx("No hay conexión con el servidor")
  const r = e.reason
  if (r.includes("cuenta nueva")) {
    // La cuenta atrás ya lo dice; no hace falta otro aviso.
    countDown(e.wait || 60)
    return ""
  }
  if (r.includes("límite de hoy")) return tx("Has llegado a tu límite de archivos de hoy")
  if (r.includes("lleno")) return tx("El espacio de archivos está lleno; los mensajes siguen funcionando")
  if (r.includes("ya no se puede editar")) return tx("Ya no se puede editar: pasaron más de 2 horas")
  if (r.includes("no existe ese mensaje")) return tx("Ese mensaje ya no existe")
  if (r.includes("ya lo has enviado")) return tx("Ese mensaje ya lo has enviado")
  if (e.code === 413) return tx("El archivo supera los {0} MB", MAX_FILE / 1048576)
  if (e.code === 429) return tx("Espera {0} s", e.wait || 5)
  if (e.code === 403) return tx("No puedes escribir en este chat")
  return tx("No hay conexión con el servidor")
}

let waitTimer = 0
function countDown(seconds: number) {
  setNewWait(seconds)
  if (waitTimer) GLib.source_remove(waitTimer)
  waitTimer = 0
  if (seconds <= 0) return
  // Contra el reloj y no sumando ticks: así no se retrasa si el equipo duerme.
  const end = GLib.get_monotonic_time() + seconds * 1_000_000
  waitTimer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 1, () => {
    const left = Math.max(0, Math.ceil((end - GLib.get_monotonic_time()) / 1_000_000))
    setNewWait(left)
    if (left > 0) return GLib.SOURCE_CONTINUE
    waitTimer = 0
    return GLib.SOURCE_REMOVE
  })
}

let noticeTimer = 0
export function say(text: string) {
  setNotice(text)
  if (noticeTimer) GLib.source_remove(noticeTimer)
  noticeTimer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 6, () => {
    noticeTimer = 0
    setNotice("")
    return GLib.SOURCE_REMOVE
  })
}

// ── Sin leer ─────────────────────────────────────────────────────────────
export const [viewing, setViewing] = createState<string | null>(null) // null = ventana cerrada

function lastRead(): Record<string, number> {
  try {
    return JSON.parse(readText(READ) || "{}")
  } catch {
    return {}
  }
}

export const conversationOf = (m: Message, self: string) => (m.to === "" ? "" : m.from === self ? m.to : m.from)

function countUnread() {
  const self = me.get()?.uid
  if (!self) return setUnread({})
  const seen = lastRead()
  const out: Record<string, number> = {}
  for (const m of messages.get()) {
    const conv = conversationOf(m, self)
    if (m.from !== self && conv !== viewing.get() && m.n > (seen[conv] ?? 0)) out[conv] = (out[conv] ?? 0) + 1
  }
  setUnread(out)
}

export function openConversation(conv: string | null) {
  setViewing(conv)
  const self = me.get()?.uid
  if (conv !== null && self) {
    const top = Math.max(0, ...messages.get().filter((m) => conversationOf(m, self) === conv).map((m) => m.n))
    if (top) writePrivate(READ, JSON.stringify({ ...lastRead(), [conv]: top }))
  }
  countUnread()
}

// Quien quiera enterarse de cada mensaje nuevo (los avisos del escritorio).
let arrived: (m: Message) => void = () => {}
export const onMessage = (fn: (m: Message) => void) => (arrived = fn)

// ── Lo que llega ─────────────────────────────────────────────────────────
const text = (v: unknown, max: number) =>
  String(v ?? "").replace(/[\u0000-\u0008\u000b-\u001f\u007f​-‏‪-‮⁦-⁩]/g, "").slice(0, max)

function remember(list: unknown) {
  if (!Array.isArray(list)) return
  const next = { ...people.get() }
  for (const p of list) {
    if (!UID.test(p?.uid)) continue
    next[p.uid] = {
      uid: p.uid,
      apodo: text(p.apodo, 16) || "anon",
      marca: p.uid.slice(0, 4),
      frase: text(p.frase, 80),
      publica: /^age1[0-9a-z]{58}$/.test(p.publica) ? p.publica : "",
      avatar: Number(p.avatar) || 0,
    }
  }
  setPeople(next)
}

async function incoming(raw: any): Promise<Message | null> {
  if (typeof raw?.n !== "number" || !UID.test(raw.de)) return null
  let body = text(raw.texto, MAX_TEXT)
  let name = raw.archivo ? text(raw.archivo.nombre, 120) : ""
  if (raw.para && raw.cifrado) {
    try {
      const plain = await run(["age", "-d", "-i", AGE_KEY], String(raw.cifrado))
      if (raw.archivo) name = text(plain, 120)
      else body = text(plain, MAX_TEXT)
    } catch {
      body = tx("No se pudo descifrar")
    }
  }
  const file =
    raw.archivo && ID.test(raw.archivo.id)
      ? { id: raw.archivo.id, name: name || "archivo", size: Number(raw.archivo.bytes) || 0, image: !!raw.archivo.imagen }
      : null
  return { n: raw.n, t: Number(raw.t) || 0, from: raw.de, to: UID.test(raw.para) ? raw.para : "", text: body, file, edited: Number(raw.editado) || 0 }
}

const TYPING_MS = 5000
let typingTimer = 0

function expireTyping() {
  if (typingTimer) return
  typingTimer = GLib.timeout_add(GLib.PRIORITY_LOW, 1000, () => {
    const now = GLib.get_monotonic_time() / 1000
    const left = Object.fromEntries(Object.entries(typing.get()).filter(([, t]) => t.until > now))
    if (Object.keys(left).length !== Object.keys(typing.get()).length) setTyping(left)
    if (Object.keys(left).length) return GLib.SOURCE_CONTINUE
    typingTimer = 0
    return GLib.SOURCE_REMOVE
  })
}

/** Quiénes escriben en esta conversación (sin contarme a mí). */
export function whoTypes(all: Record<string, { to: string; until: number }>, conv: string, self: string): string[] {
  return Object.entries(all)
    .filter(([uid, t]) => uid !== self && (conv === "" ? t.to === "" : uid === conv && t.to === self))
    .map(([uid]) => uid)
}

let lastTyping = 0

/** Avisa a los demás de que estás escribiendo (como mucho cada 3 s). */
export function pingTyping(to: string) {
  if (status.get() !== "conectado") return
  const now = GLib.get_monotonic_time() / 1000
  if (now - lastTyping < 3000) return
  lastTyping = now
  call("POST", "/escribiendo", json(to ? { para: to } : {})).catch(() => {})
}

// Los eventos se procesan en orden aunque descifrar tarde.
let queue = Promise.resolve()

function handle(event: string, data: any) {
  queue = queue
    .then(async () => {
      if (event === "hola") {
        setMe(data.yo)
        remember(data.usuarios)
        setOnline((data.conectados ?? []).filter((u: string) => UID.test(u)))
        setBlocked(data.bloqueados ?? [])
        const list = await Promise.all((data.mensajes ?? []).map(incoming))
        setMessages(list.filter((m): m is Message => !!m))
        setStatus("conectado")
        const aviso = typeof data.aviso === "string" ? data.aviso.trim().slice(0, 300) : ""
        if (aviso) setAnnouncement({ text: aviso, level: "aviso" })
        else if (serverNotice) setAnnouncement({ text: "", level: "info" })
        serverNotice = !!aviso
        if (!aviso && announcement.get().level === "caida") setAnnouncement({ text: "", level: "info" })
        setOutdated(typeof data.cliente_minimo === "string" && olderThan(VERSION, data.cliente_minimo))
        countDown(Number(data.espera) || 0)
        countUnread()
        syncFace(data.yo)
        void syncProfile()
      } else if (event === "aviso") {
        const aviso = typeof data.aviso === "string" ? data.aviso.trim().slice(0, 300) : ""
        serverNotice = !!aviso
        setAnnouncement({ text: aviso, level: "aviso" })
        if (!aviso) void readStatusFile()
      } else if (event === "mensaje") {
        remember([data.autor])
        const m = await incoming(data.mensaje)
        if (!m || messages.get().some((o) => o.n === m.n)) return
        if (typing.get()[m.from]) {
          const { [m.from]: _gone, ...rest } = typing.get()
          setTyping(rest)
        }
        setMessages([...messages.get(), m].slice(-400))
        const self = me.get()?.uid ?? ""
        if (viewing.get() === conversationOf(m, self)) openConversation(viewing.get())
        else countUnread()
        arrived(m)
      } else if (event === "escribiendo") {
        const uid = String(data.uid ?? "")
        if (!UID.test(uid) || uid === me.get()?.uid) return
        const to = UID.test(String(data.para ?? "")) ? String(data.para) : ""
        setTyping({ ...typing.get(), [uid]: { to, until: GLib.get_monotonic_time() / 1000 + TYPING_MS } })
        expireTyping()
      } else if (event === "editado") {
        const m = await incoming(data.mensaje)
        if (!m) return
        const all = messages.get()
        if (!all.some((o) => o.n === m.n)) return
        setMessages(all.map((o) => (o.n === m.n ? m : o)))
        const self = me.get()?.uid ?? ""
        if (viewing.get() === conversationOf(m, self)) openConversation(viewing.get())
      } else if (event === "borrado") {
        const gone = new Set<number>(data.n ?? [])
        setMessages(messages.get().filter((m) => !gone.has(m.n)))
        countUnread()
      } else if (event === "conectados") {
        remember(data.usuarios)
        setOnline((data.usuarios ?? []).map((u: Profile) => u.uid).filter((u: string) => UID.test(u)))
      } else if (event === "perfil") {
        remember([data.usuario])
      }
    })
    .catch((e) => console.error("[typetest] comunidad:", String(e)))
}

// ── Conexión ─────────────────────────────────────────────────────────────
let stream: Gio.Subprocess | null = null
let generation = 0
let retry = 0
let retryTimer = 0

function disconnect() {
  generation++
  if (retryTimer) GLib.source_remove(retryTimer)
  retryTimer = 0
  stream?.force_exit()
  stream = null
}

function later(seconds: number) {
  const mine = generation
  retryTimer = GLib.timeout_add_seconds(GLib.PRIORITY_LOW, seconds, () => {
    retryTimer = 0
    if (mine === generation) connect()
    return GLib.SOURCE_REMOVE
  })
}

async function register() {
  const { reto, bits } = await call("GET", "/reto")
  const solucion = (
    await execAsync(["python3", "-I", `${PROJECT_DIR}/scripts/comunidad_reto.py`, String(reto), String(bits)])
  ).trim()
  const s = userSettings.get()
  await call("POST", "/registro", json({ reto, solucion, apodo: s.nick, frase: s.frase, publica: await publicKey() }))
}

/** Lee `estado.json` del repositorio. Devuelve si hay internet. */
async function readStatusFile(): Promise<boolean> {
  let out = ""
  try {
    out = await execAsync([
      "curl", "-sS", "--max-time", "8", "-w", "\n%{http_code}",
      `${STATUS_FILE_URL}?t=${Math.floor(Date.now() / 60000)}`,
    ])
  } catch {
    return false
  }
  // Cualquier respuesta de GitHub (aunque sea 404) demuestra que hay internet.
  const cut = out.lastIndexOf("\n")
  const code = Number(out.slice(cut + 1))
  if (!code) return false
  let data: any = {}
  if (code === 200) {
    try {
      data = JSON.parse(out.slice(0, cut))
    } catch {}
  }
  const text = typeof data.aviso === "string" ? data.aviso.trim().slice(0, 300) : ""
  const level = ["info", "aviso", "caida"].includes(data.nivel) ? data.nivel : "info"
  if (!serverNotice) setAnnouncement({ text, level })
  return true
}

/** Aviso puesto en el propio servidor: manda sobre el de GitHub mientras haya conexión. */
let serverNotice = false

/** "v1.2" < "1.10": compara números, no texto. */
export function olderThan(version: string, minimum: string): boolean {
  const a = version.replace(/^v/, "").split(".").map(Number)
  const b = minimum.replace(/^v/, "").split(".").map(Number)
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    const x = a[i] || 0
    const y = b[i] || 0
    if (x !== y) return x < y
  }
  return false
}

export function connect() {
  disconnect()
  if (!userSettings.get().community) return setStatus("apagado")
  const url = serverUrl()
  if (!url) return setStatus("sin-servidor")
  ensureSecret()
  // Al reintentar se mantiene el aviso de caída o de sin conexión: así no parpadea.
  if (!["conectado", "caido", "sin-conexion"].includes(status.get())) setStatus("conectando")
  const mine = generation
  const proc = Gio.Subprocess.new(
    [
      // Sin --speed-limit: el latido del servidor son 3 bytes cada 10 s y curl lo tomaba por una
      // conexión muerta, así que cortaba y reconectaba cada ~45 s. Ahora vigila la propia app.
      "curl", "-sSN", "--connect-timeout", "8", "--keepalive-time", "15",
      "-H", `@${HEADER}`, "-w", "\nHTTP %{http_code}\n", `${url}/eventos`,
    ],
    Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE,
  )
  stream = proc
  const reader = new Gio.DataInputStream({ base_stream: proc.get_stdout_pipe()! })
  let event = ""
  let code = 0

  // El servidor manda un latido cada 10 s: si en 35 s no llega nada, la conexión está muerta.
  let lastSeen = GLib.get_monotonic_time()
  const watchdog = GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 10, () => {
    if (mine !== generation) return GLib.SOURCE_REMOVE
    if ((GLib.get_monotonic_time() - lastSeen) / 1e6 > 35) {
      proc.force_exit()
      return GLib.SOURCE_REMOVE
    }
    return GLib.SOURCE_CONTINUE
  })

  const finished = async () => {
    if (mine !== generation) return
    GLib.source_remove(watchdog)
    if (code === 401) {
      try {
        await register()
        if (mine === generation) later(1)
        return
      } catch (e) {
        say(explain(e))
      }
    }
    if (code === 403) return setStatus("vetado")
    const wasUp = status.get() === "conectado"
    retry = Math.min(retry + 1, 5)
    // Un corte suelto se arregla en silencio: solo se avisa si la reconexión falla otra vez.
    if (!wasUp || retry >= 2) {
      setOnline([])
      setTyping({})
      setStatus("sin-conexion")
      // ¿Es tu conexión o es el servidor? Si GitHub responde, el que falla es el servidor.
      const originDown = [502, 503, 504, 520, 521, 522, 523, 530].includes(code)
      void readStatusFile().then((internet) => {
        if (mine === generation && status.get() === "sin-conexion" && (internet || originDown)) setStatus("caido")
      })
    }
    later(wasUp && retry === 1 ? 1 : [2, 5, 10, 30, 60][retry - 1])
  }

  const next = () => {
    reader.read_line_async(GLib.PRIORITY_DEFAULT, null, (_s, res) => {
      if (mine !== generation) return
      let line: string | null = null
      try {
        const [bytes] = reader.read_line_finish(res)
        if (bytes !== null) line = new TextDecoder().decode(bytes)
      } catch {}
      if (line === null) return void finished()
      lastSeen = GLib.get_monotonic_time()
      if (line.startsWith("event: ")) event = line.slice(7)
      else if (line.startsWith("data: ")) {
        retry = 0
        try {
          handle(event, JSON.parse(line.slice(6)))
        } catch {}
      } else if (line.startsWith("HTTP ")) code = Number(line.slice(5))
      next()
    })
  }
  next()
}

// ── Lo que se hace ───────────────────────────────────────────────────────
async function syncProfile() {
  const self = me.get()
  if (!self) return
  const s = userSettings.get()
  const changes: Record<string, string> = {}
  const nick = s.nick.trim() || "anon"
  if (nick !== self.apodo) changes.apodo = nick
  if (s.frase.trim() !== self.frase) changes.frase = s.frase
  const key = await publicKey()
  if (key && key !== self.publica) changes.publica = key
  if (!Object.keys(changes).length) return
  try {
    const { yo } = await call("PUT", "/perfil", json(changes))
    setMe(yo)
    remember([yo])
  } catch (e) {
    say(explain(e))
  }
}

async function recipientsFor(to: string): Promise<string[] | null> {
  const theirs = people.get()[to]?.publica
  const mine = await publicKey()
  if (!hasAge() || !mine) {
    say(tx("Instala «age» para los mensajes directos (escribe actualizar)"))
    return null
  }
  if (!theirs) {
    say(tx("Esta persona aún no puede recibir directos"))
    return null
  }
  return ["-r", theirs, "-r", mine]
}

export async function sendText(to: string, body: string): Promise<boolean> {
  const clean = body.trim().slice(0, MAX_TEXT)
  if (!clean || status.get() !== "conectado") return false
  try {
    if (!to) await call("POST", "/mensajes", json({ texto: clean }))
    else {
      const keys = await recipientsFor(to)
      if (!keys) return false
      const cifrado = await run(["age", "-a", ...keys], clean)
      await call("POST", "/mensajes", json({ para: to, cifrado }))
    }
    return true
  } catch (e) {
    say(explain(e))
    return false
  }
}

/** Como en WhatsApp: se edita hasta dos horas después de enviarlo (lo manda el servidor). */
export const EDIT_WINDOW = 7200
export const canEdit = (m: Message, self: string | undefined) =>
  !!self && m.from === self && !m.file && Date.now() / 1000 - m.t < EDIT_WINDOW

export async function editMessage(m: Message, body: string): Promise<boolean> {
  const clean = body.trim().slice(0, MAX_TEXT)
  if (!clean || status.get() !== "conectado") return false
  try {
    if (!m.to) await call("PUT", `/mensajes/${m.n}`, json({ texto: clean }))
    else {
      const keys = await recipientsFor(m.to)
      if (!keys) return false
      const cifrado = await run(["age", "-a", ...keys], clean)
      await call("PUT", `/mensajes/${m.n}`, json({ cifrado }))
    }
    return true
  } catch (e) {
    say(explain(e))
    return false
  }
}

const sizeOf = (path: string) =>
  Gio.File.new_for_path(path).query_info("standard::size,standard::type", Gio.FileQueryInfoFlags.NONE, null).get_size()

export async function sendFile(to: string, path: string): Promise<boolean> {
  if (status.get() !== "conectado") return false
  let temp = ""
  try {
    if (!GLib.file_test(path, GLib.FileTest.IS_REGULAR)) return false
    if (sizeOf(path) > MAX_FILE) {
      say(tx("El archivo supera los {0} MB", MAX_FILE / 1048576))
      return false
    }
    const name = GLib.path_get_basename(path)
    let upload = path
    const headers = ["-H", "Content-Type: application/octet-stream"]
    let query = `nombre=${GLib.uri_escape_string(name, null, false)}`
    if (to) {
      const keys = await recipientsFor(to)
      if (!keys) return false
      GLib.mkdir_with_parents(CACHE, 0o700)
      temp = `${CACHE}/envio-${GLib.uuid_string_random()}`
      await execAsync(["age", ...keys, "-o", temp, path])
      upload = temp
      // El nombre también viaja cifrado.
      const sealed = await run(["age", "-a", ...keys], name)
      headers.push("-H", `X-Nombre-Cifrado: ${GLib.base64_encode(new TextEncoder().encode(sealed))}`)
      query = `para=${to}`
    }
    say(tx("Enviando…"))
    await call("POST", `/archivos?${query}`, [...headers, "--data-binary", `@${upload}`])
    say("")
    return true
  } catch (e) {
    say(explain(e))
    return false
  } finally {
    if (temp) GLib.unlink(temp)
  }
}

// Nunca se sale de la carpeta de descargas ni se pisa un archivo.
function destination(name: string): string {
  const downloads = GLib.get_user_special_dir(GLib.UserDirectory.DIRECTORY_DOWNLOAD) ?? `${HOME}/Downloads`
  const dir = `${downloads}/MacDots`
  GLib.mkdir_with_parents(dir, 0o755)
  const safe = name.replace(/[/\\\u0000-\u001f]/g, "").replace(/^[.\s]+/, "") || "archivo"
  const dot = safe.lastIndexOf(".")
  const [stem, ext] = dot > 0 ? [safe.slice(0, dot), safe.slice(dot)] : [safe, ""]
  let path = `${dir}/${safe}`
  for (let i = 1; GLib.file_test(path, GLib.FileTest.EXISTS); i++) path = `${dir}/${stem} (${i})${ext}`
  return path
}

export const isProgram = (name: string) =>
  /\.(sh|bash|zsh|fish|py|pl|rb|js|jar|run|bin|appimage|desktop|exe|msi|bat|cmd|ps1|vbs|scr|apk|deb|rpm|so|elf)$/i.test(name)

const saved = new Map<string, string>()

/** Descarga el adjunto a Descargas/MacDots y devuelve dónde quedó (o null si falló). */
export async function download(m: Message): Promise<string | null> {
  if (!m.file) return null
  const dest = destination(m.file.name)
  const temp = `${dest}.parcial`
  try {
    await call("GET", `/archivos/${m.file.id}`, ["-o", temp]).catch((e) => {
      // Con -o la respuesta no es JSON: solo cuenta el código.
      if (!(e instanceof ServerError) || e.code !== 200) throw e
    })
    if (m.to) await execAsync(["age", "-d", "-i", AGE_KEY, "-o", dest, temp])
    else Gio.File.new_for_path(temp).move(Gio.File.new_for_path(dest), Gio.FileCopyFlags.NONE, null, null)
    GLib.chmod(dest, 0o644)
    saved.set(m.file.id, dest)
    say(tx("Guardado en {0}", dest.replace(HOME, "~")))
    return dest
  } catch (e) {
    say(explain(e))
    return null
  } finally {
    if (GLib.file_test(temp, GLib.FileTest.EXISTS)) GLib.unlink(temp)
  }
}

/** Doble clic: las imágenes se abren con el visor; el resto solo se descarga (nunca se ejecuta nada). */
export async function openAttachment(m: Message) {
  if (!m.file) return
  let path = saved.get(m.file.id) ?? null
  if (!path || !GLib.file_test(path, GLib.FileTest.EXISTS)) path = await download(m)
  if (path && m.file.image && !m.to) {
    try {
      Gio.AppInfo.launch_default_for_uri(GLib.filename_to_uri(path, null), null)
    } catch {
      say(tx("Guardado en {0}", path.replace(HOME, "~")))
    }
  }
}

export async function setAvatar(path: string) {
  if (status.get() !== "conectado") return
  try {
    if (sizeOf(path) > MAX_AVATAR) return say(tx("La foto supera los {0} MB", MAX_AVATAR / 1048576))
    const { yo } = await call("PUT", "/avatar", ["-H", "Content-Type: application/octet-stream", "--data-binary", `@${path}`])
    setMe(yo)
    remember([yo])
  } catch (e) {
    say(explain(e))
  }
}

export async function block(uid: string, on: boolean) {
  try {
    const { bloqueados } = await call("POST", "/bloqueos", json({ uid, bloquear: on }))
    setBlocked(bloqueados)
    connect()
  } catch (e) {
    say(explain(e))
  }
}

export async function report(n: number) {
  try {
    await call("POST", "/denuncias", json({ n }))
    say(tx("Denuncia enviada"))
  } catch (e) {
    say(explain(e))
  }
}

// ── Avatares y miniaturas ────────────────────────────────────────────────
const fetching = new Set<string>()

function fetchImage(route: string, file: string) {
  if (fetching.has(file)) return
  fetching.add(file)
  GLib.mkdir_with_parents(CACHE, 0o700)
  execAsync([
    "curl", "-sSf", "--max-time", "20", "--max-filesize", "1048576",
    "-H", `@${HEADER}`, "-o", `${file}.parcial`, serverUrl() + route,
  ])
    .then(() => {
      GLib.rename(`${file}.parcial`, file)
      fetching.delete(file)
      setImagesTick(imagesTick.get() + 1)
    })
    .catch(() => {})
}

// Sin foto, un dibujo propio de cada persona: rejilla simétrica a partir de su identificador.
function identicon(uid: string): string {
  const file = `${CACHE}/id2-${uid}.svg`
  if (!GLib.file_test(file, GLib.FileTest.EXISTS)) {
    const bits = [...uid].map((c) => parseInt(c, 16) || 0)
    const hue = (bits[0] * 256 + bits[1] * 16 + bits[2]) % 360
    let cells = ""
    for (let x = 0; x < 3; x++)
      for (let y = 0; y < 5; y++)
        if (bits[(x * 5 + y + 1) % 16] > 7)
          for (const col of x === 2 ? [2] : [x, 4 - x])
            cells += `<rect x="${24 + col * 16}" y="${24 + y * 16}" width="16" height="16"/>`
    GLib.mkdir_with_parents(CACHE, 0o700)
    GLib.file_set_contents(
      file,
      `<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128">` +
        `<rect width="128" height="128" fill="#101014"/><g fill="hsl(${hue},70%,62%)">${cells}</g></svg>`,
    )
  }
  return file
}

/** La misma foto en el chat y en el sistema (~/.face: bloqueo e inicio de sesión). */
const FACE = `${HOME}/.face`
function syncFace(self: Profile | undefined) {
  if (!self) return
  const hasFace = GLib.file_test(FACE, GLib.FileTest.EXISTS)
  if (!hasFace && self.avatar) {
    // Solo la tiene el chat: se descarga y se copia.
    const file = `${CACHE}/av-${self.uid}-${self.avatar}.png`
    const copy = () => {
      try {
        Gio.File.new_for_path(file).copy(Gio.File.new_for_path(FACE), Gio.FileCopyFlags.OVERWRITE, null, null)
      } catch {}
    }
    if (GLib.file_test(file, GLib.FileTest.EXISTS)) copy()
    else {
      fetchImage(`/avatar/${self.uid}`, file)
      GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 5, () => {
        if (GLib.file_test(file, GLib.FileTest.EXISTS)) copy()
        return GLib.SOURCE_REMOVE
      })
    }
  } else if (hasFace && !self.avatar) {
    // Solo la tiene el sistema: se sube al chat.
    void setAvatar(FACE)
  }
}

export function avatarFile(p: Profile | undefined, uid: string): string {
  if (p?.avatar) {
    const file = `${CACHE}/av-${uid}-${p.avatar}.png`
    if (GLib.file_test(file, GLib.FileTest.EXISTS)) return file
    fetchImage(`/avatar/${uid}`, file)
  }
  return identicon(uid)
}

export function thumbnailFile(a: Attachment): string {
  const file = `${CACHE}/mini-${a.id}.png`
  if (GLib.file_test(file, GLib.FileTest.EXISTS)) return file
  fetchImage(`/miniaturas/${a.id}`, file)
  return ""
}

export function startCommunity() {
  let enabled = userSettings.get().community
  let profile = `${userSettings.get().nick}\n${userSettings.get().frase}`
  let profileTimer = 0
  userSettings.subscribe(() => {
    const s = userSettings.get()
    if (s.community !== enabled) {
      enabled = s.community
      if (!enabled) {
        setMessages([])
        setOnline([])
        setMe(null)
        setUnread({})
        setStatus("apagado")
        disconnect()
      } else connect()
    }
    const now = `${s.nick}\n${s.frase}`
    if (now === profile) return
    profile = now
    // Se manda cuando deja de escribirse.
    if (profileTimer) GLib.source_remove(profileTimer)
    profileTimer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 2, () => {
      profileTimer = 0
      void syncProfile()
      return GLib.SOURCE_REMOVE
    })
  })
  GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 5, () => {
    connect()
    return GLib.SOURCE_REMOVE
  })
  // Avisos planificados (mantenimiento…): una vez al empezar y luego cada hora.
  const refreshNotice = () => {
    if (userSettings.get().community) void readStatusFile()
    return GLib.SOURCE_CONTINUE
  }
  GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 20, () => {
    refreshNotice()
    return GLib.SOURCE_REMOVE
  })
  GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 3600, refreshNotice)
}
