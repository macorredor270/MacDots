// Aviso en el escritorio cuando alguien escribe, con botones para silenciar.
import GLib from "gi://GLib"
import Gio from "gi://Gio"
import { createState } from "ags"
import { tx } from "../../i18n"
import { ICONS_DIR } from "../../services/state"
import { conversationOf, me, onMessage, people, viewing } from "../../services/community"
import type { Message } from "../../services/community"
import { chatWindow } from "./common"

const DIR = `${GLib.get_home_dir()}/.local/state/macdots/comunidad`
const FILE = `${DIR}/silencio.json`
const NOTIFY = ["org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications"] as const

/** Todos los avisos del chat, además de cada conversación ("" = general). */
export const ALL = "*"

// Conversación → hasta cuándo callarla (segundos); 0 = hasta que se reactive.
type Mutes = Record<string, number>

function load(): Mutes {
  try {
    const [, bytes] = GLib.file_get_contents(FILE)
    const data = JSON.parse(new TextDecoder().decode(bytes))
    return data && typeof data === "object" ? data : {}
  } catch {
    return {}
  }
}

export const [mutes, setMutes] = createState<Mutes>(load())

const now = () => Math.floor(GLib.get_real_time() / 1_000_000)
export const isMuted = (all: Mutes, conv: string) => conv in all && (all[conv] === 0 || all[conv] > now())

export function setMuted(conv: string, until: number | null) {
  const next = { ...mutes.get() }
  if (until === null) delete next[conv]
  else next[conv] = until
  setMutes(next)
  GLib.mkdir_with_parents(DIR, 0o700)
  GLib.file_set_contents_full(FILE, new TextEncoder().encode(JSON.stringify(next)), GLib.FileSetContentsFlags.CONSISTENT, 0o600)
}

// Un solo aviso por conversación: el nuevo sustituye al anterior.
const shown = new Map<string, number>()
let bus: Gio.DBusConnection | null = null

function send(method: string, args: GLib.Variant, done?: (reply: GLib.Variant) => void) {
  bus?.call(NOTIFY[0], NOTIFY[1], NOTIFY[2], method, args, null, Gio.DBusCallFlags.NONE, 5000, null, (_b, res) => {
    try {
      const reply = bus!.call_finish(res)
      done?.(reply)
    } catch (e) {
      console.error("[typetest] aviso del chat:", String(e))
    }
  })
}

function close(conv: string) {
  const id = shown.get(conv)
  if (id === undefined) return
  shown.delete(conv)
  send("CloseNotification", new GLib.Variant("(u)", [id]))
}

function announce(m: Message, open: (conv: string) => void) {
  const self = me.get()?.uid
  if (!self || m.from === self) return
  const conv = conversationOf(m, self)
  if (isMuted(mutes.get(), ALL) || isMuted(mutes.get(), conv)) return
  // Si se está mirando esa conversación, no hace falta avisar.
  if (chatWindow()?.is_active && viewing.get() === conv) return
  const who = people.get()[m.from]?.apodo ?? "anon"
  // El texto es de otra persona: sin < > para que nada se lea como marcado.
  const body = (m.text || m.file?.name || "").replace(/</g, "‹").replace(/>/g, "›")
  const actions = [
    "default", tx("Abrir chat"),
    "abrir", tx("Abrir chat"),
    "hora", tx("Silenciar 1 h"),
    "siempre", tx("Silenciar"),
  ]
  send(
    "Notify",
    new GLib.Variant("(susssasa{sv}i)", [
      "MacDots Chat",
      shown.get(conv) ?? 0,
      `${ICONS_DIR}/chat.svg`,
      conv ? who : `${who} · general`,
      body,
      actions,
      {},
      -1,
    ]),
    (reply) => {
      const [id] = reply.deepUnpack() as [number]
      shown.set(conv, id)
      actionsFor.set(id, { conv, open })
    },
  )
}

const actionsFor = new Map<number, { conv: string; open: (conv: string) => void }>()

export function startChatNotifications(open: (conv: string) => void) {
  try {
    bus = Gio.bus_get_sync(Gio.BusType.SESSION, null)
  } catch {
    return
  }
  bus.signal_subscribe(null, NOTIFY[2], "ActionInvoked", NOTIFY[1], null, Gio.DBusSignalFlags.NONE, (_c, _s, _p, _i, _n, params) => {
    const [id, key] = params.deepUnpack() as [number, string]
    const target = actionsFor.get(id)
    if (!target) return
    if (key === "hora") setMuted(target.conv, now() + 3600)
    else if (key === "siempre") setMuted(target.conv, 0)
    else target.open(target.conv)
    actionsFor.delete(id)
    close(target.conv)
  })
  onMessage((m) => announce(m, open))
  // Al abrir una conversación, su aviso ya sobra.
  viewing.subscribe(() => {
    const conv = viewing.get()
    if (conv !== null) close(conv)
  })
}
