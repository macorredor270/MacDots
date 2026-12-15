// «Cambiar foto»: se elige la imagen y se ajusta dentro del círculo (zoom y arrastrar)
// antes de subirla. Lo que se ve en el círculo es exactamente lo que se guarda.
import Gio from "gi://Gio"
import GLib from "gi://GLib"
import GdkPixbuf from "gi://GdkPixbuf"
import { Gdk, Gtk } from "ags/gtk4"
import { createRoot } from "ags"
import { tx } from "../../i18n"
import { say, setAvatar } from "../../services/community"
import { chatWindow, chooseFile } from "./common"

const VIEW = 300 // lado de la vista previa, en píxeles
const OUT = 256 // lado de la foto que se sube
const WORK = 2048 // las fotos enormes se reducen antes de ajustar: va más fluido y sobra resolución
const MAX_SOURCE = 40 * 1024 * 1024
const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v))

function openCrop(path: string, done: (png: string) => void) {
  let pixbuf: GdkPixbuf.Pixbuf
  try {
    if (Gio.File.new_for_path(path).query_info("standard::size", Gio.FileQueryInfoFlags.NONE, null).get_size() > MAX_SOURCE) {
      say(tx("La foto supera los {0} MB", MAX_SOURCE / 1048576))
      return
    }
    const raw = GdkPixbuf.Pixbuf.new_from_file(path)
    let img = raw.apply_embedded_orientation() ?? raw
    const big = Math.max(img.get_width(), img.get_height())
    if (big > WORK) {
      const f = WORK / big
      img = img.scale_simple(Math.round(img.get_width() * f), Math.round(img.get_height() * f), GdkPixbuf.InterpType.BILINEAR) ?? img
    }
    pixbuf = img
  } catch {
    say(tx("No se pudo leer la imagen"))
    return
  }
  const iw = pixbuf.get_width()
  const ih = pixbuf.get_height()

  let zoom = 1
  let cx = iw / 2
  let cy = ih / 2
  let area: Gtk.DrawingArea | null = null
  const side = () => Math.min(iw, ih) / zoom
  const fit = () => {
    cx = clamp(cx, side() / 2, iw - side() / 2)
    cy = clamp(cy, side() / 2, ih - side() / 2)
  }

  const draw = (_a: unknown, cr: any, w: number, h: number) => {
    const k = w / side()
    const ox = -(cx - side() / 2)
    const oy = -(cy - side() / 2)
    // Toda la foto, apagada: se ve qué queda fuera del círculo.
    cr.save()
    cr.scale(k, k)
    Gdk.cairo_set_source_pixbuf(cr, pixbuf, ox, oy)
    cr.paintWithAlpha(0.3)
    cr.restore()
    // Dentro del círculo, a plena luz.
    cr.save()
    cr.arc(w / 2, h / 2, w / 2 - 2, 0, Math.PI * 2)
    cr.clip()
    cr.scale(k, k)
    Gdk.cairo_set_source_pixbuf(cr, pixbuf, ox, oy)
    cr.paint()
    cr.restore()
    cr.setLineWidth(2)
    cr.setSourceRGBA(1, 1, 1, 0.6)
    cr.arc(w / 2, h / 2, w / 2 - 2, 0, Math.PI * 2)
    cr.stroke()
  }

  let scale: Gtk.Scale | null = null
  let window: Gtk.Window | null = null
  const setZoom = (z: number) => scale?.set_value(clamp(z, 1, 4)) // el resto lo hace «value-changed»
  const move = (dxView: number, dyView: number) => {
    const k = VIEW / side()
    cx += dxView / k
    cy += dyView / k
    fit()
    area?.queue_draw()
  }
  const save = () => {
    try {
      const s = Math.round(side())
      const x = clamp(Math.round(cx - side() / 2), 0, iw - s)
      const y = clamp(Math.round(cy - side() / 2), 0, ih - s)
      const out = pixbuf.new_subpixbuf(x, y, s, s).scale_simple(OUT, OUT, GdkPixbuf.InterpType.BILINEAR)
      const dir = `${GLib.get_user_cache_dir()}/macdots/pegado`
      GLib.mkdir_with_parents(dir, 0o700)
      const file = `${dir}/avatar-${Date.now()}.png`
      out?.savev(file, "png", [], [])
      window?.close()
      done(file)
    } catch {
      say(tx("No se pudo leer la imagen"))
    }
  }

  createRoot((dispose) => (
    <Gtk.Window
      title={tx("Ajustar foto")}
      modal
      resizable={false}
      defaultWidth={360}
      transientFor={chatWindow() ?? undefined}
      cssClasses={["chat-window"]}
      $={(win: Gtk.Window) => {
        window = win
        win.connect("close-request", () => {
          dispose()
          return false
        })
        // Teclado: Esc cierra, Enter guarda, +/− zoom, flechas mueven.
        const keys = new Gtk.EventControllerKey()
        keys.connect("key-pressed", (_c, key) => {
          if (key === Gdk.KEY_Escape) win.close()
          else if (key === Gdk.KEY_Return || key === Gdk.KEY_KP_Enter) save()
          else if (key === Gdk.KEY_plus || key === Gdk.KEY_equal || key === Gdk.KEY_KP_Add) setZoom((scale?.get_value() ?? 1) + 0.25)
          else if (key === Gdk.KEY_minus || key === Gdk.KEY_KP_Subtract) setZoom((scale?.get_value() ?? 1) - 0.25)
          else if (key === Gdk.KEY_Left) move(-12, 0)
          else if (key === Gdk.KEY_Right) move(12, 0)
          else if (key === Gdk.KEY_Up) move(0, -12)
          else if (key === Gdk.KEY_Down) move(0, 12)
          else return false
          return true
        })
        win.add_controller(keys)
        win.present()
      }}
    >
      <box orientation={Gtk.Orientation.VERTICAL} spacing={14} cssClasses={["crop"]}>
        <label cssClasses={["tg-title"]} xalign={0} label={tx("Ajustar foto")} />
        <Gtk.DrawingArea
          widthRequest={VIEW}
          heightRequest={VIEW}
          halign={Gtk.Align.CENTER}
          cssClasses={["crop-area"]}
          $={(a: Gtk.DrawingArea) => {
            area = a
            a.set_draw_func(draw)
            a.set_cursor_from_name("grab")
            // Arrastrar para mover.
            const drag = new Gtk.GestureDrag()
            let sx = 0
            let sy = 0
            drag.connect("drag-begin", () => {
              sx = cx
              sy = cy
              a.set_cursor_from_name("grabbing")
            })
            drag.connect("drag-update", (_g, dx, dy) => {
              const k = VIEW / side()
              cx = sx - dx / k
              cy = sy - dy / k
              fit()
              a.queue_draw()
            })
            drag.connect("drag-end", () => a.set_cursor_from_name("grab"))
            a.add_controller(drag)
            // La rueda del ratón hace zoom (aquí, sobre la propia foto).
            const wheel = new Gtk.EventControllerScroll({ flags: Gtk.EventControllerScrollFlags.VERTICAL })
            wheel.connect("scroll", (_c, _dx, dy) => {
              setZoom((scale?.get_value() ?? 1) - dy * 0.15)
              return true
            })
            a.add_controller(wheel)
            // Doble clic: vuelve a centrar y a zoom 1.
            const dbl = new Gtk.GestureClick({ button: 1 })
            dbl.connect("pressed", (_g, presses) => {
              if (presses !== 2) return
              cx = iw / 2
              cy = ih / 2
              setZoom(1)
              fit()
              a.queue_draw()
            })
            a.add_controller(dbl)
          }}
        />
        <box spacing={8}>
          <button cssClasses={["tg-icon"]} tooltipText={`${tx("Menos zoom")} (−)`} onClicked={() => setZoom((scale?.get_value() ?? 1) - 0.25)}>
            <image iconName="zoom-out-symbolic" />
          </button>
          <Gtk.Scale
            cssClasses={["set-slider"]}
            hexpand
            valign={Gtk.Align.CENTER}
            drawValue={false}
            $={(s: Gtk.Scale) => {
              scale = s
              s.set_range(1, 4)
              s.set_increments(0.05, 0.25)
              s.set_value(1)
              s.connect("value-changed", () => {
                zoom = s.get_value()
                fit()
                area?.queue_draw()
              })
            }}
          />
          <button cssClasses={["tg-icon"]} tooltipText={`${tx("Más zoom")} (+)`} onClicked={() => setZoom((scale?.get_value() ?? 1) + 0.25)}>
            <image iconName="zoom-in-symbolic" />
          </button>
        </box>
        <label cssClasses={["tg-sub"]} wrap maxWidthChars={40} label={tx("Arrastra para mover · rueda del ratón para el zoom · doble clic para centrar")} />
        <box spacing={8} halign={Gtk.Align.END}>
          <button cssClasses={["tg-action"]} onClicked={() => window?.close()}>
            <label label={tx("Cancelar")} />
          </button>
          <button cssClasses={["tg-action", "primary"]} onClicked={save}>
            <label label={tx("Guardar")} />
          </button>
        </box>
      </box>
    </Gtk.Window>
  ))
}

/** Solo para probar el recortador a mano: abre la ventana con cualquier imagen y no sube nada. */
export function previewAvatarCrop(path: string) {
  openCrop(path, (png) => {
    if (GLib.file_test(png, GLib.FileTest.EXISTS)) GLib.unlink(png)
  })
}

/** Tu foto del sistema (~/.face: bloqueo, inicio de sesión) y, si usas el chat, también allí. */
export function pickFace(done: (path: string) => void) {
  chooseFile(tx("Elegir foto"), (path) =>
    openCrop(path, (png) => {
      const face = `${GLib.get_home_dir()}/.face`
      try {
        Gio.File.new_for_path(png).copy(Gio.File.new_for_path(face), Gio.FileCopyFlags.OVERWRITE, null, null)
      } catch {}
      void setAvatar(png)
        .catch(() => {})
        .finally(() => {
          if (GLib.file_test(png, GLib.FileTest.EXISTS)) GLib.unlink(png)
          done(face)
        })
    }),
  )
}

/** Elegir la foto, ajustarla en el círculo y subirla (también queda como foto del sistema). */
export function pickAvatar() {
  pickFace(() => {})
}
