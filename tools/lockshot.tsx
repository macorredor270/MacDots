// Pruebas de la pantalla de bloqueo sin tocar la pantalla de nadie: se dibuja
// en un servidor broadway aparte (tools/lockshot.sh), a varias resoluciones, con
// notificaciones de prueba; se pulsa «y N más» y se guarda cada imagen en PNG.
import app from "ags/gtk4/app"
import { Gtk } from "ags/gtk4"
import { createRoot } from "ags"
import GLib from "gi://GLib"
import Gsk from "gi://Gsk"
import style from "../style.css"
import { LockSurface, lockFitFor } from "../src/shell/lockscreen/LockScreen"
import { type Note, setHistory } from "../src/shell/notifications/Notifications"

const OUT = GLib.getenv("LOCKSHOT_DIR") || "/tmp/lockshot"
const SIZES = (GLib.getenv("LOCKSHOT_SIZES") || "1920x1080 1536x864 1440x900 1366x768 1280x800 1280x720")
  .split(/\s+/)
  .map((s) => s.split("x").map(Number) as [number, number])

const notes: Note[] = [1, 2, 3, 4, 5, 6].map((i) => ({
  id: i,
  app: ["kitty", "Google Chrome", "notify-send", "Discord", "Spotify", "Steam"][i - 1],
  summary: `Notificación de prueba ${i}`,
  body: "Texto de ejemplo",
  time: `21:0${i}`,
  critical: false,
  actions: [],
}))

function find(w: Gtk.Widget, cls: string): Gtk.Widget | null {
  if (w.has_css_class(cls)) return w
  for (let c = w.get_first_child(); c; c = c.get_next_sibling()) {
    const r = find(c, cls)
    if (r) return r
  }
  return null
}

// broadway sin navegador limita las ventanas a 1024×768: la pantalla de bloqueo
// va en un marco del tamaño pedido dentro de un desplazamiento y se captura el marco.
function shot(child: Gtk.Widget, path: string) {
  const paintable = new Gtk.WidgetPaintable({ widget: child })
  const snap = new Gtk.Snapshot()
  paintable.snapshot(snap, child.get_width(), child.get_height())
  const node = snap.to_node()
  if (!node) return print(`sin imagen: ${path}`)
  const r = new Gsk.CairoRenderer()
  r.realize_for_display(child.get_display())
  r.render_texture(node, null).save_to_png(path)
  r.unrealize()
  print(`ok ${path}`)
}

const wait = (ms: number) => new Promise<void>((res) => GLib.timeout_add(GLib.PRIORITY_DEFAULT, ms, () => (res(), GLib.SOURCE_REMOVE)))

app.start({
  instanceName: "lockshot",
  css: style,
  async main() {
    GLib.mkdir_with_parents(OUT, 0o755)
    setHistory(notes)
    for (const [w, h] of SIZES) {
      const win = new Gtk.Window({ defaultWidth: 1024, defaultHeight: 768 })
      app.add_window(win)
      // El marco mide exactamente w×h, como la pantalla: lo que no quepa se recorta.
      const interior = new Gtk.Box()
      const marco = new Gtk.ScrolledWindow({
        child: interior,
        widthRequest: w,
        heightRequest: h,
        hscrollbarPolicy: Gtk.PolicyType.EXTERNAL,
        vscrollbarPolicy: Gtk.PolicyType.EXTERNAL,
        // Sin estirarse a la ventana (1024×768): mide justo w×h.
        halign: Gtk.Align.START,
        valign: Gtk.Align.START,
      })
      marco.add_css_class("lock-window")
      const scroll = new Gtk.ScrolledWindow({ child: marco })
      win.set_child(scroll)
      createRoot((dispose) => {
        const lock = (<LockSurface isPrimary compact={w < 1280} fit={lockFitFor(h)} />) as unknown as Gtk.Widget
        lock.hexpand = lock.vexpand = true
        interior.append(lock)
        win.connect("destroy", dispose)
      })
      win.present()
      await wait(1800)
      shot(marco, `${OUT}/${w}x${h}.png`)
      const sw = find(marco, "lk-notes-scroll") as Gtk.ScrolledWindow | null
      const adj = sw?.get_vadjustment()
      const info = () =>
        adj ? `alto=${sw!.get_height()} value=${adj.get_value().toFixed(1)} upper=${adj.get_upper()} page=${adj.get_page_size()}` : "sin lista"
      const st = find(marco, "lk-stage")
      print(`  ${w}x${h} marco=${marco.get_width()}x${marco.get_height()} columna=${st?.get_width()}x${st?.get_height()}`)
      print(`  ${w}x${h} antes: ${info()}`)
      const list = (sw?.get_child() as Gtk.Viewport | null)?.get_child()
      for (let c = list?.get_first_child() ?? null; c; c = c.get_next_sibling())
        print(`    hijo ${c.constructor.name} clases=${c.get_css_classes().join(",")} visible=${c.get_visible()} alto=${c.get_height()}`)
      const more = find(marco, "lk-note-more") as Gtk.Button | null
      if (more?.get_visible()) {
        more.emit("clicked")
        await wait(1200)
        print(`  ${w}x${h} después: ${info()}`)
        shot(marco, `${OUT}/${w}x${h}-mas.png`)
      } else print(`sin «y N más» en ${w}x${h}`)
      win.destroy()
    }
    app.quit()
  },
})
