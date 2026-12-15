// Captura del paso «Red» del asistente sin tocar la pantalla (ver tools/lockshot.sh).
import app from "ags/gtk4/app"
import { Gtk } from "ags/gtk4"
import { createRoot } from "ags"
import GLib from "gi://GLib"
import Gsk from "gi://Gsk"
import style from "../style.css"
import { WifiStep } from "../src/apps/setup/Setup"
import { refreshWifi } from "../src/services/network"

const OUT = GLib.getenv("LOCKSHOT_DIR") || "/tmp/lockshot"
const wait = (ms: number) => new Promise<void>((res) => GLib.timeout_add(GLib.PRIORITY_DEFAULT, ms, () => (res(), GLib.SOURCE_REMOVE)))

app.start({
  instanceName: "wifishot",
  css: style,
  async main() {
    GLib.mkdir_with_parents(OUT, 0o755)
    const win = new Gtk.Window({ defaultWidth: 1024, defaultHeight: 768 })
    app.add_window(win)
    const card = new Gtk.Box({ widthRequest: 760, heightRequest: 560, halign: Gtk.Align.START, valign: Gtk.Align.START })
    card.add_css_class("su-card")
    const fondo = new Gtk.Box()
    fondo.add_css_class("su-backdrop")
    fondo.append(card)
    win.set_child(fondo)
    createRoot(() => {
      const w = (<WifiStep />) as unknown as Gtk.Widget
      w.hexpand = w.vexpand = true
      card.append(w)
    })
    win.present()
    void refreshWifi(false)
    await wait(2500)
    const p = new Gtk.WidgetPaintable({ widget: card })
    const snap = new Gtk.Snapshot()
    p.snapshot(snap, card.get_width(), card.get_height())
    const r = new Gsk.CairoRenderer()
    r.realize_for_display(card.get_display())
    r.render_texture(snap.to_node()!, null).save_to_png(`${OUT}/wifi.png`)
    print(`ok ${OUT}/wifi.png`)
    app.quit()
  },
})
