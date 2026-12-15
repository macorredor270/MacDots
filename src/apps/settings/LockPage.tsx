// Ajustes → Pantalla de bloqueo: fondo, letra y tamaño del reloj, qué se ve de
// las notificaciones y zona horaria. SDDM se puede dejar igual con un botón.
import { Gtk } from "ags/gtk4"
import { Accessor, createState } from "ags"
import { execAsync } from "ags/process"
import Gio from "gi://Gio"
import GLib from "gi://GLib"
import { pickFace } from "../community/AvatarCrop"
import { tx } from "../../i18n"
import { type UserSettings, updateSettings, userSettings } from "../../services/settings"
import { PROJECT_DIR } from "../../services/state"
import { syncTimezone, timezone } from "../../services/timezone"
import { previewLockScreen } from "../../shell/lockscreen/LockScreen"
import { AdminPasswordBox, adminBusy, runAdmin } from "./Security"

const [fonts, setFonts] = createState<string[]>([])
const [note, setNote] = createState("")
let fontsLoaded = false

async function loadFonts() {
  if (fontsLoaded) return
  fontsLoaded = true
  const out = await execAsync(["fc-list", ":", "family"]).catch(() => "")
  const all = new Set<string>()
  for (const line of out.split("\n")) {
    const fam = line.split(",")[0].trim()
    if (fam && !/emoji|symbol|mono.*nerd font propo/i.test(fam)) all.add(fam)
  }
  const list = [...all].sort((a, b) => a.localeCompare(b))
  if (!list.includes(userSettings.get().lockFont)) list.unshift(userSettings.get().lockFont)
  setFonts(list)
}

function Segmented<K extends keyof UserSettings>(props: {
  title: string
  key_: K
  choices: { value: UserSettings[K]; label: string }[]
}) {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-row"]} spacing={10}>
      <label cssClasses={["set-row-title"]} xalign={0} label={props.title} />
      <box cssClasses={["set-segmented"]} homogeneous>
        {props.choices.map((c) => (
          <button
            cssClasses={userSettings((s) => (s[props.key_] === c.value ? ["set-seg", "active"] : ["set-seg"]))}
            onClicked={() => updateSettings({ [props.key_]: c.value } as Partial<UserSettings>)}
          >
            <label label={c.label} />
          </button>
        ))}
      </box>
    </box>
  )
}

function chooseWallpaper() {
  const dialog = new Gtk.FileDialog({ title: tx("Fondo de la pantalla de bloqueo"), modal: true })
  const filter = new Gtk.FileFilter()
  filter.set_name(tx("Imágenes"))
  for (const t of ["image/png", "image/jpeg", "image/webp"]) filter.add_mime_type(t)
  const filters = new Gio.ListStore({ item_type: Gtk.FileFilter.$gtype })
  filters.append(filter)
  dialog.set_filters(filters)
  dialog.open(null, null, (_d, res) => {
    try {
      const path = dialog.open_finish(res)?.get_path()
      if (path) updateSettings({ lockWallpaper: path })
    } catch {}
  })
}

const FACE = `${GLib.get_home_dir()}/.face`
const faceNow = () => (GLib.file_test(FACE, GLib.FileTest.EXISTS) ? FACE : "")
const [face, setFace] = createState(faceNow())

function changeFace() {
  pickFace((f) => {
    // Vaciar y volver a poner: así GTK no enseña la foto vieja de su caché.
    setFace("")
    GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
      setFace(f)
      return GLib.SOURCE_REMOVE
    })
  })
}

export function LockPage({ visible }: { visible: Accessor<boolean> }) {
  visible.subscribe(() => {
    if (!visible.get()) return
    void loadFonts()
    setFace(faceNow())
  })
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={16} visible={visible}>
      <centerbox cssClasses={["set-page-head"]}>
        <box $type="start" orientation={Gtk.Orientation.VERTICAL} spacing={3}>
          <label cssClasses={["set-page-title-plain"]} xalign={0} label={tx("Pantalla de bloqueo")} />
          <label cssClasses={["set-page-sub"]} xalign={0} label={tx("Fondo, letra del reloj y notificaciones")} />
        </box>
        <button $type="end" valign={Gtk.Align.CENTER} cssClasses={["set-btn"]} onClicked={() => previewLockScreen()}>
          <label label={tx("Vista previa")} />
        </button>
      </centerbox>

      <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
        <label cssClasses={["set-sub-lbl"]} xalign={0} label={tx("Foto de perfil")} />
        <box cssClasses={["set-group"]}>
          <box cssClasses={["set-row"]} spacing={14} hexpand>
            <box cssClasses={["su-face"]} widthRequest={56} heightRequest={56} overflow={Gtk.Overflow.HIDDEN} valign={Gtk.Align.CENTER} hexpand={false} vexpand={false}>
              <image visible={face((f) => !!f)} file={face} pixelSize={56} />
              <label
                cssClasses={["set-row-title"]}
                visible={face((f) => !f)}
                widthRequest={56}
                heightRequest={56}
                label={(GLib.get_user_name() || "?").slice(0, 1).toUpperCase()}
              />
            </box>
            <label
              cssClasses={["set-row-desc"]}
              xalign={0}
              wrap
              hexpand
              valign={Gtk.Align.CENTER}
              label={tx("Se usa en la pantalla de bloqueo, el inicio de sesión y el chat.")}
            />
            <button cssClasses={["set-btn"]} valign={Gtk.Align.CENTER} onClicked={changeFace}>
              <label label={face((f) => (f ? tx("Cambiar foto") : tx("Elegir foto")))} />
            </button>
          </box>
        </box>
      </box>

      <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
        <label cssClasses={["set-sub-lbl"]} xalign={0} label={tx("Fondo")} />
        <box cssClasses={["set-group"]}>
          <box cssClasses={["set-row"]} spacing={14} hexpand>
            <box cssClasses={["lockset-thumb"]} widthRequest={160} heightRequest={90} overflow={Gtk.Overflow.HIDDEN}>
              <Gtk.Picture
                contentFit={Gtk.ContentFit.COVER}
                hexpand
                vexpand
                visible={userSettings((s) => !!s.lockWallpaper)}
                file={userSettings((s) => (s.lockWallpaper ? Gio.File.new_for_path(s.lockWallpaper) : null)) as unknown as Gio.File}
              />
              <label
                cssClasses={["set-row-desc"]}
                hexpand
                visible={userSettings((s) => !s.lockWallpaper)}
                label={tx("Escritorio difuminado")}
              />
            </box>
            <box orientation={Gtk.Orientation.VERTICAL} spacing={8} valign={Gtk.Align.CENTER} hexpand>
              <label
                cssClasses={["set-row-desc"]}
                xalign={0}
                wrap
                label={tx("Sin imagen propia se usa tu fondo de escritorio difuminado.")}
              />
              <box spacing={8}>
                <button cssClasses={["set-btn"]} onClicked={chooseWallpaper}>
                  <label label={tx("Elegir imagen…")} />
                </button>
                <button
                  cssClasses={["set-btn"]}
                  visible={userSettings((s) => !!s.lockWallpaper)}
                  onClicked={() => updateSettings({ lockWallpaper: "" })}
                >
                  <label label={tx("Usar el escritorio")} />
                </button>
              </box>
            </box>
          </box>
        </box>
      </box>

      <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
        <label cssClasses={["set-sub-lbl"]} xalign={0} label={tx("Reloj")} />
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
          <box cssClasses={["set-row"]} spacing={12}>
            <label cssClasses={["set-row-title"]} xalign={0} hexpand label={tx("Letra")} />
            <Gtk.DropDown
              enableSearch
              valign={Gtk.Align.CENTER}
              widthRequest={240}
              $={(dd: Gtk.DropDown) => {
                const model = new Gtk.StringList()
                dd.set_model(model)
                dd.set_expression(Gtk.PropertyExpression.new(Gtk.StringObject.$gtype, null, "string"))
                let filling = false
                const fill = () => {
                  filling = true
                  model.splice(0, model.get_n_items(), fonts.get())
                  const i = fonts.get().indexOf(userSettings.get().lockFont)
                  if (i >= 0) dd.set_selected(i)
                  filling = false
                }
                fonts.subscribe(fill)
                fill()
                dd.connect("notify::selected", () => {
                  if (filling) return
                  const fam = fonts.get()[dd.get_selected()]
                  if (fam && fam !== userSettings.get().lockFont) updateSettings({ lockFont: fam })
                })
              }}
            />
          </box>
          <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-row"]} spacing={8}>
            <centerbox>
              <label $type="start" cssClasses={["set-row-title"]} label={tx("Tamaño")} />
              <label $type="end" cssClasses={["set-val-pill"]} label={userSettings((s) => `${s.lockClockSize} px`)} />
            </centerbox>
            <slider
              cssClasses={["set-slider"]}
              hexpand
              min={72}
              max={240}
              step={4}
              value={userSettings((s) => s.lockClockSize)}
              onChangeValue={(_s, _t, v) => {
                const px = Math.round(v / 4) * 4
                if (px !== userSettings.get().lockClockSize) updateSettings({ lockClockSize: px })
                return false
              }}
            />
          </box>
          <Segmented
            title={tx("Grosor")}
            key_="lockClockWeight"
            choices={[
              { value: 200, label: tx("Fina") },
              { value: 300, label: tx("Ligera") },
              { value: 500, label: tx("Media") },
              { value: 700, label: tx("Gruesa") },
            ]}
          />
        </box>
      </box>

      <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
        <label cssClasses={["set-sub-lbl"]} xalign={0} label={tx("Notificaciones")} />
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
          <Segmented
            title={tx("Qué se ve con el equipo bloqueado")}
            key_="lockNotifs"
            choices={[
              { value: "titulo", label: tx("App y título") },
              { value: "todo", label: tx("Todo") },
              { value: "numero", label: tx("Solo cuántas") },
              { value: "nada", label: tx("Nada") },
            ]}
          />
          <box cssClasses={["set-row"]}>
            <label
              cssClasses={["set-row-desc"]}
              xalign={0}
              wrap
              hexpand
              label={tx("Desliza una notificación a un lado para descartarla.")}
            />
          </box>
        </box>
      </box>

      <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
        <label cssClasses={["set-sub-lbl"]} xalign={0} label={tx("Hora")} />
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
          <box cssClasses={["set-row"]} spacing={12}>
            <box orientation={Gtk.Orientation.VERTICAL} spacing={2} hexpand valign={Gtk.Align.CENTER}>
              <label cssClasses={["set-row-title"]} xalign={0} label={tx("Zona horaria automática")} />
              <label
                cssClasses={["set-row-desc"]}
                xalign={0}
                wrap
                label={timezone((z) =>
                  tx("Según dónde estés, al encender y al cambiar de red. Ahora: {0}", z || "—"),
                )}
              />
            </box>
            <button
              cssClasses={["set-btn"]}
              valign={Gtk.Align.CENTER}
              onClicked={() => {
                setNote(tx("Buscando…"))
                void syncTimezone(true).then((z) => setNote(z ? "" : tx("No se pudo saber tu zona horaria (¿sin conexión?)")))
              }}
            >
              <label label={tx("Detectar ahora")} />
            </button>
            <Gtk.Switch
              valign={Gtk.Align.CENTER}
              cssClasses={["set-gtk-switch"]}
              active={userSettings((s) => s.autoTimezone)}
              $={(sw: Gtk.Switch) => {
                sw.connect("state-set", (_s, state: boolean) => {
                  if (state !== userSettings.get().autoTimezone) updateSettings({ autoTimezone: state })
                  return true
                })
              }}
            />
          </box>
        </box>
      </box>

      <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
        <label cssClasses={["set-sub-lbl"]} xalign={0} label={tx("Inicio de sesión")} />
        <box cssClasses={["set-group"]}>
          <box cssClasses={["set-row"]} spacing={12}>
            <label
              cssClasses={["set-row-desc"]}
              xalign={0}
              wrap
              hexpand
              label={tx("Deja la pantalla de inicio de sesión igual que esta: mismo fondo, letra y reloj.")}
            />
            <button
              cssClasses={["set-btn", "primary"]}
              valign={Gtk.Align.CENTER}
              sensitive={adminBusy((b) => !b)}
              onClicked={() => {
                setNote(tx("Aplicando…"))
                void runAdmin("sddm", [`${PROJECT_DIR}/target/release/instalador`, "sddm"]).then((ok) =>
                  setNote(ok ? tx("Listo: la verás al iniciar sesión.") : tx("No se pudo cambiar. El detalle está en ~/.dotfiles-install.log")),
                )
              }}
            >
              <label label={tx("Aplicar al inicio de sesión")} />
            </button>
          </box>
        </box>
      </box>

      <AdminPasswordBox />
      <label cssClasses={["set-row-desc"]} xalign={0} wrap visible={note((n) => !!n)} label={note} />
    </box>
  )
}
