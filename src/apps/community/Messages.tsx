// La conversación abierta: mensajes agrupados y la línea para escribir.
import GLib from "gi://GLib"
import Gio from "gi://Gio"
import Pango from "gi://Pango"
import { Gdk, Gtk } from "ags/gtk4"
import { For, createComputed, createState } from "ags"
import { tx } from "../../i18n"
import { updateSettings } from "../../services/settings"
import { ICONS_DIR } from "../../services/state"
import {
  canEdit,
  conversationOf,
  download,
  editMessage,
  imagesTick,
  isProgram,
  me,
  messages,
  MAX_TEXT,
  newWait,
  notice,
  openAttachment,
  people,
  pingTyping,
  report,
  say,
  sendFile,
  sendText,
  status,
  thumbnailFile,
  typing,
  whoTypes,
} from "../../services/community"
import type { Message } from "../../services/community"
import { Avatar, chooseFile, contextMenu, conversation, copyText, displayName, editing, onDoubleClick, setEditing, setPanel, size, stamp, statusText, tone } from "./common"
import type { MenuItem } from "./common"

function dayName(t: number): string {
  const day = stamp(t, "%F")
  const now = GLib.DateTime.new_now_local()
  if (day === now.format("%F")) return tx("Hoy")
  if (day === now.add_days(-1)?.format("%F")) return tx("Ayer")
  return stamp(t, "%e %B").trim()
}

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

/** Lo que se puede hacer con un mensaje al pulsar el botón derecho encima. */
function menuFor(m: Message, mine: boolean): MenuItem[] {
  const items: MenuItem[] = []
  if (canEdit(m, me.get()?.uid)) items.push({ label: tx("Editar"), icon: "document-edit-symbolic", run: () => setEditing(m) })
  if (m.text) items.push({ label: tx("Copiar texto"), icon: "edit-copy-symbolic", run: () => copyText(m.text) })
  if (m.file) {
    if (m.file.image && !m.to) items.push({ label: tx("Abrir"), icon: "document-open-symbolic", run: () => void openAttachment(m) })
    items.push({ label: tx("Descargar"), icon: "folder-download-symbolic", run: () => void download(m) })
  }
  if (!mine && !m.to) items.push({ label: tx("Denunciar"), icon: "dialog-warning-symbolic", danger: true, run: () => void report(m.n) })
  return items
}

function FileCard({ m }: { m: Message }) {
  const file = m.file!
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
      {file.image && !m.to ? (
        // El tamaño lo marca la caja de debajo: si no, GTK reserva el alto
        // natural de la imagen y deja un hueco al final de la burbuja.
        <Gtk.Overlay
          halign={Gtk.Align.START}
          cssClasses={["tg-photo-wrap"]}
          overflow={Gtk.Overflow.HIDDEN}
          tooltipText={tx("Doble clic para abrir")}
          $={(w: Gtk.Widget) => onDoubleClick(w, () => void openAttachment(m))}
        >
          <box widthRequest={320} heightRequest={200} />
          <Gtk.Picture
            $type="overlay"
            canShrink
            contentFit={Gtk.ContentFit.COVER}
            cssClasses={["tg-photo"]}
            overflow={Gtk.Overflow.HIDDEN}
            file={imagesTick(() => {
              const path = thumbnailFile(file)
              return path ? Gio.File.new_for_path(path) : (null as unknown as Gio.File)
            })}
          />
        </Gtk.Overlay>
      ) : (
        <box visible={false} />
      )}
      <box spacing={10} cssClasses={["tg-file"]} $={(w: Gtk.Widget) => onDoubleClick(w, () => void openAttachment(m))}>
        <image cssClasses={["tg-file-icon"]} iconName="text-x-generic-symbolic" valign={Gtk.Align.CENTER} />
        <box orientation={Gtk.Orientation.VERTICAL} valign={Gtk.Align.CENTER} hexpand>
          <label cssClasses={["tg-file-name"]} xalign={0} ellipsize={Pango.EllipsizeMode.MIDDLE} maxWidthChars={28} label={file.name} />
          <label cssClasses={["tg-meta"]} xalign={0} label={m.text ? size(file.size) : `${size(file.size)} · ${stamp(m.t, "%H:%M")}`} />
        </box>
        <button cssClasses={["tg-icon"]} valign={Gtk.Align.CENTER} tooltipText={tx("Descargar")} onClicked={() => void download(m)}>
          <image iconName="folder-download-symbolic" />
        </button>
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
  // Los botones de al lado solo reciben clics con el ratón encima: invisibles no deben poder pulsarse.
  const hovers: Gtk.Widget[] = []
  const hoverTarget = (w: Gtk.Widget) => {
    w.set_can_target(false)
    hovers.push(w)
  }
  return (
    <box
      orientation={Gtk.Orientation.VERTICAL}
      $={(row: Gtk.Widget) => {
        const motion = new Gtk.EventControllerMotion()
        motion.connect("enter", () => hovers.forEach((h) => h.set_can_target(true)))
        motion.connect("leave", () => hovers.forEach((h) => h.set_can_target(false)))
        row.add_controller(motion)
      }}
    >
      {day ? (
        <box spacing={12} cssClasses={["tg-day"]}>
          <box cssClasses={["tg-rule"]} hexpand valign={Gtk.Align.CENTER} />
          <label label={day} />
          <box cssClasses={["tg-rule"]} hexpand valign={Gtk.Align.CENTER} />
        </box>
      ) : (
        <box visible={false} />
      )}
      <box spacing={8} halign={mine ? Gtk.Align.END : Gtk.Align.START} cssClasses={first ? ["tg-row", "first"] : ["tg-row"]}>
        {mine ? (
          m.text ? (
            // Al pasar el ratón por tu mensaje: editar y copiar, sin buscar en menús.
            <box spacing={2} valign={Gtk.Align.CENTER} cssClasses={["tg-hover"]} $={hoverTarget}>
              {canEdit(m, me.get()?.uid) ? (
                <button cssClasses={["tg-plain", "tg-hbtn"]} tooltipText={tx("Editar")} onClicked={() => setEditing(m)}>
                  <image iconName="document-edit-symbolic" />
                </button>
              ) : (
                <box visible={false} />
              )}
              <button cssClasses={["tg-plain", "tg-hbtn"]} tooltipText={tx("Copiar texto")} onClicked={() => copyText(m.text)}>
                <image iconName="edit-copy-symbolic" />
              </button>
            </box>
          ) : (
            <box visible={false} />
          )
        ) : first ? (
          <button cssClasses={["tg-plain"]} valign={Gtk.Align.START} onClicked={() => setPanel(m.from)}>
            <Avatar uid={m.from} size={32} />
          </button>
        ) : (
          <box widthRequest={32} />
        )}
        <box
          orientation={Gtk.Orientation.VERTICAL}
          spacing={4}
          cssClasses={mine ? ["tg-bubble", "mine"] : ["tg-bubble"]}
          $={(w: Gtk.Widget) => contextMenu(w, () => menuFor(m, mine))}
        >
          {named ? (
            <label cssClasses={["tg-author", tone(m.from)]} xalign={0} label={displayName(m.from)} />
          ) : (
            <box visible={false} />
          )}
          {m.file ? <FileCard m={m} /> : <box visible={false} />}
          {/* La hora va al lado del texto, no en una línea aparte. Sin texto, la
              lleva la ficha del archivo. */}
          {m.text ? (
            <box spacing={12}>
              <label
                cssClasses={["tg-text"]}
                xalign={0}
                hexpand
                selectable
                wrap
                wrapMode={Pango.WrapMode.WORD_CHAR}
                maxWidthChars={56}
                label={m.text}
              />
              <label cssClasses={["tg-time"]} valign={Gtk.Align.END} label={m.edited ? `${tx("editado")} · ${stamp(m.t, "%H:%M")}` : stamp(m.t, "%H:%M")} />
            </box>
          ) : (
            <box visible={false} />
          )}
        </box>
        {/* Copiar y denunciar: aparecen al pasar por encima. */}
        {!mine ? (
          <box spacing={2} valign={Gtk.Align.CENTER} cssClasses={["tg-hover"]} $={hoverTarget}>
            {m.text ? (
              <button cssClasses={["tg-plain", "tg-hbtn"]} tooltipText={tx("Copiar texto")} onClicked={() => copyText(m.text)}>
                <image iconName="edit-copy-symbolic" />
              </button>
            ) : (
              <box visible={false} />
            )}
            {!m.to ? (
              <button cssClasses={["tg-plain", "tg-hbtn", "tg-flag"]} tooltipText={tx("Denunciar")} onClicked={() => void report(m.n)}>
                <image iconName="dialog-warning-symbolic" />
              </button>
            ) : (
              <box visible={false} />
            )}
          </box>
        ) : (
          <box visible={false} />
        )}
      </box>
    </box>
  )
}

// Si estás leyendo mensajes antiguos, uno nuevo no te arrastra al final: sale un botón para bajar.
const [away, setAway] = createState(false)
let stickToBottom = true
let scrollToBottom: () => void = () => {}
/** Al enviar tú, siempre se baja. */
export function followBottom() {
  stickToBottom = true
  scrollToBottom()
}

export function MessageList() {
  const shown = createComputed([messages, conversation, me], (all, conv, self) =>
    group(self ? all.filter((m) => conversationOf(m, self.uid) === conv) : []),
  )
  return (
    <Gtk.Overlay vexpand>
      <Gtk.ScrolledWindow
        cssClasses={["tg-wall"]}
        hscrollbarPolicy={Gtk.PolicyType.NEVER}
        $={(sw: Gtk.ScrolledWindow) => {
          const adj = sw.get_vadjustment()
          // En reposo: al cambiar, GTK todavía está repartiendo el espacio.
          const bottom = () => {
            adj.set_value(adj.get_upper() - adj.get_page_size())
            return GLib.SOURCE_REMOVE
          }
          scrollToBottom = () => void GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, bottom)
          const gap = () => adj.get_upper() - adj.get_page_size() - adj.get_value()
          adj.connect("value-changed", () => {
            stickToBottom = gap() < 80
            setAway(gap() > 160)
          })
          // Pegado al final, también al cambiar el tamaño de la ventana.
          adj.connect("changed", () => {
            if (stickToBottom) scrollToBottom()
          })
          // Otra conversación: se empieza por lo último.
          conversation.subscribe(() => followBottom())
        }}
      >
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-messages"]} valign={Gtk.Align.END}>
          {/* La clave incluye «editado»: si no, GTK reutiliza la fila vieja y el cambio no se ve. */}
          <For each={shown} id={(i: Item) => `${i.m.n}:${i.m.edited}:${i.first}:${i.day}`}>
            {(item: Item) => <Row item={item} />}
          </For>
        </box>
      </Gtk.ScrolledWindow>
      <button
        $type="overlay"
        halign={Gtk.Align.END}
        valign={Gtk.Align.END}
        cssClasses={["tg-jump"]}
        visible={away}
        tooltipText={tx("Ir al último mensaje")}
        onClicked={() => followBottom()}
      >
        <image iconName="go-down-symbolic" />
      </button>
      <box
        $type="overlay"
        orientation={Gtk.Orientation.VERTICAL}
        spacing={10}
        halign={Gtk.Align.CENTER}
        valign={Gtk.Align.CENTER}
        cssClasses={["tg-empty"]}
        visible={createComputed([shown, status], (m, s) => m.length === 0 || s === "apagado")}
      >
        <image iconName="chat-message-new-symbolic" pixelSize={32} />
        <label label={status((s) => (s === "conectado" ? tx("Aún no hay mensajes") : statusText(s)))} />
        <box orientation={Gtk.Orientation.VERTICAL} spacing={10} visible={status((s) => s === "apagado")}>
          <label wrap maxWidthChars={42} label={tx("Apagado no se envía nada. Encendido, se envían tu apodo, tu foto y lo que escribas.")} />
          <label wrap maxWidthChars={42} label={tx("Al activarlo aceptas las normas: nada ilegal, sin acoso ni spam. Las denuncias borran mensajes y se puede vetar.")} />
          <button cssClasses={["tg-action", "primary"]} onClicked={() => updateSettings({ community: true })}>
            <label label={tx("Activar la comunidad")} />
          </button>
        </box>
      </box>
    </Gtk.Overlay>
  )
}

function TypingBar() {
  const who = createComputed([typing, conversation, me], (all, conv, self) => whoTypes(all, conv, self?.uid ?? ""))
  const nick = (uid: string) => people.get()[uid]?.apodo ?? "anon"
  const text = createComputed([who, people], (list) => {
    if (list.length === 0) return ""
    if (list.length === 1) return tx("{0} está escribiendo", nick(list[0]))
    if (list.length === 2) return tx("{0} y {1} están escribiendo", nick(list[0]), nick(list[1]))
    return tx("Varias personas están escribiendo")
  })
  return (
    <box spacing={8} cssClasses={["tg-typing"]} visible={who((l) => l.length > 0)}>
      <box spacing={3} valign={Gtk.Align.CENTER}>
        <box cssClasses={["tg-dotp", "d1"]} />
        <box cssClasses={["tg-dotp", "d2"]} />
        <box cssClasses={["tg-dotp", "d3"]} />
      </box>
      <label cssClasses={["tg-sub"]} xalign={0} ellipsize={Pango.EllipsizeMode.END} label={text} />
    </box>
  )
}

let composerEntry: Gtk.Entry | null = null
/** Lleva el cursor al cuadro de mensaje (al abrir el chat o cambiar de conversación). */
export function focusComposer() {
  composerEntry?.grab_focus()
}

export function Composer() {
  let entry: Gtk.Entry | null = null
  const [draft, setDraft] = createState("")
  const left = draft((d) => MAX_TEXT - d.length)
  const send = async () => {
    const target = editing.get()
    if (target) {
      const body = draft.get().trim()
      if (!body) return
      // El plazo pudo vencer mientras escribías.
      if (!canEdit(target, me.get()?.uid)) {
        setEditing(null)
        say(tx("Ya no se puede editar: pasaron más de 2 horas"))
        return
      }
      // Sin cambios no se gasta una edición.
      if (body === target.text || (await editMessage(target, body))) setEditing(null)
      return
    }
    if (await sendText(conversation.get(), draft.get())) {
      entry?.set_text("")
      followBottom()
    }
  }
  // Al empezar a editar, el cuadro se llena con el texto; al terminar o cancelar, se vacía.
  let wasEditing = false
  editing.subscribe(() => {
    const m = editing.get()
    if (m) {
      entry?.set_text(m.text)
      entry?.grab_focus()
      entry?.set_position(-1)
    } else if (wasEditing) entry?.set_text("")
    wasEditing = !!m
  })
  // Cambiar de conversación cancela la edición.
  conversation.subscribe(() => {
    setEditing(null)
    entry?.grab_focus()
  })
  return (
    <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-composer"]} spacing={6}>
      <TypingBar />
      <label
        cssClasses={["chat-problem"]}
        xalign={0}
        wrap
        visible={newWait((s) => s > 0)}
        label={newWait((s) => tx("Cuenta nueva: archivos y directos en {0} s", s))}
      />
      <label cssClasses={["chat-problem"]} xalign={0} wrap visible={notice((n) => n !== "")} label={notice} />
      <box spacing={8} cssClasses={["tg-editing"]} visible={editing((m) => m !== null)}>
        <image iconName="document-edit-symbolic" />
        <box orientation={Gtk.Orientation.VERTICAL} hexpand>
          <label cssClasses={["tg-editing-title"]} xalign={0} label={tx("Editando mensaje")} />
          <label cssClasses={["tg-sub"]} xalign={0} ellipsize={Pango.EllipsizeMode.END} label={editing((m) => m?.text ?? "")} />
        </box>
        <label cssClasses={["tg-meta"]} valign={Gtk.Align.CENTER} label={tx("Enter para guardar · Esc para cancelar")} />
        <button cssClasses={["tg-icon"]} valign={Gtk.Align.CENTER} tooltipText={`${tx("Cancelar la edición")} (Esc)`} onClicked={() => setEditing(null)}>
          <image iconName="window-close-symbolic" />
        </button>
      </box>
      <box spacing={4} cssClasses={["tg-inputbar"]} sensitive={status((s) => s === "conectado")}>
        <button
          cssClasses={["tg-icon"]}
          tooltipText={tx("Adjuntar archivo (o pega con Ctrl+V)")}
          onClicked={() => chooseFile(tx("Adjuntar archivo"), (p) => void sendFile(conversation.get(), p).then((ok) => ok && followBottom()))}
        >
          <image gicon={Gio.FileIcon.new(Gio.File.new_for_path(`${ICONS_DIR}/attach.svg`))} pixelSize={18} />
        </button>
        <entry
          cssClasses={["tg-input"]}
          hexpand
          maxLength={MAX_TEXT}
          placeholderText={editing((m) => (m ? tx("Edita tu mensaje…") : tx("Escribe un mensaje…")))}
          onActivate={() => void send()}
          $={(e: Gtk.Entry) => {
            entry = e
            composerEntry = e
            e.connect("notify::text", () => {
              setDraft(e.text)
              if (e.text && !editing.get()) pingTyping(conversation.get())
            })
            // Flecha arriba con el cuadro vacío: edita tu último mensaje, como en otros chats.
            const keys = new Gtk.EventControllerKey()
            keys.connect("key-pressed", (_c, key) => {
              if (key !== Gdk.KEY_Up || e.text || editing.get()) return false
              const self = me.get()?.uid
              const last = messages.get().filter((m) => canEdit(m, self) && conversationOf(m, self!) === conversation.get()).at(-1)
              if (!last) return false
              setEditing(last)
              return true
            })
            e.add_controller(keys)
          }}
        />
        <label cssClasses={["tg-count"]} visible={left((n) => n < 200)} label={left((n) => String(n))} />
        <button
          cssClasses={draft((d) => (d.trim() ? ["tg-send", "ready"] : ["tg-send"]))}
          tooltipText={editing((m) => (m ? tx("Guardar los cambios") : tx("Enviar")))}
          onClicked={() => void send()}
        >
          <box>
            <image gicon={Gio.FileIcon.new(Gio.File.new_for_path(`${ICONS_DIR}/send-symbolic.svg`))} visible={editing((m) => m === null)} />
            <image iconName="object-select-symbolic" visible={editing((m) => m !== null)} />
          </box>
        </button>
      </box>
    </box>
  )
}
