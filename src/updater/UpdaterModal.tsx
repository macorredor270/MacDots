import GLib from "gi://GLib"
import Gio from "gi://Gio"
import Pango from "gi://Pango"
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { For, createState } from "ags"
import { PROJECT_DIR, activeModule, closeAllModules } from "../services/state"
import { checkRemoteUpdate, updateStatus } from "../services/updater"
import { MacAscii3D } from "../components/MacAscii3D"

type LineKind = "cmd" | "phase" | "ok" | "warn" | "err" | "dim" | "plain"

interface TermLine {
  id: number
  text: string
  kind: LineKind
}

type RunPhase = "idle" | "checking" | "running" | "done" | "error"

export const [updaterVisible, setUpdaterVisible] = createState(false)
const [runPhase, setRunPhase] = createState<RunPhase>("idle")
const [termLines, setTermLines] = createState<TermLine[]>([])
const [elapsedSec, setElapsedSec] = createState(0)

let updaterWin: Astal.Window | null = null
let scrollRef: Gtk.ScrolledWindow | null = null
let activeProc: Gio.Subprocess | null = null
let clockTimer: number | null = null
let lineSeq = 0

// Elimina códigos ANSI de color/control para renderizar texto limpio con nuestras clases semánticas
function stripAnsi(raw: string): string {
  return raw
    .replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "")
    .replace(/\r/g, "")
    .trimEnd()
}

function classifyLine(text: string): LineKind {
  const t = text.trim()
  if (!t) return "dim"
  if (t.startsWith("$ ") || t.startsWith("› ")) return "cmd"
  if (
    t.startsWith("┌") ||
    t.startsWith("└") ||
    t.startsWith("╭") ||
    t.startsWith("╰") ||
    t.startsWith("==") ||
    t.startsWith("Actualización") ||
    t.startsWith("Enlaces") ||
    t.startsWith("MAC ·")
  ) {
    return "phase"
  }
  if (t.startsWith("✓") || t.includes(" ok ") || t.includes("Todo listo")) {
    return "ok"
  }
  if (t.startsWith("!") || t.startsWith("⚠") || t.includes("aviso")) {
    return "warn"
  }
  if (
    t.startsWith("✗") ||
    t.toLowerCase().startsWith("error") ||
    t.includes("fallo")
  ) {
    return "err"
  }
  if (t.startsWith("·") || t.startsWith("│")) return "dim"
  return "plain"
}

function appendLine(raw: string, forcedKind?: LineKind) {
  const clean = stripAnsi(raw)
  // Filtrar frames de animación de banner si aparecieran por stdout
  if (/^[█▀▄\s]+$/.test(clean) && clean.trim().length > 0) return
  if (clean.includes("Pulsa Enter para cerrar")) return

  const kind = forcedKind ?? classifyLine(clean)
  const next = [...termLines.get(), { id: ++lineSeq, text: clean || " ", kind }]
  if (next.length > 400) next.splice(0, next.length - 400)
  setTermLines(next)

  GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
    const adj = scrollRef?.get_vadjustment()
    if (adj) adj.set_value(adj.get_upper())
    return GLib.SOURCE_REMOVE
  })
}

function stopClock() {
  if (clockTimer !== null) {
    GLib.source_remove(clockTimer)
    clockTimer = null
  }
}

function startClock() {
  stopClock()
  setElapsedSec(0)
  clockTimer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 1, () => {
    setElapsedSec(elapsedSec.get() + 1)
    return GLib.SOURCE_CONTINUE
  })
}

function stopRunningProc() {
  if (activeProc) {
    try {
      activeProc.force_exit()
    } catch {}
    activeProc = null
  }
  stopClock()
}

export async function runCheckOnly() {
  if (runPhase.get() === "running") return
  setRunPhase("checking")
  appendLine("$ git ls-remote origin refs/heads/main", "cmd")
  const hasUpd = await checkRemoteUpdate(true)
  const st = updateStatus.get()
  if (hasUpd) {
    appendLine(
      `! Actualización disponible: ${st.localSha || "local"} → ${st.remoteSha} (origin/main)`,
      "warn",
    )
  } else if (st.remoteSha) {
    appendLine(
      `✓ Estás en la última versión de MacDots (${st.localSha || st.remoteSha} · origin/main)`,
      "ok",
    )
  } else {
    appendLine(
      "! No se pudo contactar con origin/main (sin conexión o timeout).",
      "warn",
    )
  }
  setRunPhase("idle")
}

export function runNativeUpdate() {
  if (runPhase.get() === "running") return
  stopRunningProc()
  setRunPhase("running")
  startClock()

  const user = GLib.get_user_name()
  const binPath = `${PROJECT_DIR}/target/release/instalador`
  const hasBin = GLib.file_test(binPath, GLib.FileTest.IS_EXECUTABLE)
  const cmdDisplay = hasBin
    ? `./target/release/instalador --actualizar --repo "${PROJECT_DIR}"`
    : `./actualizar.sh`

  appendLine(`$ ${user}@macdots · ${cmdDisplay}`, "cmd")

  try {
    const launcher = new Gio.SubprocessLauncher({
      flags: Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_MERGE,
    })
    launcher.set_cwd(PROJECT_DIR)
    launcher.setenv("NO_COLOR", "1", true)
    launcher.setenv("TERM", "dumb", true)
    launcher.setenv("MACDOTS_NONINTERACTIVE", "1", true)

    const argv = hasBin
      ? [binPath, "--actualizar", "--repo", PROJECT_DIR]
      : ["sh", `${PROJECT_DIR}/actualizar.sh`]

    const proc = launcher.spawnv(argv)
    activeProc = proc

    const stdout = proc.get_stdout_pipe()
    if (stdout) {
      const stream = new Gio.DataInputStream({ base_stream: stdout })
      const readNext = () => {
        stream.read_line_async(GLib.PRIORITY_DEFAULT, null, (_s, res) => {
          try {
            const [lineBytes] = stream.read_line_finish(res)
            if (lineBytes !== null) {
              const decoded = new TextDecoder().decode(lineBytes)
              appendLine(decoded)
              readNext()
            }
          } catch {}
        })
      }
      readNext()
    }

    proc.wait_check_async(null, (_p, res) => {
      stopClock()
      activeProc = null
      try {
        proc.wait_check_finish(res)
        appendLine("✓ Actualización completada correctamente.", "ok")
        setRunPhase("done")
        checkRemoteUpdate(true).catch(() => {})
      } catch (e) {
        appendLine(`✗ Proceso finalizado con error: ${String(e)}`, "err")
        setRunPhase("error")
      }
    })
  } catch (e) {
    stopClock()
    appendLine(`✗ No se pudo lanzar el actualizador: ${String(e)}`, "err")
    setRunPhase("error")
  }
}

export function setUpdaterMonitor(monitor: Gdk.Monitor) {
  if (updaterWin) updaterWin.gdkmonitor = monitor
}

export function openUpdaterModal(autoStart = false) {
  if (activeModule.get()) closeAllModules()
  if (termLines.get().length === 0) {
    appendLine(
      `› MacDots Updater · repo: ${PROJECT_DIR} · remoto: origin/main`,
      "dim",
    )
  }
  setUpdaterVisible(true)
  updaterWin?.present()

  if (autoStart) {
    runNativeUpdate()
  } else if (runPhase.get() === "idle") {
    runCheckOnly().catch(() => {})
  }
}

export function closeUpdaterModal() {
  stopRunningProc()
  setUpdaterVisible(false)
  if (runPhase.get() === "running") setRunPhase("idle")
}

export function UpdaterModal(monitor: Gdk.Monitor) {
  const phaseLabel = runPhase((p) => {
    switch (p) {
      case "checking":
        return "Comprobando remoto..."
      case "running":
        return "Actualizando..."
      case "done":
        return "Actualizado"
      case "error":
        return "Error"
      default:
        return "Listo"
    }
  })

  const phaseDotCls = runPhase((p) => {
    if (p === "done") return ["upd-dot", "ok"]
    if (p === "error") return ["upd-dot", "err"]
    if (p === "running" || p === "checking") return ["upd-dot", "busy"]
    return ["upd-dot"]
  })

  return (
    <window
      name="updater-modal"
      namespace="typetest-updater"
      cssClasses={["modal-backdrop"]}
      gdkmonitor={monitor}
      application={app}
      visible={updaterVisible}
      layer={Astal.Layer.OVERLAY}
      keymode={Astal.Keymode.EXCLUSIVE}
      exclusivity={Astal.Exclusivity.IGNORE}
      anchor={
        Astal.WindowAnchor.TOP |
        Astal.WindowAnchor.BOTTOM |
        Astal.WindowAnchor.LEFT |
        Astal.WindowAnchor.RIGHT
      }
      $={(win: Astal.Window) => {
        updaterWin = win
        const kc = new Gtk.EventControllerKey()
        kc.connect("key-pressed", (_c, keyval) => {
          if (keyval === Gdk.KEY_Escape) {
            closeUpdaterModal()
            return true
          }
          return false
        })
        win.add_controller(kc)
      }}
    >
      <Gtk.Overlay hexpand vexpand>
        <box
          hexpand
          vexpand
          $={(bg: Gtk.Box) => {
            const click = new Gtk.GestureClick()
            click.connect("released", () => closeUpdaterModal())
            bg.add_controller(click)
          }}
        />

        <box
          $type="overlay"
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
          orientation={Gtk.Orientation.VERTICAL}
          cssClasses={["upd-window"]}
          widthRequest={820}
          heightRequest={600}
          overflow={Gtk.Overflow.HIDDEN}
        >
          {/* Barra superior nativa */}
          <centerbox cssClasses={["upd-topbar"]}>
            <box $type="start" spacing={10} valign={Gtk.Align.CENTER}>
              <box cssClasses={phaseDotCls} valign={Gtk.Align.CENTER} />
              <label
                cssClasses={["upd-title"]}
                label="Actualizador de MacDots"
              />
              <label
                cssClasses={["upd-branch-pill"]}
                label={updateStatus((u) =>
                  u.localSha ? `origin/main · ${u.localSha}` : "origin/main",
                )}
              />
            </box>
            <box $type="end" spacing={10} valign={Gtk.Align.CENTER}>
              <label cssClasses={["upd-status-txt"]} label={phaseLabel} />
              <button
                cssClasses={["set-close-btn"]}
                tooltipText="Cerrar (Esc)"
                onClicked={() => closeUpdaterModal()}
              >
                <label label="×" />
              </button>
            </box>
          </centerbox>

          {/* Hero ASCII 3D estilo terminal */}
          <box cssClasses={["upd-hero"]} orientation={Gtk.Orientation.VERTICAL}>
            <MacAscii3D
              active={updaterVisible}
              height={116}
              cols={54}
              rows={20}
              subtitle="MACDOTS · ACTUALIZACIÓN INTELIGENTE"
            />
          </box>

          {/* Consola terminal nativa embebida */}
          <box
            cssClasses={["upd-term-frame"]}
            orientation={Gtk.Orientation.VERTICAL}
            vexpand
            hexpand
          >
            <centerbox cssClasses={["upd-term-bar"]}>
              <label
                $type="start"
                cssClasses={["upd-term-prompt"]}
                label={`${GLib.get_user_name()}@macdots — consola`}
              />
              <label
                $type="end"
                cssClasses={["upd-term-meta"]}
                label={elapsedSec((s) => (s > 0 ? `${s}s` : "zsh / rust-core"))}
              />
            </centerbox>

            <Gtk.ScrolledWindow
              hscrollbarPolicy={Gtk.PolicyType.AUTOMATIC}
              vscrollbarPolicy={Gtk.PolicyType.AUTOMATIC}
              propagateNaturalWidth={false}
              propagateNaturalHeight={false}
              vexpand
              hexpand
              $={(sw: Gtk.ScrolledWindow) => {
                scrollRef = sw
              }}
            >
              <box
                orientation={Gtk.Orientation.VERTICAL}
                cssClasses={["upd-term-body"]}
                spacing={2}
              >
                <For each={termLines} id={(l) => l.id}>
                  {(line: TermLine) => (
                    <label
                      cssClasses={["upd-line", `upd-${line.kind}`]}
                      xalign={0}
                      selectable
                      wrap
                      wrapMode={Pango.WrapMode.CHAR}
                      label={line.text}
                    />
                  )}
                </For>
              </box>
            </Gtk.ScrolledWindow>
          </box>

          {/* Pie de acciones */}
          <centerbox cssClasses={["upd-footer"]}>
            <box $type="start" spacing={8}>
              <button
                cssClasses={["set-btn"]}
                sensitive={runPhase((p) => p !== "running")}
                onClicked={() => {
                  setTermLines([])
                  runCheckOnly().catch(() => {})
                }}
              >
                <label label="Comprobar remoto" />
              </button>
              <button
                cssClasses={["set-btn"]}
                onClicked={() => setTermLines([])}
              >
                <label label="Limpiar consola" />
              </button>
            </box>
            <box $type="end" spacing={8}>
              <button
                cssClasses={["set-btn"]}
                onClicked={() => closeUpdaterModal()}
              >
                <label label="Cerrar" />
              </button>
              <button
                cssClasses={["set-btn-primary"]}
                sensitive={runPhase((p) => p !== "running")}
                onClicked={() => runNativeUpdate()}
              >
                <label
                  label={runPhase((p) =>
                    p === "running"
                      ? "Actualizando..."
                      : p === "done"
                        ? "Sincronizar de nuevo"
                        : "Actualizar ahora",
                  )}
                />
              </button>
            </box>
          </centerbox>
        </box>
      </Gtk.Overlay>
    </window>
  )
}
