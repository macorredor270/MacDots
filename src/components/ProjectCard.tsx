// Versión, repositorio y lo que el instalador no pudo dejar puesto.
import GLib from "gi://GLib"
import { Gtk } from "ags/gtk4"
import { For, createState } from "ags"
import { execAsync } from "ags/process"
import { tx } from "../i18n"

export const VERSION = "v1.0 Beta"
export const REPO_URL = "https://github.com/macorredor270/MacDots"

const STATE_FILE = `${GLib.get_home_dir()}/.local/state/macdots/instalacion.tsv`

/** Líneas «sección: mensaje» que dejó el instalador. */
function readFailures(): string[] {
  try {
    const [, data] = GLib.file_get_contents(STATE_FILE)
    return new TextDecoder()
      .decode(data)
      .split("\n")
      .filter((l) => l.trim())
      .map((l) => l.replace("\t", ": "))
  } catch {
    return []
  }
}

export const [failures, setFailures] = createState<string[]>(readFailures())

export function refreshFailures() {
  setFailures(readFailures())
}

export function openUrl(url: string) {
  execAsync(["xdg-open", url]).catch((e) => console.error(`[typetest] xdg-open: ${e}`))
}

// La issue se abre rellenada en el navegador para que la revises antes de
// enviarla; tu nombre de usuario no viaja.
export function reportIssue() {
  const list = failures.get()
  const user = GLib.get_user_name()
  const clean = (s: string) => s.split(GLib.get_home_dir()).join("~").split(user).join("usuario")
  const title = list.length ? "Fallos al instalar" : "Problema en MacDots"
  const body = [
    `MacDots ${VERSION}`,
    `Kernel: ${GLib.get_os_info("PRETTY_NAME") ?? "Linux"}`,
    "",
    list.length ? "Fallos del instalador:" : "Describe qué pasó:",
    ...list.slice(0, 30).map((l) => `- ${clean(l)}`),
  ].join("\n")
  openUrl(`${REPO_URL}/issues/new?title=${encodeURIComponent(title)}&body=${encodeURIComponent(body)}`)
}

export function ProjectCard() {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={12}>
      <box
        orientation={Gtk.Orientation.VERTICAL}
        cssClasses={["fail-card"]}
        spacing={8}
        visible={failures((f) => f.length > 0)}
      >
        <label
          cssClasses={["fail-title"]}
          xalign={0}
          wrap
          label={tx("Componentes que fallaron en la instalación")}
        />
        <box orientation={Gtk.Orientation.VERTICAL} spacing={4}>
          <For each={failures((f): string[] => f.slice(0, 12))}>
            {(line: string) => <label cssClasses={["fail-line"]} xalign={0} wrap selectable label={line} />}
          </For>
        </box>
        <button cssClasses={["set-btn", "warn"]} halign={Gtk.Align.START} onClicked={reportIssue}>
          <label label={tx("Reportar estos fallos")} />
        </button>
      </box>

      <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-row"]} spacing={8}>
          <label cssClasses={["set-row-title"]} xalign={0} label={`MacDots ${VERSION} · macorredor270`} />
          <label cssClasses={["set-row-desc"]} xalign={0} selectable label={REPO_URL} />
          <label
            cssClasses={["set-row-desc"]}
            xalign={0}
            wrap
            label={tx("Si te gusta MacDots, regálale una estrella en GitHub")}
          />
          <box spacing={8} homogeneous>
            <button cssClasses={["set-btn"]} onClicked={() => openUrl(REPO_URL)}>
              <label label={tx("Dar una estrella ★")} />
            </button>
            <button cssClasses={["set-btn"]} onClicked={reportIssue}>
              <label label={tx("Reportar un problema")} />
            </button>
          </box>
        </box>
      </box>
    </box>
  )
}
