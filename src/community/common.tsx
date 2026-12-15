// Piezas que comparten la ventana del chat y sus paneles.
import GLib from "gi://GLib"
import { Gdk, Gtk } from "ags/gtk4"
import { createComputed, createState } from "ags"
import { tx } from "../i18n"
import { avatarFile, imagesTick, people, viewing } from "../services/community"
import type { Message } from "../services/community"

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
