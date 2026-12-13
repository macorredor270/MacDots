// Ventana del chat de la comunidad. Es una ventana normal (no una capa): así se
// puede mover, poner a pantalla completa y arrastrarle archivos encima.
import Gio from "gi://Gio"
import Pango from "gi://Pango"
import app from "ags/gtk4/app"
import { Gdk, Gtk } from "ags/gtk4"
import { With, createComputed, createRoot, createState } from "ags"
import { tx } from "../i18n"
import { online, openConversation, people, sendFile, status } from "../services/community"
import { Avatar, GeneralBadge, chatWindow, conversation, nameOf, panel, setChatWindow, setPanel, statusText } from "./common"
import { Composer, MessageList } from "./Messages"
import { Sidebar } from "./Sidebar"
import { isMuted, mutes, setMuted } from "./notify"
import { InfoPanel } from "./InfoPanel"

const [full, setFull] = createState(false)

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
        <Sidebar />
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-main"]} hexpand>
          <Header toggleFull={toggleFull} />
          <MessageList />
          <Composer />
        </box>
        <InfoPanel />
      </box>
    </Gtk.Window>
  )
}

// Se construye al abrirla por primera vez: quien no chatea no paga memoria.
export function openChat(conv?: string) {
  if (!chatWindow()) createRoot(() => ChatWindow())
  openConversation(conv ?? "")
  chatWindow()?.present()
}

export function toggleChat() {
  if (chatWindow()?.visible) chatWindow()?.close()
  else openChat()
}
