// Ventana del chat de la comunidad. Es una ventana normal (no una capa): así se
// puede mover, poner a pantalla completa y arrastrarle archivos encima.
import GLib from "gi://GLib"
import Gio from "gi://Gio"
import Pango from "gi://Pango"
import app from "ags/gtk4/app"
import { Gdk, Gtk } from "ags/gtk4"
import { For, With, createComputed, createRoot, createState } from "ags"
import { tx } from "../i18n"
import { updateSettings, userSettings } from "../services/settings"
import { ICONS_DIR } from "../services/state"
import {
  avatarFile,
  block,
  blocked,
  conversationOf,
  download,
  hasAge,
  imagesTick,
  isProgram,
  me,
  messages,
  notice,
  online,
  openConversation,
  people,
  report,
  sendFile,
  sendText,
  setAvatar,
  status,
  thumbnailFile,
  unread,
  viewing,
} from "../services/community"
import type { Message } from "../services/community"

let chatWin: Gtk.Window | null = null
// Panel derecho: cerrado, los conectados ("") o el perfil de alguien.
const [panel, setPanel] = createState<string | null>(null)
const [full, setFull] = createState(false)
const [query, setQuery] = createState("")
const conversation = viewing((v) => v ?? "")

export const nameOf = (uid: string) => {
  const p = people.get()[uid]
  return `${p?.apodo ?? "anon"}#${uid.slice(0, 4)}`
}
const displayName = (uid: string) => people((all) => `${all[uid]?.apodo ?? "anon"}#${uid.slice(0, 4)}`)
// Un color fijo por persona, como en los grupos.
const tone = (uid: string) => `tone-${parseInt(uid.slice(0, 2), 16) % 7}`

function Avatar({ uid, size }: { uid: string; size: number }) {
  return (
    <image
      cssClasses={["avatar"]}
      overflow={Gtk.Overflow.HIDDEN}
      valign={Gtk.Align.CENTER}
      halign={Gtk.Align.CENTER}
      pixelSize={size}
      file={createComputed([people, imagesTick], (all) => avatarFile(all[uid], uid))}
    />
  )
}

function GeneralBadge({ size }: { size: number }) {
  return (
    <label
      cssClasses={["tg-hash"]}
      widthRequest={size}
      heightRequest={size}
      valign={Gtk.Align.CENTER}
      halign={Gtk.Align.CENTER}
      label="#"
    />
  )
}

function chooseFile(title: string, then: (path: string) => void) {
  const dialog = new Gtk.FileDialog({ title, modal: true })
  dialog.open(chatWin, null, (_d, res) => {
    try {
      const path = dialog.open_finish(res)?.get_path()
      if (path) then(path)
    } catch {
      // cancelado
    }
  })
}

const size = (b: number) =>
  b >= 1048576 ? `${(b / 1048576).toFixed(1)} MB` : `${Math.max(1, Math.round(b / 1024))} KB`
const stamp = (t: number, format: string) => GLib.DateTime.new_from_unix_local(t)?.format(format) ?? ""

function dayName(t: number): string {
  const day = stamp(t, "%F")
  const now = GLib.DateTime.new_now_local()
  if (day === now.format("%F")) return tx("Hoy")
  if (day === now.add_days(-1)?.format("%F")) return tx("Ayer")
  return stamp(t, "%e %B").trim()
}

// ── Mensajes ─────────────────────────────────────────────────────────────
interface Item {
  m: Message
  first: boolean // primero de un grupo de la misma persona
  day: string // separador de fecha, si empieza un día
}

function group(list: Message[]): Item[] {
  return list.map((m, i) => {
    const prev = list[i - 1]
    const day = !prev || stamp(prev.t, "%F") !== stamp(m.t, "%F") ? dayName(m.t) : ""
    return { m, day, first: !!day || prev?.from !== m.from || m.t - prev.t > 300 }
  })
}

function FileCard({ m }: { m: Message }) {
  const file = m.file!
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
      {file.image && !m.to ? (
        <Gtk.Picture
          widthRequest={300}
          heightRequest={190}
          canShrink
          contentFit={Gtk.ContentFit.COVER}
          cssClasses={["tg-photo"]}
          overflow={Gtk.Overflow.HIDDEN}
          file={imagesTick(() => {
            const path = thumbnailFile(file)
            return path ? Gio.File.new_for_path(path) : (null as unknown as Gio.File)
          })}
        />
      ) : (
        <box visible={false} />
      )}
      <box spacing={10}>
        <button cssClasses={["tg-get"]} valign={Gtk.Align.CENTER} tooltipText={tx("Descargar")} onClicked={() => void download(m)}>
          <image iconName="folder-download-symbolic" />
        </button>
        <box orientation={Gtk.Orientation.VERTICAL} valign={Gtk.Align.CENTER}>
          <label cssClasses={["tg-file-name"]} xalign={0} ellipsize={Pango.EllipsizeMode.MIDDLE} maxWidthChars={28} label={file.name} />
          <label cssClasses={["tg-meta"]} xalign={0} label={size(file.size)} />
        </box>
      </box>
      {isProgram(file.name) ? (
        <label
          cssClasses={["chat-problem"]}
          xalign={0}
          wrap
          maxWidthChars={34}
          label={tx("Programa o script: ábrelo solo si confías en quien lo envía.")}
        />
      ) : (
        <box visible={false} />
      )}
    </box>
  )
}

function Row({ item }: { item: Item }) {
  const { m, first, day } = item
  const mine = m.from === me.get()?.uid
  const named = first && !mine && !m.to
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
      {day ? <label cssClasses={["tg-day"]} halign={Gtk.Align.CENTER} label={day} /> : <box visible={false} />}
      <box spacing={8} halign={mine ? Gtk.Align.END : Gtk.Align.START} cssClasses={first ? ["tg-first"] : []}>
        {mine ? (
          <box visible={false} />
        ) : first ? (
          <button cssClasses={["tg-plain"]} valign={Gtk.Align.START} onClicked={() => setPanel(m.from)}>
            <Avatar uid={m.from} size={36} />
          </button>
        ) : (
          <box widthRequest={36} />
        )}
        <box orientation={Gtk.Orientation.VERTICAL} spacing={4} cssClasses={mine ? ["tg-bubble", "mine"] : ["tg-bubble"]}>
          {named ? (
            <label cssClasses={["tg-author", tone(m.from)]} xalign={0} label={displayName(m.from)} />
          ) : (
            <box visible={false} />
          )}
          {m.file ? <FileCard m={m} /> : <box visible={false} />}
          {m.text ? (
            <label
              cssClasses={["tg-text"]}
              xalign={0}
              selectable
              wrap
              wrapMode={Pango.WrapMode.WORD_CHAR}
              maxWidthChars={52}
              label={m.text}
            />
          ) : (
            <box visible={false} />
          )}
          <box spacing={6} halign={Gtk.Align.END}>
            {!mine && !m.to ? (
              <button cssClasses={["tg-plain", "tg-flag"]} tooltipText={tx("Denunciar")} onClicked={() => void report(m.n)}>
                <label label="⚑" />
              </button>
            ) : (
              <box visible={false} />
            )}
            <label cssClasses={["tg-meta"]} label={stamp(m.t, "%H:%M")} />
          </box>
        </box>
      </box>
    </box>
  )
}

// ── Lista de conversaciones ──────────────────────────────────────────────
function Conversation({ uid }: { uid: string }) {
  const last = createComputed([messages, me], (all, self) =>
    self ? [...all].reverse().find((m) => conversationOf(m, self.uid) === uid) : undefined,
  )
  return (
    <button
      cssClasses={conversation((c) => (c === uid ? ["tg-conv", "active"] : ["tg-conv"]))}
      onClicked={() => openConversation(uid)}
    >
      <box spacing={10}>
        {uid ? <Avatar uid={uid} size={46} /> : <GeneralBadge size={46} />}
        <box orientation={Gtk.Orientation.VERTICAL} spacing={3} hexpand valign={Gtk.Align.CENTER}>
          <box spacing={6}>
            <label
              cssClasses={["tg-name"]}
              xalign={0}
              hexpand
              ellipsize={Pango.EllipsizeMode.END}
              label={uid ? displayName(uid) : "general"}
            />
            <label cssClasses={["tg-meta"]} label={last((m) => (m ? stamp(m.t, "%H:%M") : ""))} />
          </box>
          <box spacing={6}>
            <label
              cssClasses={["tg-preview"]}
              xalign={0}
              hexpand
              ellipsize={Pango.EllipsizeMode.END}
              maxWidthChars={22}
              label={last((m) => {
                if (!m) return tx("Aún no hay mensajes")
                const body = m.text || m.file?.name || ""
                return uid ? body : `${people.get()[m.from]?.apodo ?? "anon"}: ${body}`
              })}
            />
            <label
              cssClasses={["chat-badge"]}
              valign={Gtk.Align.CENTER}
              visible={unread((u) => !!u[uid])}
              label={unread((u) => String(u[uid] ?? ""))}
            />
          </box>
        </box>
      </box>
    </button>
  )
}

function Person({ uid }: { uid: string }) {
  const isOnline = online((o) => o.includes(uid))
  return (
    <button
      cssClasses={["tg-conv"]}
      visible={createComputed([query, people], (q, all) => !q || (all[uid]?.apodo ?? "anon").toLowerCase().includes(q))}
      onClicked={() => setPanel(uid)}
    >
      <box spacing={10}>
        <Avatar uid={uid} size={34} />
        <box orientation={Gtk.Orientation.VERTICAL} valign={Gtk.Align.CENTER}>
          <label cssClasses={["tg-name"]} xalign={0} ellipsize={Pango.EllipsizeMode.END} maxWidthChars={18} label={displayName(uid)} />
          <label cssClasses={["tg-online"]} xalign={0} label={isOnline((on) => (on ? tx("en línea") : tx("desconectado")))} />
        </box>
      </box>
    </button>
  )
}

// ── Panel de información ─────────────────────────────────────────────────
function Members() {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
      <label cssClasses={["tg-section"]} xalign={0} label={online((o) => tx("En línea — {0}", o.length))} />
      <Gtk.ScrolledWindow vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER}>
        <box orientation={Gtk.Orientation.VERTICAL} spacing={2} valign={Gtk.Align.START}>
          <For each={online}>{(uid: string) => <Person uid={uid} />}</For>
        </box>
      </Gtk.ScrolledWindow>
    </box>
  )
}

function Profile({ uid }: { uid: string }) {
  const mine = uid === me.get()?.uid
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={12}>
      <Avatar uid={uid} size={110} />
      <label cssClasses={["tg-title"]} label={displayName(uid)} />
      <label cssClasses={["tg-online"]} label={online((o) => (o.includes(uid) ? tx("en línea") : tx("desconectado")))} />
      {mine ? (
        <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
          <entry
            cssClasses={["tg-field"]}
            maxLength={16}
            placeholderText={tx("Tu apodo")}
            $={(e: Gtk.Entry) => {
              e.set_text(userSettings.get().nick)
              e.connect("notify::text", () => updateSettings({ nick: e.text }))
            }}
          />
          <entry
            cssClasses={["tg-field"]}
            maxLength={80}
            placeholderText={tx("Tu frase")}
            $={(e: Gtk.Entry) => {
              e.set_text(userSettings.get().frase)
              e.connect("notify::text", () => updateSettings({ frase: e.text }))
            }}
          />
          <button cssClasses={["tg-action"]} onClicked={() => chooseFile(tx("Cambiar foto"), (p) => void setAvatar(p))}>
            <label label={tx("Cambiar foto")} />
          </button>
        </box>
      ) : (
        <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
          <label
            cssClasses={["tg-preview"]}
            wrap
            maxWidthChars={24}
            justify={Gtk.Justification.CENTER}
            label={people((all) => all[uid]?.frase ?? "")}
          />
          <label
            cssClasses={["tg-meta"]}
            visible={people((all) => !!all[uid]?.publica)}
            label={people((all) => tx("Clave: {0}", all[uid]?.publica.slice(-8) ?? ""))}
          />
          <button
            cssClasses={["tg-action", "primary"]}
            sensitive={hasAge()}
            onClicked={() => {
              openConversation(uid)
              setPanel(null)
            }}
          >
            <label label={tx("Mensaje")} />
          </button>
          <button cssClasses={["tg-action"]} onClicked={() => void block(uid, !blocked.get().includes(uid))}>
            <label label={blocked((b) => (b.includes(uid) ? tx("Desbloquear") : tx("Bloquear")))} />
          </button>
        </box>
      )}
    </box>
  )
}

function statusText(s: string) {
  if (s === "conectado") return tx("Conectado")
  if (s === "conectando") return tx("Conectando…")
  if (s === "apagado") return tx("Activa la comunidad en Ajustes para usar el chat")
  if (s === "sin-servidor") return tx("Todavía no hay servidor de comunidad configurado")
  if (s === "vetado") return tx("No puedes escribir en este chat")
  return tx("No hay conexión con el servidor")
}

function ChatWindow() {
  let entry: Gtk.Entry | null = null
  const [draft, setDraft] = createState("")
  const shown = createComputed([messages, conversation, me], (all, conv, self) =>
    group(self ? all.filter((m) => conversationOf(m, self.uid) === conv) : []),
  )
  // Primero el general; los directos, del más reciente al más antiguo.
  const chats = createComputed([messages, conversation, me, query, people], (all, conv, self, q, names) => {
    if (!self) return [""]
    const ids: string[] = []
    for (const m of [...all].reverse()) {
      const id = conversationOf(m, self.uid)
      if (id && !ids.includes(id)) ids.push(id)
    }
    if (conv && !ids.includes(conv)) ids.unshift(conv)
    return ["", ...ids].filter((id) => !q || (id ? (names[id]?.apodo ?? "anon") : "general").toLowerCase().includes(q))
  })
  // Gente conectada con la que aún no has hablado.
  const others = createComputed([online, chats, me], (on, ids, self) => on.filter((u) => u !== self?.uid && !ids.includes(u)))

  const send = async () => {
    if (await sendText(conversation.get(), draft.get())) entry?.set_text("")
  }
  const toggleFull = () => (chatWin?.fullscreened ? chatWin.unfullscreen() : chatWin?.fullscreen())

  return (
    <Gtk.Window
      title="MacDots Chat"
      defaultWidth={1040}
      defaultHeight={680}
      hideOnClose
      cssClasses={["chat-window"]}
      $={(win: Gtk.Window) => {
        chatWin = win
        app.add_window(win)
        win.connect("close-request", () => {
          openConversation(null)
          return false
        })
        win.connect("notify::fullscreened", () => setFull(win.fullscreened))
        const keys = new Gtk.EventControllerKey()
        keys.connect("key-pressed", (_c, key) => {
          if (key === Gdk.KEY_F11) toggleFull()
          else if (key !== Gdk.KEY_Escape) return false
          else if (win.fullscreened) win.unfullscreen()
          else if (panel.get() !== null) setPanel(null)
          else win.close()
          return true
        })
        win.add_controller(keys)
        const drop = Gtk.DropTarget.new(Gdk.FileList.$gtype, Gdk.DragAction.COPY)
        drop.connect("drop", (_t, value) => {
          for (const f of (value as unknown as Gdk.FileList).get_files() as Gio.File[]) {
            const path = f.get_path()
            if (path) void sendFile(conversation.get(), path)
          }
          return true
        })
        win.add_controller(drop)
      }}
    >
      <box cssClasses={["tg"]}>
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-side"]} widthRequest={300} hexpand={false}>
          <box spacing={8} cssClasses={["tg-bar"]}>
            <box>
              <With value={me}>
                {(self) =>
                  self && (
                    <button cssClasses={["tg-plain"]} tooltipText={displayName(self.uid)} onClicked={() => setPanel(self.uid)}>
                      <Avatar uid={self.uid} size={36} />
                    </button>
                  )
                }
              </With>
            </box>
            <entry
              cssClasses={["tg-search"]}
              hexpand
              placeholderText={tx("Buscar")}
              $={(e: Gtk.Entry) => e.connect("notify::text", () => setQuery(e.text.trim().toLowerCase()))}
            />
          </box>
          <button
            cssClasses={["tg-nick"]}
            visible={createComputed([userSettings, me], (s, self) => !!self && !s.nick.trim())}
            onClicked={() => setPanel(me.get()?.uid ?? null)}
          >
            <label label={tx("Elige tu apodo")} />
          </button>
          <Gtk.ScrolledWindow vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER}>
            <box orientation={Gtk.Orientation.VERTICAL} spacing={2} cssClasses={["tg-list"]} valign={Gtk.Align.START}>
              <box orientation={Gtk.Orientation.VERTICAL} spacing={2}>
                <For each={chats}>{(uid: string) => <Conversation uid={uid} />}</For>
              </box>
              <label
                cssClasses={["tg-section"]}
                xalign={0}
                visible={others((o) => o.length > 0)}
                label={others((o) => tx("En línea — {0}", o.length))}
              />
              <box orientation={Gtk.Orientation.VERTICAL} spacing={2}>
                <For each={others}>{(uid: string) => <Person uid={uid} />}</For>
              </box>
            </box>
          </Gtk.ScrolledWindow>
        </box>

        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-main"]} hexpand>
          <box spacing={12} cssClasses={["tg-bar"]}>
            <button cssClasses={["tg-plain"]} hexpand onClicked={() => setPanel(conversation.get())}>
              <box spacing={12} halign={Gtk.Align.START}>
                <box>
                  <With value={conversation}>{(c) => (c ? <Avatar uid={c} size={38} /> : <GeneralBadge size={38} />)}</With>
                </box>
                <box orientation={Gtk.Orientation.VERTICAL} valign={Gtk.Align.CENTER}>
                  <label
                    cssClasses={["tg-title"]}
                    xalign={0}
                    label={createComputed([conversation, people], (c) => (c ? nameOf(c) : "general"))}
                  />
                  <label
                    cssClasses={["tg-online"]}
                    xalign={0}
                    ellipsize={Pango.EllipsizeMode.END}
                    label={createComputed([status, conversation, online], (s, c, on) => {
                      if (s !== "conectado") return statusText(s)
                      if (!c) return tx("{0} en línea", on.length)
                      return `${on.includes(c) ? tx("en línea") : tx("desconectado")} · ${tx("Cifrado de extremo a extremo")}`
                    })}
                  />
                </box>
              </box>
            </button>
            <button
              cssClasses={["tg-icon"]}
              tooltipText={tx("Información")}
              onClicked={() => setPanel(panel.get() === null ? conversation.get() : null)}
            >
              <image iconName="help-about-symbolic" />
            </button>
            <button cssClasses={["tg-icon"]} tooltipText={`${tx("Pantalla completa")} (F11)`} onClicked={toggleFull}>
              <image iconName={full((f) => (f ? "view-restore-symbolic" : "view-fullscreen-symbolic"))} />
            </button>
          </box>

          <Gtk.Overlay vexpand>
            <Gtk.ScrolledWindow
              cssClasses={["tg-wall"]}
              hscrollbarPolicy={Gtk.PolicyType.NEVER}
              $={(sw: Gtk.ScrolledWindow) => {
                const adj = sw.get_vadjustment()
                // Siempre abajo, también al cambiar el tamaño de la ventana.
                // En reposo: al cambiar, GTK todavía está repartiendo el espacio.
                const bottom = () => {
                  adj.set_value(adj.get_upper() - adj.get_page_size())
                  return GLib.SOURCE_REMOVE
                }
                adj.connect("changed", () => GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, bottom))
              }}
            >
              <box orientation={Gtk.Orientation.VERTICAL} spacing={3} cssClasses={["tg-messages"]} valign={Gtk.Align.END}>
                <For each={shown} id={(i: Item) => `${i.m.n}:${i.first}:${i.day}`}>
                  {(item: Item) => <Row item={item} />}
                </For>
              </box>
            </Gtk.ScrolledWindow>
            <box
              $type="overlay"
              orientation={Gtk.Orientation.VERTICAL}
              spacing={10}
              halign={Gtk.Align.CENTER}
              valign={Gtk.Align.CENTER}
              cssClasses={["tg-empty"]}
              visible={createComputed([shown, status], (m, s) => m.length === 0 || s === "apagado")}
            >
              <label label={createComputed([status], (s) => (s === "conectado" ? tx("Aún no hay mensajes") : statusText(s)))} />
              <box orientation={Gtk.Orientation.VERTICAL} spacing={10} visible={status((s) => s === "apagado")}>
                <label wrap maxWidthChars={42} label={tx("Apagado no se envía nada. Encendido, se envían tu apodo, tu foto y lo que escribas.")} />
                <label wrap maxWidthChars={42} label={tx("Al activarlo aceptas las normas: nada ilegal, sin acoso ni spam. Las denuncias borran mensajes y se puede vetar.")} />
                <button cssClasses={["tg-action", "primary"]} onClicked={() => updateSettings({ community: true })}>
                  <label label={tx("Activar la comunidad")} />
                </button>
              </box>
            </box>
          </Gtk.Overlay>

          <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-composer"]} spacing={6}>
            <label cssClasses={["chat-problem"]} xalign={0} wrap visible={notice((n) => n !== "")} label={notice} />
            <box spacing={8} sensitive={status((s) => s === "conectado")}>
              <button
                cssClasses={["tg-icon"]}
                tooltipText={tx("Adjuntar archivo")}
                onClicked={() => chooseFile(tx("Adjuntar archivo"), (p) => void sendFile(conversation.get(), p))}
              >
                <image iconName="mail-attachment-symbolic" />
              </button>
              <entry
                cssClasses={["tg-input"]}
                hexpand
                maxLength={500}
                placeholderText={tx("Escribe un mensaje…")}
                onActivate={() => void send()}
                $={(e: Gtk.Entry) => {
                  entry = e
                  e.connect("notify::text", () => setDraft(e.text))
                }}
              />
              <button
                cssClasses={draft((d) => (d.trim() ? ["tg-send", "ready"] : ["tg-send"]))}
                tooltipText={tx("Enviar")}
                onClicked={() => void send()}
              >
                <image gicon={Gio.FileIcon.new(Gio.File.new_for_path(`${ICONS_DIR}/send-symbolic.svg`))} />
              </button>
            </box>
          </box>
        </box>

        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-info"]} widthRequest={270} visible={panel((p) => p !== null)}>
          <button cssClasses={["tg-icon"]} halign={Gtk.Align.END} tooltipText={tx("Cerrar")} onClicked={() => setPanel(null)}>
            <image iconName="window-close-symbolic" />
          </button>
          <box orientation={Gtk.Orientation.VERTICAL} vexpand>
            <With value={panel}>
              {(uid) => (uid === null ? <box visible={false} /> : uid ? <Profile uid={uid} /> : <Members />)}
            </With>
          </box>
        </box>
      </box>
    </Gtk.Window>
  )
}

// Se construye al abrirla por primera vez: quien no chatea no paga memoria.
export function openChat(conv?: string) {
  if (!chatWin) createRoot(() => ChatWindow())
  openConversation(conv ?? "")
  chatWin?.present()
}

export function toggleChat() {
  if (chatWin?.visible) chatWin.close()
  else openChat()
}

