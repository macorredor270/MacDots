// Informes anónimos (fallos de la shell y resultado de la instalación) y la
// lista pública de equipos en los que ya se instaló MacDots.
import { Gtk } from "ags/gtk4"
import { For, createState } from "ags"
import { execAsync } from "ags/process"
import GLib from "gi://GLib"
import { tx } from "../../i18n"
import { serverUrl } from "../../services/community"
import { INSTALLER } from "./Security"

const FILE = `${GLib.get_home_dir()}/.config/macdots/informes`

function readEnabled(): boolean {
  try {
    const [ok, raw] = GLib.file_get_contents(FILE)
    return !ok || new TextDecoder().decode(raw).trim() !== "no"
  } catch {
    return true
  }
}

const [enabled, setEnabled] = createState(readEnabled())

function setReports(on: boolean) {
  try {
    GLib.mkdir_with_parents(GLib.path_get_dirname(FILE), 0o755)
    GLib.file_set_contents(FILE, on ? "si\n" : "no\n")
    setEnabled(on)
  } catch (e) {
    console.error("[typetest] informes:", String(e))
  }
}

/** Manda los fallos nuevos de la shell (si están activados). Lo llama app.tsx de vez en cuando. */
export function sendCrashReports() {
  if (readEnabled()) execAsync(["mac", "fallos", "enviar"]).catch(() => {})
}

/** Tras instalar o actualizar: cuenta este equipo una vez en la versión nueva (el instalador lo recuerda). */
export function countThisMachine() {
  if (readEnabled()) execAsync([INSTALLER, "compat", "enviar"]).catch(() => {})
}

interface Machine {
  modelo: string
  instalaciones: number
  sin_fallos: number
  ultima_version: string
}

const [machines, setMachines] = createState<Machine[]>([])
const [listState, setListState] = createState<"" | "cargando" | "error" | "vacio" | "ok">("")

async function loadMachines() {
  const url = serverUrl()
  if (!url) return setListState("error")
  setListState("cargando")
  try {
    const out = await execAsync(["curl", "-sf", "--max-time", "8", `${url}/compat`])
    const list = (JSON.parse(out).equipos ?? []) as Machine[]
    setMachines(list.slice(0, 30))
    setListState(list.length ? "ok" : "vacio")
  } catch {
    setListState("error")
  }
}

export function ReportsGroup() {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
      <label cssClasses={["set-sub-lbl"]} xalign={0} label={tx("Informes y compatibilidad")} />
      <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
        <centerbox cssClasses={["set-row"]}>
          <box $type="start" orientation={Gtk.Orientation.VERTICAL} spacing={2} valign={Gtk.Align.CENTER}>
            <label cssClasses={["set-row-title"]} xalign={0} label={tx("Enviar informes anónimos")} />
            <label
              cssClasses={["set-row-desc"]}
              xalign={0}
              wrap
              maxWidthChars={60}
              label={tx("Errores de la barra y resultado de la instalación. Sin nombre, usuario, carpetas ni direcciones.")}
            />
          </box>
          <Gtk.Switch
            $type="end"
            valign={Gtk.Align.CENTER}
            cssClasses={["set-gtk-switch"]}
            active={enabled}
            $={(sw: Gtk.Switch) => {
              sw.set_state(enabled.get())
              sw.connect("state-set", (_s, state: boolean) => {
                if (state !== enabled.get()) setReports(state)
                sw.set_state(state)
                return true
              })
            }}
          />
        </centerbox>
        <centerbox cssClasses={["set-row"]}>
          <box $type="start" orientation={Gtk.Orientation.VERTICAL} spacing={2} valign={Gtk.Align.CENTER}>
            <label cssClasses={["set-row-title"]} xalign={0} label={tx("Equipos probados")} />
            <label
              cssClasses={["set-row-desc"]}
              xalign={0}
              label={listState((s) =>
                s === "cargando"
                  ? tx("Cargando…")
                  : s === "error"
                    ? tx("No se pudo conectar con el servidor")
                    : s === "vacio"
                      ? tx("Todavía no hay datos")
                      : tx("Modelos donde ya se instaló MacDots"),
              )}
            />
          </box>
          <button $type="end" cssClasses={["set-btn"]} valign={Gtk.Align.CENTER} onClicked={() => void loadMachines()}>
            <label label={listState((s) => (s === "ok" ? tx("Actualizar") : tx("Ver")))} />
          </button>
        </centerbox>
        <box orientation={Gtk.Orientation.VERTICAL} visible={listState((s) => s === "ok")}>
          <For each={machines}>
            {(m) => (
              <centerbox cssClasses={["set-row", "compat-row"]}>
                <label $type="start" xalign={0} ellipsize={3} maxWidthChars={40} label={m.modelo} />
                <label
                  $type="end"
                  cssClasses={["set-row-desc"]}
                  label={tx("{0} instalaciones · {1} sin fallos", String(m.instalaciones), String(m.sin_fallos))}
                />
              </centerbox>
            )}
          </For>
        </box>
      </box>
    </box>
  )
}
