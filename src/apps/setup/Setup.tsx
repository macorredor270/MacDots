// Primer arranque: idioma, teclado, red, tu foto, apariencia y seguridad, como
// al estrenar un sistema operativo. Cada paso se puede saltar, y también todo.
// Cambiar el idioma reinicia la barra: el paso en curso se guarda y se sigue ahí.
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { type Accessor, For, createComputed, createRoot, createState } from "ags"
import { execAsync } from "ags/process"
import GLib from "gi://GLib"
import GdkPixbuf from "gi://GdkPixbuf"
import Pango from "gi://Pango"
import { tx } from "../../i18n"
import { PROJECT_DIR } from "../../services/state"
import { setAnimationsEnabled, setBlurEnabled, updateSettings, userSettings } from "../../services/settings"
import {
  type WifiNetwork,
  handleWifiClick,
  refreshWifi,
  submitWifiPassword,
  wifiActiveSsid,
  wifiError,
  wifiNetworks,
  wifiPassSsid,
} from "../../services/network"
import { markWelcomeSeen } from "../../services/updater"
import { KeyboardPicker, LanguagePicker } from "../settings/Settings"
import { SecurityPage } from "../settings/Security"
import { pickFace } from "../community/AvatarCrop"
import { MacAscii3D } from "../../components/MacAscii3D"

const STATE = `${GLib.get_home_dir()}/.local/state/macdots/primer-arranque`
const STEPS = ["hola", "idioma", "teclado", "red", "tu", "aspecto", "seguridad", "listo"] as const
type Step = (typeof STEPS)[number]

const [visible, setVisible] = createState(false)
const [step, setStep] = createState<Step>("hola")
const [face, setFace] = createState(GLib.file_test(`${GLib.get_home_dir()}/.face`, GLib.FileTest.EXISTS) ? `${GLib.get_home_dir()}/.face` : "")
const [online, setOnline] = createState(false)
let win: Astal.Window | null = null

function save(s: Step | "hecho") {
  try {
    GLib.mkdir_with_parents(GLib.path_get_dirname(STATE), 0o755)
    GLib.file_set_contents(STATE, s + "\n")
  } catch {}
}

/** El paso guardado si el asistente se quedó a medias (p. ej., al cambiar el idioma). */
/** Nunca se abrió el asistente en este equipo (instalaciones de antes de que existiera). */
export function setupNeverRun(): boolean {
  return !GLib.file_test(STATE, GLib.FileTest.EXISTS)
}

export function pendingSetup(): Step | null {
  try {
    const [ok, bytes] = GLib.file_get_contents(STATE)
    const s = ok ? new TextDecoder().decode(bytes).trim() : ""
    return (STEPS as readonly string[]).includes(s) ? (s as Step) : null
  } catch {
    return null
  }
}

function go(next: Step) {
  setStep(next)
  save(next)
  if (next === "red") void checkOnline()
  if (next === "red") void refreshWifi(true)
}
const index = (s: Step) => STEPS.indexOf(s)
const forward = () => go(STEPS[Math.min(STEPS.length - 1, index(step.get()) + 1)])
const back = () => go(STEPS[Math.max(0, index(step.get()) - 1)])

export function finishSetup() {
  save("hecho")
  setVisible(false)
  void markWelcomeSeen()
}

async function checkOnline() {
  const ok = await execAsync(["curl", "-fsS", "-o", "/dev/null", "--max-time", "5", "https://archlinux.org"])
    .then(() => true)
    .catch(() => false)
  setOnline(ok)
}

export function openSetup(from?: Step) {
  if (!win) createRoot(() => SetupWindow())
  go(from ?? pendingSetup() ?? "hola")
  setVisible(true)
  win?.present()
}

function Page(props: { title: string; subtitle: string; children?: JSX.Element | JSX.Element[] }) {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={18} vexpand>
      <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
        <label cssClasses={["su-title"]} xalign={0} wrap maxWidthChars={48} label={props.title} />
        <label cssClasses={["su-sub"]} xalign={0} wrap maxWidthChars={90} label={props.subtitle} />
      </box>
      <box orientation={Gtk.Orientation.VERTICAL} spacing={12} vexpand>
        {props.children}
      </box>
    </box>
  )
}

function WifiStep() {
  const [pass, setPass] = createState("")
  return (
    <Page title={tx("Red")} subtitle={tx("Necesaria para actualizaciones, el chat y la hora automática.")}>
      <box cssClasses={["su-ok"]} spacing={10} visible={online}>
        <label cssClasses={["nf"]} label={""} />
        <label
          xalign={0}
          hexpand
          label={wifiActiveSsid((s) => (s ? tx("Conectado a {0}", s) : tx("Ya tienes conexión a internet")))}
        />
      </box>
      <Gtk.ScrolledWindow vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER} cssClasses={["su-list"]}>
        <box orientation={Gtk.Orientation.VERTICAL} spacing={2}>
          <For each={wifiNetworks}>
            {(n: WifiNetwork) => (
              <button
                cssClasses={wifiActiveSsid((a) => (a === n.ssid ? ["set-list-item", "active"] : ["set-list-item"]))}
                onClicked={() => void handleWifiClick(n).then(() => checkOnline())}
              >
                <box spacing={10}>
                  <label hexpand xalign={0} ellipsize={Pango.EllipsizeMode.END} label={n.ssid} />
                  <label cssClasses={["set-row-desc"]} label={`${n.signal}%`} />
                </box>
              </button>
            )}
          </For>
        </box>
      </Gtk.ScrolledWindow>
      <box spacing={8} visible={wifiPassSsid((s) => s !== null)}>
        <Gtk.PasswordEntry
          hexpand
          showPeekIcon
          cssClasses={["set-entry"]}
          placeholderText={wifiPassSsid((s) => tx("Contraseña de {0}", s ?? ""))}
          onNotifyText={(e: Gtk.PasswordEntry) => setPass(e.text)}
          $={(e: Gtk.PasswordEntry) =>
            e.connect("activate", () => {
              const ssid = wifiPassSsid.get()
              if (ssid) void submitWifiPassword(ssid, pass.get()).then(() => checkOnline())
            })
          }
        />
        <button
          cssClasses={["set-btn", "primary"]}
          onClicked={() => {
            const ssid = wifiPassSsid.get()
            if (ssid) void submitWifiPassword(ssid, pass.get()).then(() => checkOnline())
          }}
        >
          <label label={tx("Conectar")} />
        </button>
      </box>
      <label cssClasses={["su-error"]} xalign={0} wrap visible={wifiError((e) => !!e)} label={wifiError} />
    </Page>
  )
}

function FaceStep() {
  return (
    <Page title={tx("Foto de perfil")} subtitle={tx("Se usa en la pantalla de bloqueo, el inicio de sesión y el chat.")}>
      <box spacing={20} valign={Gtk.Align.CENTER} vexpand>
        <box cssClasses={["su-face"]} widthRequest={120} heightRequest={120} overflow={Gtk.Overflow.HIDDEN} valign={Gtk.Align.CENTER} hexpand={false}>
          <image visible={face((f) => !!f)} file={face} pixelSize={120} halign={Gtk.Align.CENTER} valign={Gtk.Align.CENTER} />
          <label
            cssClasses={["su-initial"]}
            visible={face((f) => !f)}
            widthRequest={120}
            heightRequest={120}
            label={(GLib.get_user_name() || "?").slice(0, 1).toUpperCase()}
          />
        </box>
        <box orientation={Gtk.Orientation.VERTICAL} spacing={8} valign={Gtk.Align.CENTER}>
          <label cssClasses={["su-name"]} xalign={0} label={GLib.get_real_name() || GLib.get_user_name()} />
          <button cssClasses={["set-btn"]} halign={Gtk.Align.START} onClicked={() =>
              pickFace((f) => {
                // Vaciar y volver a poner: así GTK no enseña la foto vieja de su caché.
                setFace("")
                GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
                  setFace(f)
                  return GLib.SOURCE_REMOVE
                })
              })
            }>
            <label label={face((f) => (f ? tx("Cambiar foto") : tx("Elegir foto")))} />
          </button>
        </box>
      </box>
    </Page>
  )
}

/** Miniatura de 128 px: pide poco sitio y poca memoria. */
function thumb(path: string): Gdk.Texture | null {
  try {
    return Gdk.Texture.new_for_pixbuf(GdkPixbuf.Pixbuf.new_from_file_at_scale(path, 128, 80, false))
  } catch {
    return null
  }
}

const SAMPLES = [1, 2, 3, 4, 5].map((n) => `${PROJECT_DIR}/samples/sample-0${n}.jpg`)
const [wall, setWall] = createState("")

function LookStep() {
  return (
    <Page title={tx("Apariencia")} subtitle={tx("Puedes cambiarlo más adelante en Ajustes.")}>
      <box spacing={10} homogeneous>
        {SAMPLES.map((path) => (
          <button
            cssClasses={wall((w) => (w === path ? ["su-wall", "active"] : ["su-wall"]))}
            onClicked={() => {
              setWall(path)
              void execAsync(["fondo", "poner", path]).catch(() => {})
            }}
          >
            <Gtk.Picture paintable={thumb(path)} contentFit={Gtk.ContentFit.COVER} heightRequest={80} widthRequest={128} canShrink />
          </button>
        ))}
      </box>
      <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
        <SwitchRow
          title={tx("Animaciones")}
          desc={tx("Ventanas y menús se abren con movimiento suave")}
          active={userSettings((s) => s.animations)}
          onToggle={(v) => setAnimationsEnabled(v)}
        />
        <SwitchRow
          title={tx("Transparencias")}
          desc={tx("Efecto cristal en la barra y los paneles")}
          active={userSettings((s) => s.blur)}
          onToggle={(v) => setBlurEnabled(v)}
        />
        <SwitchRow
          title={tx("Reloj de 24 horas")}
          desc={tx("Desactívalo para usar AM/PM")}
          active={userSettings((s) => s.clock24h)}
          onToggle={(v) => updateSettings({ clock24h: v })}
        />
      </box>
    </Page>
  )
}

function SwitchRow(props: { title: string; desc: string; active: Accessor<boolean>; onToggle: (v: boolean) => void }) {
  return (
    <box cssClasses={["set-row"]} spacing={12}>
      <box orientation={Gtk.Orientation.VERTICAL} spacing={2} hexpand valign={Gtk.Align.CENTER}>
        <label cssClasses={["set-row-title"]} xalign={0} label={props.title} />
        <label cssClasses={["set-row-desc"]} xalign={0} label={props.desc} />
      </box>
      <Gtk.Switch
        valign={Gtk.Align.CENTER}
        cssClasses={["set-gtk-switch"]}
        active={props.active}
        $={(sw: Gtk.Switch) => {
          sw.connect("state-set", (_s, state: boolean) => {
            if (state !== props.active.get()) props.onToggle(state)
            return true
          })
        }}
      />
    </box>
  )
}

function DoneStep() {
  return (
    <Page title={tx("Configuración completada")} subtitle={tx("Atajos principales:")}>
      <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
        {[
          ["Super + D", tx("Abrir aplicaciones")],
          ["Super + H", tx("Ayuda, atajos y novedades")],
          ["Super + ,", tx("Ajustes")],
        ].map(([k, d]) => (
          <box cssClasses={["set-row"]} spacing={12}>
            <label cssClasses={["welcome-kbd"]} valign={Gtk.Align.CENTER} label={k} />
            <label xalign={0} hexpand label={d} />
          </box>
        ))}
      </box>
      <Gtk.CheckButton
        cssClasses={["wlc-boot-check"]}
        label={tx("Mostrar la ayuda al iniciar el equipo")}
        active={userSettings((s) => s.welcomeOnBoot)}
        $={(cb: Gtk.CheckButton) =>
          cb.connect("toggled", () => {
            if (cb.active !== userSettings.get().welcomeOnBoot) updateSettings({ welcomeOnBoot: cb.active })
          })
        }
      />
    </Page>
  )
}

function SetupWindow() {
  const isFirst = step((s) => s === "hola")
  const isLast = step((s) => s === "listo")
  return (
    <window
      name="setup"
      namespace="typetest-setup"
      cssClasses={["TransparentWindow"]}
      visible={visible}
      layer={Astal.Layer.OVERLAY}
      keymode={Astal.Keymode.EXCLUSIVE}
      exclusivity={Astal.Exclusivity.IGNORE}
      anchor={Astal.WindowAnchor.TOP | Astal.WindowAnchor.BOTTOM | Astal.WindowAnchor.LEFT | Astal.WindowAnchor.RIGHT}
      $={(w: Astal.Window) => {
        win = w
        app.add_window(w)
        const keys = new Gtk.EventControllerKey()
        keys.connect("key-pressed", (_c, key) => {
          if (key === Gdk.KEY_Escape) {
            finishSetup()
            return true
          }
          return false
        })
        w.add_controller(keys)
      }}
    >
      <box cssClasses={["su-backdrop"]} hexpand vexpand>
        <box
          cssClasses={["su-card"]}
          orientation={Gtk.Orientation.VERTICAL}
          hexpand
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
          widthRequest={760}
          heightRequest={560}
          spacing={20}
        >
          {/* Progreso */}
          <box spacing={6} halign={Gtk.Align.CENTER} visible={createComputed([step], (s) => s !== "hola")}>
            {STEPS.slice(1).map((s) => (
              <box cssClasses={step((cur) => (index(cur) >= index(s) ? ["su-dot", "on"] : ["su-dot"]))} />
            ))}
          </box>

          <Gtk.Stack
            vexpand
            transitionType={Gtk.StackTransitionType.SLIDE_LEFT_RIGHT}
            transitionDuration={320}
            $={(st: Gtk.Stack) => {
              // Cada página se llama como su widget («hola», «idioma»…).
              const name = () => {
                for (let c = st.get_first_child(); c; c = c.get_next_sibling()) st.get_page(c).set_name(c.get_name())
              }
              const show = () => {
                if (!st.get_child_by_name(step.get())) name()
                st.set_visible_child_name(step.get())
              }
              step.subscribe(show)
              GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
                show()
                return GLib.SOURCE_REMOVE
              })
            }}
          >
            <box name="hola" orientation={Gtk.Orientation.VERTICAL} spacing={14} vexpand valign={Gtk.Align.CENTER} cssClasses={["su-hero"]}>
              <MacAscii3D active={createComputed([visible, step], (v, s) => v && s === "hola")} height={150} loop={9000} />
              <label cssClasses={["su-hello", "su-rise"]} label={tx("Te damos la bienvenida a MacDots")} />
              <label
                cssClasses={["su-sub", "su-rise"]}
                wrap
                maxWidthChars={70}
                justify={Gtk.Justification.CENTER}
                label={tx("Configura idioma, teclado, red, apariencia y seguridad. Puedes omitir cualquier paso.")}
              />
            </box>
            <box name="idioma" vexpand orientation={Gtk.Orientation.VERTICAL}>
              <Page title={tx("Idioma")} subtitle={tx("La barra se reiniciará para aplicar el idioma.")}>
                <LanguagePicker />
              </Page>
            </box>
            <box name="teclado" vexpand orientation={Gtk.Orientation.VERTICAL}>
              <Page title={tx("Teclado")} subtitle={tx("Selecciona la distribución de tu teclado.")}>
                <KeyboardPicker />
                <entry cssClasses={["set-entry"]} placeholderText={tx("Prueba la distribución aquí")} />
              </Page>
            </box>
            <box name="red" vexpand orientation={Gtk.Orientation.VERTICAL}>
              <WifiStep />
            </box>
            <box name="tu" vexpand orientation={Gtk.Orientation.VERTICAL}>
              <FaceStep />
            </box>
            <box name="aspecto" vexpand orientation={Gtk.Orientation.VERTICAL}>
              <LookStep />
            </box>
            <Gtk.ScrolledWindow name="seguridad" vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER}>
              <SecurityPage visible={step((s) => s === "seguridad")} />
            </Gtk.ScrolledWindow>
            <box name="listo" vexpand orientation={Gtk.Orientation.VERTICAL}>
              <DoneStep />
            </box>
          </Gtk.Stack>

          {/* Navegación */}
          <centerbox>
            <box $type="start" spacing={8}>
              <button cssClasses={["set-btn"]} visible={createComputed([step], (s) => s !== "hola" && s !== "listo")} onClicked={back}>
                <label label={tx("Atrás")} />
              </button>
              <button cssClasses={["su-link"]} visible={isLast((l) => !l)} onClicked={() => finishSetup()}>
                <label label={tx("Omitir configuración")} />
              </button>
            </box>
            <box $type="end" spacing={8}>
              <button
                cssClasses={["su-link"]}
                visible={createComputed([step], (s) => s !== "hola" && s !== "listo")}
                onClicked={forward}
              >
                <label label={tx("Omitir")} />
              </button>
              <button cssClasses={["set-btn", "primary", "su-next"]} onClicked={() => (isLast.get() ? finishSetup() : forward())}>
                <label label={step((s) => (s === "hola" ? tx("Continuar") : s === "listo" ? tx("Finalizar") : tx("Siguiente")))} />
              </button>
            </box>
          </centerbox>
        </box>
      </box>
    </window>
  )
}
