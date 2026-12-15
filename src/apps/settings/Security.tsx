// Ajustes → Seguridad: cada capa con su estado real y un interruptor.
// Los cambios los hace el instalador (`instalador seguridad activar|desactivar CAPA`)
// con sudo; la contraseña se pide aquí mismo.
import { Gtk } from "ags/gtk4"
import { Accessor, createComputed, createState } from "ags"
import { execAsync } from "ags/process"
import GLib from "gi://GLib"
import { tx } from "../../i18n"
import { PROJECT_DIR } from "../../services/state"

type Layer = "cortafuegos" | "ssh" | "nucleo" | "llavero" | "mitigaciones"
type Status = Partial<Record<Layer, boolean | null>> & { mitigaciones_ahora?: boolean }

export const INSTALLER = `${PROJECT_DIR}/target/release/instalador`
const ASKPASS = `${PROJECT_DIR}/scripts/pedir_clave_seguridad.sh`

const [status, setStatus] = createState<Status>({})
const [busy, setBusy] = createState<string>("")
const [message, setMessage] = createState("")
const [asking, setAsking] = createState(false)

let answer: ((v: string) => void) | null = null
let secret = ""
let secretAt = 0
/** Sin respuesta en este tiempo, el cambio se cancela: sudo nunca se queda esperando. */
const ASK_TIMEOUT_S = 120
let askTimer = 0

function stopAskTimer() {
  if (askTimer) GLib.source_remove(askTimer)
  askTimer = 0
}

/** La pide `pedir_clave_seguridad.sh` (SUDO_ASKPASS) mientras se aplica un cambio. */
export function askSecurityPassword(reply: (value: string) => void) {
  if (!busy.get()) return reply("-")
  // Pedirla otra vez enseguida significa que no era correcta.
  const wrong = secretAt > 0 && Date.now() - secretAt < 8000
  if (secret && !wrong) {
    secretAt = Date.now()
    return reply(secret)
  }
  if (wrong) setMessage(tx("Contraseña incorrecta"))
  answer?.("-")
  answer = reply
  secret = ""
  setAsking(true)
  stopAskTimer()
  askTimer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, ASK_TIMEOUT_S, () => {
    askTimer = 0
    if (answer) {
      setMessage(tx("No se escribió la contraseña a tiempo: cambio cancelado."))
      give("")
    }
    return GLib.SOURCE_REMOVE
  })
}

function give(value: string) {
  stopAskTimer()
  setAsking(false)
  secret = value
  secretAt = value ? Date.now() : 0
  const reply = answer
  answer = null
  reply?.(value || "-")
}

export async function refreshSecurity() {
  try {
    setStatus(JSON.parse(await execAsync([INSTALLER, "seguridad", "estado"])))
  } catch {
    setStatus({})
  }
}

/** Ejecuta una orden de administración pidiendo la contraseña en Ajustes. */
export async function runAdmin(tag: string, argv: string[]): Promise<boolean> {
  if (busy.get()) return false
  setBusy(tag)
  setMessage("")
  try {
    await execAsync(["env", `SUDO_ASKPASS=${ASKPASS}`, "MACDOTS_GUI=1", ...argv])
    return true
  } catch {
    return false
  } finally {
    // La contraseña no se guarda más allá de este cambio.
    secret = ""
    secretAt = 0
    if (answer) give("")
    setBusy("")
  }
}
export const adminBusy = busy
export const adminMessage = message

async function toggle(layer: Layer, on: boolean) {
  const ok = await runAdmin(layer, [INSTALLER, "seguridad", on ? "activar" : "desactivar", layer])
  setMessage(
    ok
      ? layer === "mitigaciones"
        ? tx("Listo. Se aplica al reiniciar el equipo.")
        : tx("Listo.")
      : tx("No se pudo cambiar. El detalle está en ~/.dotfiles-install.log"),
  )
  await refreshSecurity()
}

/** El cuadro de contraseña: cada página que hace cambios de administración lo pone. */
export function AdminPasswordBox() {
  return (
    <box cssClasses={["set-group", "sec-pass"]} orientation={Gtk.Orientation.VERTICAL} spacing={8} visible={asking}>
      <label xalign={0} cssClasses={["set-row-title"]} label={tx("Escribe tu contraseña para aplicar el cambio")} />
      <box spacing={8}>
        <Gtk.PasswordEntry
          hexpand
          showPeekIcon
          cssClasses={["set-entry"]}
          $={(e: Gtk.PasswordEntry) => {
            e.connect("activate", () => {
              const v = e.text
              e.set_text("")
              give(v)
            })
            // El cuadro se hace visible justo después de este aviso: el foco se
            // pide cuando ya está en pantalla (y así la vista baja hasta él).
            const focus = () => {
              if (asking.get() && e.get_mapped()) e.grab_focus()
            }
            e.connect("map", focus)
            asking.subscribe(() =>
              GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
                focus()
                return GLib.SOURCE_REMOVE
              }),
            )
          }}
        />
        <button cssClasses={["set-btn"]} onClicked={() => give("")}>
          <label label={tx("Cancelar")} />
        </button>
      </box>
    </box>
  )
}

function Row(props: { layer: Layer; title: string; desc: string; missing?: string }) {
  const value = status((s) => s[props.layer])
  return (
    <box spacing={12} cssClasses={["set-row"]}>
      <box orientation={Gtk.Orientation.VERTICAL} spacing={2} hexpand valign={Gtk.Align.CENTER}>
        <label cssClasses={["set-row-title"]} xalign={0} label={props.title} />
        <label
          cssClasses={["set-row-desc"]}
          xalign={0}
          wrap
          label={value((v) => (v === null && props.missing ? props.missing : props.desc))}
        />
      </box>
      <label cssClasses={["set-row-desc"]} valign={Gtk.Align.CENTER} visible={busy((b) => b === props.layer)} label={tx("Aplicando…")} />
      <Gtk.Switch
        valign={Gtk.Align.CENTER}
        cssClasses={["set-gtk-switch"]}
        active={value((v) => v === true)}
        sensitive={createComputed([busy, value], (b, v) => !b && v !== null && v !== undefined)}
        $={(sw: Gtk.Switch) => {
          sw.connect("state-set", (_s, state: boolean) => {
            if (state !== (value.get() === true)) void toggle(props.layer, state)
            return true
          })
          // El estado llega del sistema después de dibujarse: se fija también el visual.
          const sync = () => sw.set_state(value.get() === true)
          value.subscribe(sync)
          sync()
        }}
      />
    </box>
  )
}

export function SecurityPage({ visible, passwordBox = true }: { visible: Accessor<boolean>; passwordBox?: boolean }) {
  visible.subscribe(() => {
    if (visible.get()) void refreshSecurity()
  })
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={16} visible={visible}>
      <box cssClasses={["set-page-head"]} orientation={Gtk.Orientation.VERTICAL} spacing={3}>
        <label cssClasses={["set-page-title-plain"]} xalign={0} label={tx("Seguridad")} />
        <label cssClasses={["set-page-sub"]} xalign={0} label={tx("Protecciones del sistema. Cada cambio pide tu contraseña.")} />
      </box>

      <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
        <label cssClasses={["set-sub-lbl"]} xalign={0} label={tx("Red y accesos")} />
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
          <Row
            layer="cortafuegos"
            title={tx("Cortafuegos")}
            desc={tx("Bloquea las conexiones entrantes que no hayas pedido. KDE Connect, LocalSend y Syncthing siguen funcionando.")}
          />
          <Row
            layer="ssh"
            title={tx("SSH endurecido")}
            desc={tx("Sin acceso como root, tres intentos como máximo y bloqueo de quien prueba contraseñas.")}
            missing={tx("SSH no está instalado en este equipo.")}
          />
        </box>
      </box>

      <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
        <label cssClasses={["set-sub-lbl"]} xalign={0} label={tx("Sistema")} />
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
          <Row
            layer="nucleo"
            title={tx("Protección del núcleo y de la red")}
            desc={tx("Oculta datos internos del sistema y rechaza redirecciones de red falsas.")}
          />
          <Row
            layer="llavero"
            title={tx("Llavero al iniciar sesión")}
            desc={tx("Las contraseñas de Wi-Fi, navegador y apps se guardan cifradas y se abren con la tuya.")}
          />
          <Row
            layer="mitigaciones"
            title={tx("Mitigaciones de CPU")}
            desc={tx("Protegen contra fallos del procesador como Spectre.")}
          />
          <box cssClasses={["set-row"]} visible={status((s) => s.mitigaciones === true)}>
            <label
              cssClasses={["sec-warn"]}
              xalign={0}
              wrap
              hexpand
              label={tx("Más seguro, pero cuesta rendimiento: entre un 0 y un 3 % jugando y entre un 5 y un 15 % compilando o con máquinas virtuales.")}
            />
          </box>
          <box
            cssClasses={["set-row"]}
            visible={status((s) => s.mitigaciones !== undefined && s.mitigaciones_ahora !== undefined && s.mitigaciones !== s.mitigaciones_ahora)}
          >
            <label cssClasses={["set-row-desc"]} xalign={0} hexpand label={tx("Reinicia el equipo para aplicar el cambio de mitigaciones.")} />
          </box>
        </box>
      </box>

      {passwordBox ? <AdminPasswordBox /> : <box visible={false} />}

      <label cssClasses={["set-row-desc"]} xalign={0} wrap visible={message((m) => !!m)} label={message} />
    </box>
  )
}
