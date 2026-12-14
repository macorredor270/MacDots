// La conversación abierta: mensajes agrupados y la línea para escribir.
import GLib from "gi://GLib"
import Gio from "gi://Gio"
import Pango from "gi://Pango"
import { Gtk } from "ags/gtk4"
import { For, createComputed, createState } from "ags"
import { tx } from "../i18n"
import { updateSettings } from "../services/settings"
import { ICONS_DIR } from "../services/state"
import {
  conversationOf,
  download,
  imagesTick,
  isProgram,
  me,
  messages,
  newWait,
  notice,
  report,
  sendFile,
  sendText,
  status,
  thumbnailFile,
} from "../services/community"
import type { Message } from "../services/community"
import { Avatar, chooseFile, conversation, displayName, setPanel, size, stamp, statusText, tone } from "./common"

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

function FileCard({ m }: { m: Message }) {
  const file = m.file!
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
      {file.image && !m.to ? (
        // El tamaño lo marca la caja de debajo: si no, GTK reserva el alto
        // natural de la imagen y deja un hueco al final de la burbuja.
        <Gtk.Overlay halign={Gtk.Align.START}>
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
      <box spacing={10} cssClasses={["tg-file"]}>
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
  return (
    <box orientation={Gtk.Orientation.VERTICAL}>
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
          <box visible={false} />
        ) : first ? (
          <button cssClasses={["tg-plain"]} valign={Gtk.Align.START} onClicked={() => setPanel(m.from)}>
            <Avatar uid={m.from} size={32} />
          </button>
        ) : (
          <box widthRequest={32} />
        )}
        <box orientation={Gtk.Orientation.VERTICAL} spacing={4} cssClasses={mine ? ["tg-bubble", "mine"] : ["tg-bubble"]}>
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
              <label cssClasses={["tg-time"]} valign={Gtk.Align.END} label={stamp(m.t, "%H:%M")} />
            </box>
          ) : (
            <box visible={false} />
          )}
        </box>
        {/* Denunciar: aparece al pasar por encima. */}
        {!mine && !m.to ? (
          <button cssClasses={["tg-plain", "tg-flag"]} valign={Gtk.Align.CENTER} tooltipText={tx("Denunciar")} onClicked={() => void report(m.n)}>
            <image iconName="dialog-warning-symbolic" />
          </button>
        ) : (
          <box visible={false} />
        )}
      </box>
    </box>
  )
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
          // Siempre abajo, también al cambiar el tamaño de la ventana.
          // En reposo: al cambiar, GTK todavía está repartiendo el espacio.
          const bottom = () => {
            adj.set_value(adj.get_upper() - adj.get_page_size())
            return GLib.SOURCE_REMOVE
          }
          adj.connect("changed", () => GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, bottom))
        }}
      >
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-messages"]} valign={Gtk.Align.END}>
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

export function Composer() {
  let entry: Gtk.Entry | null = null
  const [draft, setDraft] = createState("")
  const send = async () => {
    if (await sendText(conversation.get(), draft.get())) entry?.set_text("")
  }
  return (
    <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-composer"]} spacing={6}>
      <label
        cssClasses={["chat-problem"]}
        xalign={0}
        wrap
        visible={newWait((s) => s > 0)}
        label={newWait((s) => tx("Cuenta nueva: archivos y directos en {0} s", s))}
      />
      <label cssClasses={["chat-problem"]} xalign={0} wrap visible={notice((n) => n !== "")} label={notice} />
      <box spacing={4} cssClasses={["tg-inputbar"]} sensitive={status((s) => s === "conectado")}>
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
  )
}
