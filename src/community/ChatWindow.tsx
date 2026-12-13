// Ventana del chat de la comunidad. Es una ventana normal (no una capa): así se
// puede mover, arrastrarle archivos encima y abrir el selector de archivos.
import GLib from "gi://GLib"
import Gio from "gi://Gio"
import Pango from "gi://Pango"
import app from "ags/gtk4/app"
import { Gdk, Gtk } from "ags/gtk4"
import { Accessor, For, With, createComputed, createRoot, createState } from "ags"
import { tx } from "../i18n"
import { updateSettings, userSettings } from "../services/settings"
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
const [selected, setSelected] = createState<string | null>(null)
const conversation = viewing((v) => v ?? "")

export const nameOf = (uid: string) => {
  const p = people.get()[uid]
  return `${p?.apodo ?? "anon"}#${uid.slice(0, 4)}`
}
const displayName = (uid: string) => people((all) => `${all[uid]?.apodo ?? "anon"}#${uid.slice(0, 4)}`)

export function Avatar({ uid, size }: { uid: string; size: number }) {
  return (
    <image
      cssClasses={["avatar"]}
      overflow={Gtk.Overflow.HIDDEN}
      valign={Gtk.Align.START}
      halign={Gtk.Align.CENTER}
      pixelSize={size}
      file={createComputed([people, imagesTick], (all) => avatarFile(all[uid], uid))}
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

function FileCard({ m }: { m: Message }) {
  const file = m.file!
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={6} cssClasses={["chat-file"]} halign={Gtk.Align.START}>
      {file.image && !m.to ? (
        <Gtk.Picture
          widthRequest={260}
          heightRequest={170}
          canShrink
          contentFit={Gtk.ContentFit.CONTAIN}
          halign={Gtk.Align.START}
          file={imagesTick(() => {
            const path = thumbnailFile(file)
            return path ? Gio.File.new_for_path(path) : (null as unknown as Gio.File)
          })}
        />
      ) : (
        <box />
      )}
      <box spacing={10}>
        <label xalign={0} ellipsize={Pango.EllipsizeMode.MIDDLE} maxWidthChars={34} label={file.name} />
        <label cssClasses={["chat-time"]} label={size(file.size)} />
        <button cssClasses={["set-btn"]} onClicked={() => void download(m)}>
          <label label={tx("Descargar")} />
        </button>
      </box>
      {isProgram(file.name) ? (
        <label
          cssClasses={["chat-problem"]}
          xalign={0}
          wrap
          maxWidthChars={40}
          label={tx("Programa o script: ábrelo solo si confías en quien lo envía.")}
        />
      ) : (
        <box />
      )}
    </box>
  )
}

function Row({ m }: { m: Message }) {
  const mine = m.from === me.get()?.uid
  return (
    <box spacing={10} cssClasses={["chat-row"]}>
      <button cssClasses={["chat-plain"]} valign={Gtk.Align.START} onClicked={() => setSelected(m.from)}>
        <Avatar uid={m.from} size={32} />
      </button>
      <box orientation={Gtk.Orientation.VERTICAL} spacing={3} hexpand>
        <box spacing={8}>
          <label cssClasses={mine ? ["chat-who", "mine"] : ["chat-who"]} label={displayName(m.from)} />
          <label cssClasses={["chat-time"]} label={GLib.DateTime.new_from_unix_local(m.t)?.format("%d/%m %H:%M") ?? ""} />
          <box hexpand />
          {!mine && !m.to ? (
            <button cssClasses={["chat-plain", "chat-flag"]} tooltipText={tx("Denunciar")} onClicked={() => void report(m.n)}>
              <label label="⚑" />
            </button>
          ) : (
            <box />
          )}
        </box>
        {m.text ? (
          <label
            cssClasses={["chat-text"]}
            xalign={0}
            selectable
            wrap
            wrapMode={Pango.WrapMode.WORD_CHAR}
            label={m.text}
          />
        ) : (
          <box />
        )}
        {m.file ? <FileCard m={m} /> : <box />}
      </box>
    </box>
  )
}

function Channel({ uid }: { uid: string }) {
  return (
    <button
      cssClasses={conversation((c) => (c === uid ? ["chat-channel", "active"] : ["chat-channel"]))}
      onClicked={() => openConversation(uid)}
    >
      <box spacing={8}>
        {uid ? <Avatar uid={uid} size={22} /> : <label cssClasses={["chat-who"]} label="#" />}
        <label
          xalign={0}
          hexpand
          ellipsize={Pango.EllipsizeMode.END}
          label={uid ? displayName(uid) : "general"}
        />
        <label
          cssClasses={["chat-badge"]}
          visible={unread((u) => !!u[uid])}
          label={unread((u) => String(u[uid] ?? ""))}
        />
      </box>
    </button>
  )
}

function ProfileCard({ uid }: { uid: string }) {
  const mine = uid === me.get()?.uid
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={10}>
      <button cssClasses={["chat-plain"]} halign={Gtk.Align.END} onClicked={() => setSelected(null)}>
        <label label="✕" />
      </button>
      <Avatar uid={uid} size={96} />
      <label cssClasses={["chat-who"]} label={displayName(uid)} />
      {mine ? (
        <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
          <entry
            cssClasses={["set-entry"]}
            maxLength={16}
            placeholderText={tx("Tu apodo")}
            $={(e: Gtk.Entry) => {
              e.set_text(userSettings.get().nick)
              e.connect("notify::text", () => updateSettings({ nick: e.text }))
            }}
          />
          <entry
            cssClasses={["set-entry"]}
            maxLength={80}
            placeholderText={tx("Tu frase")}
            $={(e: Gtk.Entry) => {
              e.set_text(userSettings.get().frase)
              e.connect("notify::text", () => updateSettings({ frase: e.text }))
            }}
          />
          <button
            cssClasses={["set-btn"]}
            onClicked={() => chooseFile(tx("Cambiar foto"), (p) => void setAvatar(p))}
          >
            <label label={tx("Cambiar foto")} />
          </button>
        </box>
      ) : (
        <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
          <label
            cssClasses={["chat-time"]}
            wrap
            maxWidthChars={22}
            justify={Gtk.Justification.CENTER}
            label={people((all) => all[uid]?.frase ?? "")}
          />
          <label
            cssClasses={["chat-time"]}
            visible={people((all) => !!all[uid]?.publica)}
            label={people((all) => tx("Clave: {0}", all[uid]?.publica.slice(-8) ?? ""))}
          />
          <button
            cssClasses={["set-btn", "primary"]}
            sensitive={hasAge()}
            onClicked={() => openConversation(uid)}
          >
            <label label={tx("Mensaje")} />
          </button>
          <button cssClasses={["set-btn"]} onClicked={() => void block(uid, !blocked.get().includes(uid))}>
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
    self ? all.filter((m) => conversationOf(m, self.uid) === conv) : [],
  )
  const directs = createComputed([messages, conversation, me], (all, conv, self) => {
    if (!self) return [] as string[]
    const ids = new Set(all.filter((m) => m.to).map((m) => conversationOf(m, self.uid)))
    if (conv) ids.add(conv)
    return [...ids]
  })

  const send = async () => {
    if (await sendText(conversation.get(), draft.get())) entry?.set_text("")
  }

  return (
    <Gtk.Window
      title="MacDots Chat"
      defaultWidth={940}
      defaultHeight={640}
      hideOnClose
      cssClasses={["chat-window"]}
      $={(win: Gtk.Window) => {
        chatWin = win
        app.add_window(win)
        win.connect("close-request", () => {
          openConversation(null)
          return false
        })
        const keys = new Gtk.EventControllerKey()
        keys.connect("key-pressed", (_c, key) => {
          if (key !== Gdk.KEY_Escape) return false
          win.close()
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
      <box>
        <box orientation={Gtk.Orientation.VERTICAL} spacing={6} cssClasses={["chat-side"]} widthRequest={220}>
          <box>
            <With value={me}>
              {(self) =>
                self && (
                  <button cssClasses={["chat-channel"]} hexpand onClicked={() => setSelected(self.uid)}>
                    <box spacing={10}>
                      <Avatar uid={self.uid} size={36} />
                      <label cssClasses={["chat-who", "mine"]} ellipsize={Pango.EllipsizeMode.END} label={displayName(self.uid)} />
                    </box>
                  </button>
                )
              }
            </With>
          </box>
          <Channel uid="" />
          <label cssClasses={["settings-section-lbl"]} xalign={0} label={tx("Mensajes directos")} />
          <Gtk.ScrolledWindow vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER}>
            <box orientation={Gtk.Orientation.VERTICAL} spacing={2}>
              <For each={directs}>{(uid: string) => <Channel uid={uid} />}</For>
            </box>
          </Gtk.ScrolledWindow>
        </box>

        <box orientation={Gtk.Orientation.VERTICAL} spacing={8} cssClasses={["chat-main"]} hexpand>
          <box spacing={10}>
            <label
              cssClasses={["chat-title"]}
              xalign={0}
              label={createComputed([conversation, people], (c) => (c ? nameOf(c) : "# general"))}
            />
            <label
              cssClasses={["chat-time"]}
              visible={conversation((c) => c !== "")}
              label={tx("Cifrado de extremo a extremo")}
            />
            <label
              cssClasses={["chat-time"]}
              hexpand
              xalign={1}
              ellipsize={Pango.EllipsizeMode.END}
              label={status(statusText)}
            />
          </box>

          <Gtk.ScrolledWindow
            cssClasses={["chat-box"]}
            vexpand
            hscrollbarPolicy={Gtk.PolicyType.NEVER}
            $={(sw: Gtk.ScrolledWindow) => {
              const adj = sw.get_vadjustment()
              adj.connect("notify::upper", () => adj.set_value(adj.get_upper() - adj.get_page_size()))
            }}
          >
            <box orientation={Gtk.Orientation.VERTICAL} spacing={10}>
              <label
                cssClasses={["chat-time"]}
                visible={shown((m) => m.length === 0)}
                label={tx("Aún no hay mensajes")}
              />
              <For each={shown} id={(m) => m.n}>
                {(m: Message) => <Row m={m} />}
              </For>
            </box>
          </Gtk.ScrolledWindow>

          <label
            cssClasses={["chat-problem"]}
            xalign={0}
            wrap
            visible={notice((n) => n !== "")}
            label={notice}
          />
          <box spacing={8} sensitive={status((s) => s === "conectado")}>
            <button
              cssClasses={["set-btn"]}
              tooltipText={tx("Adjuntar archivo")}
              onClicked={() => chooseFile(tx("Adjuntar archivo"), (p) => void sendFile(conversation.get(), p))}
            >
              <label label="＋" />
            </button>
            <entry
              cssClasses={["set-entry"]}
              hexpand
              maxLength={500}
              placeholderText={tx("Escribe un mensaje…")}
              onActivate={() => void send()}
              $={(e: Gtk.Entry) => {
                entry = e
                e.connect("notify::text", () => setDraft(e.text))
              }}
            />
            <button cssClasses={["set-btn"]} onClicked={() => void send()}>
              <label label={tx("Enviar")} />
            </button>
          </box>
        </box>

        <box orientation={Gtk.Orientation.VERTICAL} spacing={8} cssClasses={["chat-side"]} widthRequest={210}>
          <box visible={selected((s) => s !== null)} halign={Gtk.Align.FILL}>
            <With value={selected}>{(uid) => uid && <ProfileCard uid={uid} />}</With>
          </box>
          <box orientation={Gtk.Orientation.VERTICAL} spacing={6} visible={selected((s) => s === null)}>
            <label
              cssClasses={["settings-section-lbl"]}
              xalign={0}
              label={online((o) => tx("En línea — {0}", o.length))}
            />
            <Gtk.ScrolledWindow vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER} heightRequest={480}>
              <box orientation={Gtk.Orientation.VERTICAL} spacing={2} valign={Gtk.Align.START}>
                <For each={online}>
                  {(uid: string) => (
                    <button cssClasses={["chat-channel"]} onClicked={() => setSelected(uid)}>
                      <box spacing={8}>
                        <Avatar uid={uid} size={24} />
                        <label xalign={0} ellipsize={Pango.EllipsizeMode.END} label={displayName(uid)} />
                      </box>
                    </button>
                  )}
                </For>
              </box>
            </Gtk.ScrolledWindow>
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
