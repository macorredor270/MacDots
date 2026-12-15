// Ventana del chat de la comunidad. Es una ventana normal (no una capa): así se
// puede mover, poner a pantalla completa y arrastrarle archivos encima.
import Gio from "gi://Gio"
import GLib from "gi://GLib"
import Pango from "gi://Pango"
import app from "ags/gtk4/app"
import { Gdk, Gtk } from "ags/gtk4"
import { With, createComputed, createRoot, createState } from "ags"
import { tx } from "../../i18n"
import { ICONS_DIR } from "../../services/state"
import { online, openConversation, people, sendFile, status, typing, whoTypes, me } from "../../services/community"
import { Avatar, GeneralBadge, chatWindow, conversation, editing, nameOf, panel, setChatWindow, setEditing, setPanel, ServiceBanner, statusText } from "./common"
import { Composer, MessageList, focusComposer } from "./Messages"
import { Sidebar } from "./Sidebar"
import { isMuted, mutes, setMuted } from "./notify"
import { InfoPanel } from "./InfoPanel"
import { pasteAttachments } from "./paste"

const [full, setFull] = createState(false)
const [dropping, setDropping] = createState(false)

function Header({ toggleFull }: { toggleFull: () => void }) {
  return (
    <box spacing={4} cssClasses={["tg-bar"]}>
      <button cssClasses={["tg-plain"]} hexpand onClicked={() => setPanel(conversation.get())}>
        <box spacing={10} halign={Gtk.Align.START}>
          <box>
            <With value={conversation}>{(c) => (c ? <Avatar uid={c} size={32} /> : <GeneralBadge size={32} />)}</With>
          </box>
          <box orientation={Gtk.Orientation.VERTICAL} valign={Gtk.Align.CENTER}>
            <label
              cssClasses={["tg-title"]}
              xalign={0}
              label={createComputed([conversation, people], (c) => (c ? nameOf(c) : "general"))}
            />
            <label
              cssClasses={["tg-sub"]}
              xalign={0}
              ellipsize={Pango.EllipsizeMode.END}
              label={createComputed([status, conversation, online, typing, me], (s, c, on, ty, self) => {
                if (s !== "conectado") return statusText(s)
                if (!c) return tx("{0} en línea", on.length)
                if (whoTypes(ty, c, self?.uid ?? "").length) return tx("escribiendo…")
                return `${on.includes(c) ? tx("en línea") : tx("desconectado")} · ${tx("Cifrado de extremo a extremo")}`
              })}
            />
          </box>
        </box>
      </button>
      <button
        cssClasses={["tg-icon"]}
        valign={Gtk.Align.CENTER}
        tooltipText={createComputed([mutes, conversation], (all, c) =>
          isMuted(all, c) ? tx("Activar los avisos") : tx("Silenciar esta conversación"),
        )}
        onClicked={() => setMuted(conversation.get(), isMuted(mutes.get(), conversation.get()) ? null : 0)}
      >
        <image
          iconName={createComputed([mutes, conversation], (all, c) =>
            isMuted(all, c) ? "notifications-disabled-symbolic" : "preferences-system-notifications-symbolic",
          )}
        />
      </button>
      <button
        cssClasses={panel((p) => (p === null ? ["tg-icon"] : ["tg-icon", "active"]))}
        valign={Gtk.Align.CENTER}
        tooltipText={tx("Información")}
        onClicked={() => setPanel(panel.get() === null ? conversation.get() : null)}
      >
        <image iconName="sidebar-show-right-symbolic" />
      </button>
      <button cssClasses={["tg-icon"]} valign={Gtk.Align.CENTER} tooltipText={`${tx("Pantalla completa")} (F11)`} onClicked={toggleFull}>
        <image iconName={full((f) => (f ? "view-restore-symbolic" : "view-fullscreen-symbolic"))} />
      </button>
    </box>
  )
}

function ChatWindow() {
  const toggleFull = () => (chatWindow()?.fullscreened ? chatWindow()?.unfullscreen() : chatWindow()?.fullscreen())
  return (
    <Gtk.Window
      title="MacDots Chat"
      defaultWidth={1040}
      defaultHeight={680}
      hideOnClose
      cssClasses={["chat-window"]}
      $={(win: Gtk.Window) => {
        setChatWindow(win)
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
          else if (editing.get()) setEditing(null)
          else if (win.fullscreened) win.unfullscreen()
          else if (panel.get() !== null) setPanel(null)
          else win.close()
          return true
        })
        win.add_controller(keys)
        // Pegar archivos o imágenes: en captura, antes de que el cuadro de texto los vea.
        const paste = new Gtk.EventControllerKey()
        paste.propagationPhase = Gtk.PropagationPhase.CAPTURE
        paste.connect("key-pressed", (_c, key, code, state) => {
          const ctrl = (state & Gdk.ModifierType.CONTROL_MASK) !== 0
          const shift = (state & Gdk.ModifierType.SHIFT_MASK) !== 0
          // El código físico de la V (47 + 8) vale en cualquier distribución de teclado.
          const v = key === Gdk.KEY_v || key === Gdk.KEY_V || code === 55
          return ((ctrl && v) || (shift && key === Gdk.KEY_Insert)) && pasteAttachments(conversation.get())
        })
        win.add_controller(paste)
        const drop = Gtk.DropTarget.new(Gdk.FileList.$gtype, Gdk.DragAction.COPY)
        drop.connect("enter", () => {
          setDropping(true)
          return Gdk.DragAction.COPY
        })
        drop.connect("leave", () => setDropping(false))
        drop.connect("drop", (_t, value) => {
          setDropping(false)
          for (const f of (value as unknown as Gdk.FileList).get_files() as Gio.File[]) {
            const path = f.get_path()
            if (path) void sendFile(conversation.get(), path)
          }
          return true
        })
        win.add_controller(drop)
      }}
    >
      <Gtk.Overlay>
        <box cssClasses={["tg"]}>
          <Sidebar />
          <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-main"]} hexpand>
            <Header toggleFull={toggleFull} />
            <ServiceBanner />
            <MessageList />
            <Composer />
          </box>
          <InfoPanel />
        </box>
        <box $type="overlay" cssClasses={["tg-drop"]} visible={dropping} halign={Gtk.Align.FILL} valign={Gtk.Align.FILL} canTarget={false}>
          <box orientation={Gtk.Orientation.VERTICAL} spacing={10} halign={Gtk.Align.CENTER} valign={Gtk.Align.CENTER}>
            <image gicon={Gio.FileIcon.new(Gio.File.new_for_path(`${ICONS_DIR}/attach.svg`))} pixelSize={40} />
            <label cssClasses={["tg-drop-text"]} label={tx("Suelta el archivo para enviarlo")} />
          </box>
        </box>
      </Gtk.Overlay>
    </Gtk.Window>
  )
}

// Se construye al abrirla por primera vez: quien no chatea no paga memoria.
export function openChat(conv?: string) {
  if (!chatWindow()) createRoot(() => ChatWindow())
  openConversation(conv ?? "")
  chatWindow()?.present()
  // Escribir nada más abrir: el cursor va al mensaje, no al buscador.
  GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
    focusComposer()
    return GLib.SOURCE_REMOVE
  })
}

export function toggleChat() {
  if (chatWindow()?.visible) chatWindow()?.close()
  else openChat()
}
