// Piezas que comparten la ventana del chat y sus paneles.
import GLib from "gi://GLib"
import { Gdk, Gtk } from "ags/gtk4"
import { createComputed, createState } from "ags"
import { tx } from "../../i18n"
import Gio from "gi://Gio"
import { SUPPORT, announcement, avatarFile, imagesTick, outdated, people, status, viewing } from "../../services/community"
import type { Message } from "../../services/community"

let win: Gtk.Window | null = null
export const chatWindow = () => win
export const setChatWindow = (w: Gtk.Window) => (win = w)

// Panel derecho: cerrado, los conectados ("") o el perfil de alguien.
export const [panel, setPanel] = createState<string | null>(null)
export const [query, setQuery] = createState("")
// Mensaje que se está editando en el cuadro de escribir (null = escribiendo uno nuevo).
export const [editing, setEditing] = createState<Message | null>(null)
export const conversation = viewing((v) => v ?? "")

export const nameOf = (uid: string) => `${people.get()[uid]?.apodo ?? "anon"}#${uid.slice(0, 4)}`
export const nickName = (uid: string) => people((all) => all[uid]?.apodo ?? "anon")
export const displayName = (uid: string) => people((all) => `${all[uid]?.apodo ?? "anon"}#${uid.slice(0, 4)}`)
// Un color fijo por persona, como en los grupos.
export const tone = (uid: string) => `tone-${parseInt(uid.slice(0, 2), 16) % 7}`

export function Avatar({ uid, size }: { uid: string; size: number }) {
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

export function GeneralBadge({ size }: { size: number }) {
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

export function chooseFile(title: string, then: (path: string) => void) {
  const dialog = new Gtk.FileDialog({ title, modal: true })
  dialog.open(win, null, (_d, res) => {
    try {
      const path = dialog.open_finish(res)?.get_path()
      if (path) then(path)
    } catch {
      // cancelado
    }
  })
}

export const size = (b: number) =>
  b >= 1048576 ? `${(b / 1048576).toFixed(1)} MB` : `${Math.max(1, Math.round(b / 1024))} KB`
export const stamp = (t: number, format: string) => GLib.DateTime.new_from_unix_local(t)?.format(format) ?? ""

export function statusText(s: string) {
  if (s === "conectado") return tx("Conectado")
  if (s === "conectando") return tx("Conectando…")
  if (s === "apagado") return tx("Activa la comunidad en Ajustes para usar el chat")
  if (s === "sin-servidor") return tx("Todavía no hay servidor de comunidad configurado")
  if (s === "vetado") return tx("No puedes escribir en este chat")
  if (s === "caido") return tx("Servicio no disponible por un fallo técnico")
  return tx("No hay conexión con el servidor")
}

/** Dos clics seguidos con el botón izquierdo. */
export function onDoubleClick(w: Gtk.Widget, run: () => void) {
  const click = new Gtk.GestureClick({ button: 1 })
  click.connect("pressed", (_g, presses) => {
    if (presses === 2) run()
  })
  w.add_controller(click)
}

export function copyText(text: string) {
  Gdk.Display.get_default()?.get_clipboard().set(text)
}

export interface MenuItem {
  label: string
  icon: string
  danger?: boolean
  run: () => void
}

/** Menú de clic derecho propio (los de GTK salen sin estilo): se arma al abrirlo, con lo que toque. */
export function contextMenu(w: Gtk.Widget, items: () => MenuItem[]) {
  const pop = new Gtk.Popover({ hasArrow: false, autohide: true, position: Gtk.PositionType.BOTTOM, cssClasses: ["tg-menu"] })
  pop.set_parent(w)
  w.connect("destroy", () => pop.unparent())
  const click = new Gtk.GestureClick({ button: 3 })
  // En captura y reclamado: así también sustituye al menú del texto seleccionable.
  click.propagationPhase = Gtk.PropagationPhase.CAPTURE
  click.connect("pressed", (g, _n, x, y) => {
    const list = items()
    if (!list.length) return
    g.set_state(Gtk.EventSequenceState.CLAIMED)
    const box = new Gtk.Box({ orientation: Gtk.Orientation.VERTICAL, spacing: 2 })
    for (const it of list) {
      const row = new Gtk.Box({ spacing: 10 })
      row.append(new Gtk.Image({ iconName: it.icon }))
      row.append(new Gtk.Label({ label: it.label, xalign: 0, hexpand: true }))
      const btn = new Gtk.Button({ child: row, cssClasses: it.danger ? ["tg-menu-item", "danger"] : ["tg-menu-item"] })
      btn.connect("clicked", () => {
        pop.popdown()
        it.run()
      })
      box.append(btn)
    }
    pop.set_child(box)
    const at = new Gdk.Rectangle()
    at.x = Math.round(x)
    at.y = Math.round(y)
    at.width = 1
    at.height = 1
    pop.set_pointing_to(at)
    pop.popup()
  })
  w.add_controller(click)
}

function openUri(uri: string) {
  try {
    Gio.AppInfo.launch_default_for_uri(uri, null)
  } catch {}
}

/** Aviso de servicio: caída del servidor, avisos publicados y versión antigua. */
export function ServiceBanner() {
  const state = createComputed([status, announcement, outdated], (s, a, old) => {
    if (s === "caido")
      return {
        kind: "down",
        title: tx("El servicio de comunidad no está disponible"),
        body:
          a.text ||
          tx("Estamos teniendo un fallo técnico en el servidor. Tus mensajes no se han perdido: el chat volverá solo en cuanto el servicio se recupere."),
      }
    if (old)
      return { kind: "old", title: tx("Hay una versión nueva de MacDots"), body: tx("Actualiza para seguir usando el chat sin problemas.") }
    if (a.text) return { kind: a.level === "info" ? "info" : "down", title: tx("Aviso del equipo de MacDots"), body: a.text }
    return null
  })
  return (
    <box
      cssClasses={state((v) => ["tg-service", v?.kind ?? "info"])}
      visible={state((v) => v !== null)}
      spacing={12}
    >
      <image
        valign={Gtk.Align.START}
        iconName={state((v) => (v?.kind === "down" ? "dialog-warning-symbolic" : "dialog-information-symbolic"))}
        pixelSize={18}
      />
      <box orientation={Gtk.Orientation.VERTICAL} spacing={4} hexpand>
        <label cssClasses={["tg-service-title"]} xalign={0} wrap label={state((v) => v?.title ?? "")} />
        <label cssClasses={["tg-service-body"]} xalign={0} wrap label={state((v) => v?.body ?? "")} />
        <box spacing={6} visible={state((v) => v?.kind === "down")} cssClasses={["tg-service-links"]}>
          <label cssClasses={["tg-service-hint"]} label={tx("Soporte:")} />
          <button cssClasses={["tg-service-link"]} onClicked={() => openUri(SUPPORT.instagram)}>
            <label label="Instagram" />
          </button>
          <button cssClasses={["tg-service-link"]} onClicked={() => openUri(SUPPORT.tiktok)}>
            <label label="TikTok" />
          </button>
          <button cssClasses={["tg-service-link"]} onClicked={() => openUri(SUPPORT.issues)}>
            <label label={tx("Abrir un issue en GitHub")} />
          </button>
        </box>
      </box>
    </box>
  )
}
