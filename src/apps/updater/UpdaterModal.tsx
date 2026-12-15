import { restartShell, tx } from "../../i18n"
import { fit } from "../../services/fit"
import GLib from "gi://GLib"
import Gio from "gi://Gio"
import Pango from "gi://Pango"
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { For, createComputed, createState, createRoot } from "ags"
import { PROJECT_DIR, activeModule, closeAllModules } from "../../services/state"
import { checkRemoteUpdate, getLocalHeadSha, updateStatus, updateUnfinished } from "../../services/updater"
import { feed, finish, fraction, start } from "./progress"
import { createTerminal, hasTerminal, runInTerminal } from "./terminal"
import type { Progress, Step, StepState } from "./progress"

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
let terminal: any = null

// Lo que se ve: pasos con su estado. El registro crudo queda en otra pestaña.
const [progress, setProgress] = createState<Progress>({ steps: [], activity: "", totals: null, blank: false })
const [showLog, setShowLog] = createState(false)

// ── Contraseña ───────────────────────────────────────────────────────────
// Solo se pide mientras actualiza: ningún otro proceso puede abrir este cuadro.
const [asking, setAsking] = createState(false)
let answer: ((value: string) => void) | null = null
let secret = ""
let secretSentAt = 0

export function askPassword(reply: (value: string) => void) {
  if (runPhase.get() !== "running") return reply("-")
  // Volver a pedirla enseguida significa que no era correcta.
  const wrong = secretSentAt > 0 && Date.now() - secretSentAt < 8000
  if (secret && !wrong) {
    secretSentAt = Date.now()
    return reply(secret)
  }
  answer?.("-")
  answer = reply
  secret = ""
  openUpdaterModal(false)
  setAsking(true)
}

function givePassword(value: string) {
  setAsking(false)
  secret = value
  secretSentAt = value ? Date.now() : 0
  const reply = answer
  answer = null
  reply?.(value || "-")
}

function forgetPassword() {
  if (answer) givePassword("")
  secret = ""
  secretSentAt = 0
}

// La ventana se construye al abrirla por primera vez: menos memoria y arranque.
function ensureWindow() {
  const monitor = app.get_monitors()[0]
  if (!updaterWin && monitor) createRoot(() => UpdaterModal(monitor))
}

let activeProc: Gio.Subprocess | null = null
let clockTimer: number | null = null
let lineSeq = 0
let runSeq = 0

// Sigue la última línea solo si ya estabas abajo: subir a leer no se deshace.
function follow(sw: Gtk.ScrolledWindow) {
  const adj = sw.get_vadjustment()
  let atBottom = true
  adj.connect("value-changed", () => {
    atBottom = adj.get_value() >= adj.get_upper() - adj.get_page_size() - 40
  })
  adj.connect("changed", () => {
    if (adj.get_upper() <= adj.get_page_size()) atBottom = true
    // En reposo: al cambiar, GTK todavía está colocando las filas.
    if (atBottom)
      GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
        adj.set_value(adj.get_upper() - adj.get_page_size())
        return GLib.SOURCE_REMOVE
      })
  })
}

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
    t.startsWith("Update") ||
    t.startsWith("Enlaces") ||
    t.startsWith("Links") ||
    t.startsWith("MAC ·")
  ) {
    return "phase"
  }
  if (t.startsWith("✓") || /\sok\s/i.test(t) || t.includes("Todo listo") || t.includes("All done")) {
    return "ok"
  }
  if (t.startsWith("!") || t.startsWith("⚠") || /aviso|warning/.test(t)) {
    return "warn"
  }
  if (
    t.startsWith("✗") ||
    t.toLowerCase().startsWith("error") ||
    /fallo|failed/.test(t)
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
  if (/Pulsa Enter para cerrar|Press Enter to close/.test(clean)) return

  const kind = forcedKind ?? classifyLine(clean)
  const next = [...termLines.get(), { id: ++lineSeq, text: clean || " ", kind }]
  if (next.length > 400) next.splice(0, next.length - 400)
  setTermLines(next)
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
  const hasUpd = await checkRemoteUpdate()
  const st = updateStatus.get()
  if (hasUpd) {
    appendLine(
      tx("! Actualización disponible: {0} → {1} (origin/main)", st.localSha || "local", st.remoteSha),
      "warn",
    )
  } else if (hasUpd === false) {
    appendLine(
      tx("✓ Estás en la última versión de MacDots ({0} · origin/main)", st.localSha || st.remoteSha),
      "ok",
    )
  } else {
    appendLine(
      tx("! No se pudo contactar con origin/main (sin conexión o timeout)."),
      "warn",
    )
  }
  setRunPhase("idle")
}

export function runNativeUpdate() {
  if (runPhase.get() === "running") return
  stopRunningProc()
  const myRun = ++runSeq
  setRunPhase("running")
  setTermLines([])
  setProgress(start(tx("Descargando la versión nueva")))
  startClock()

  const now = new Date()
  const hhmmss = `${String(now.getHours()).padStart(2, "0")}:${String(
    now.getMinutes(),
  ).padStart(2, "0")}:${String(now.getSeconds()).padStart(2, "0")}`
  const user = GLib.get_user_name()
  const cmdDisplay = `./actualizar.sh`

  appendLine(tx("$ [{0}] {1}@macdots · {2}", hhmmss, user, cmdDisplay), "cmd")

  const before = getLocalHeadSha()
  const conclude = (procOk: boolean, procErr: string) => {
    stopClock()
    activeProc = null
    forgetPassword()
    setProgress(finish(progress.get(), !procOk))
    if (procOk) {
      appendLine(tx("✓ Sincronización completada correctamente."), "ok")
      setRunPhase("done")
      checkRemoteUpdate().catch(() => {})
      // La barra en marcha es la de antes: sin reiniciarla parece que no cambió nada.
      void Promise.all([before, getLocalHeadSha()]).then(([old, now]) => {
        if (old === now) return
        appendLine(tx("La barra se reinicia para mostrar la versión nueva"), "ok")
        GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 3, () => {
          restartShell()
          return GLib.SOURCE_REMOVE
        })
      })
    } else {
      appendLine(tx("✗ Proceso finalizado con error: {0}", procErr), "err")
      setRunPhase("error")
    }
  }
  const receive = (line: string) => {
    appendLine(line)
    setProgress(feed(progress.get(), stripAnsi(line)))
  }

  try {
    if (terminal) {
      runInTerminal(terminal, PROJECT_DIR, (line) => myRun === runSeq && receive(line), (code) => {
        if (myRun === runSeq) conclude(code === 0, `exit ${code}`)
      })
      return
    }

    const launcher = new Gio.SubprocessLauncher({
      flags: Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_MERGE,
    })
    launcher.set_cwd(PROJECT_DIR)
    launcher.setenv("DOTFILES_REPO", PROJECT_DIR, true)
    launcher.setenv("NO_COLOR", "1", true)
    launcher.setenv("TERM", "dumb", true)
    launcher.setenv("MACDOTS_NONINTERACTIVE", "1", true)
    launcher.setenv("MACDOTS_GUI", "1", true)
    // Sin terminal nadie puede contestar: que falle y pruebe el repositorio oficial.
    launcher.setenv("GIT_TERMINAL_PROMPT", "0", true)
    launcher.setenv("GIT_SSH_COMMAND", "ssh -o BatchMode=yes", true)

    const proc = launcher.spawnv(["sh", `${PROJECT_DIR}/actualizar.sh`])
    activeProc = proc

    let streamDone = false
    let procDone = false
    let procOk = false
    let procErr = ""

    const maybeFinish = () => {
      if (streamDone && procDone && myRun === runSeq) conclude(procOk, procErr)
    }

    const stdout = proc.get_stdout_pipe()
    if (stdout) {
      const stream = new Gio.DataInputStream({ base_stream: stdout })
      const readNext = () => {
        stream.read_line_async(GLib.PRIORITY_DEFAULT, null, (_s, res) => {
          if (myRun !== runSeq) return
          try {
            const [lineBytes] = stream.read_line_finish(res)
            if (lineBytes !== null) {
              receive(new TextDecoder().decode(lineBytes))
              readNext()
              return
            }
          } catch {}
          streamDone = true
          maybeFinish()
        })
      }
      readNext()
    } else {
      streamDone = true
    }

    proc.wait_check_async(null, (_p, res) => {
      if (myRun !== runSeq) return
      try {
        proc.wait_check_finish(res)
        procOk = true
      } catch (e) {
        procOk = false
        procErr = String(e)
      }
      procDone = true
      maybeFinish()
    })
  } catch (e) {
    stopClock()
    appendLine(tx("✗ No se pudo lanzar el actualizador: {0}", String(e)), "err")
    setRunPhase("error")
  }
}

const ICONS: Record<Exclude<StepState, "run">, string> = {
  ok: "object-select-symbolic",
  warn: "dialog-warning-symbolic",
  err: "dialog-error-symbolic",
}

function StepRow({ step }: { step: Step }) {
  return (
    <box spacing={12} cssClasses={["upd-step", `upd-step-${step.state}`]}>
      {step.state === "run" ? (
        <Gtk.Spinner spinning valign={Gtk.Align.START} />
      ) : (
        <image iconName={ICONS[step.state]} valign={Gtk.Align.START} />
      )}
      <box orientation={Gtk.Orientation.VERTICAL} spacing={3} hexpand>
        <label cssClasses={["upd-step-title"]} xalign={0} label={step.title} />
        <box orientation={Gtk.Orientation.VERTICAL} spacing={2}>
          {step.notes.map((n) => (
            <label
              cssClasses={n.bad ? ["upd-note", "bad"] : ["upd-note"]}
              xalign={0}
              wrap
              wrapMode={Pango.WrapMode.WORD_CHAR}
              selectable
              label={n.text}
            />
          ))}
        </box>
      </box>
      <label cssClasses={["upd-step-count"]} valign={Gtk.Align.START} label={step.done ? `${step.done} ✓` : ""} />
    </box>
  )
}

const headline = createComputed([runPhase, progress, updateStatus], (phase, p, u) => {
  if (phase === "checking") return tx("Comprobando remoto...")
  if (phase === "running") return p.steps.at(-1)?.title ?? tx("Actualizando...")
  if (phase === "error") return tx("La actualización falló")
  if (phase === "done") return p.totals?.fail ? tx("Terminada con fallos") : tx("Actualización terminada")
  if (updateUnfinished()) return tx("La actualización quedó a medias")
  if (u.available) return tx("Actualización disponible ({0})", u.remoteSha)
  return u.checkedAt ? tx("Estás al día") : tx("Listo para actualizar")
})

const detail = createComputed([runPhase, progress], (phase, p) => {
  if (phase === "running") return p.activity
  if (p.totals) return tx("{0} correctos · {1} avisos · {2} fallos", p.totals.ok, p.totals.warn, p.totals.fail)
  if (updateUnfinished()) return tx("Al actualizar sigue por donde se quedó")
  return tx("Descarga lo último e instala lo que falte.")
})

const badge = createComputed([runPhase, progress, updateStatus], (phase, p, u) => {
  if (phase === "error" || (phase === "done" && p.totals?.fail)) return "dialog-error-symbolic"
  if (phase === "done") return "object-select-symbolic"
  if (updateUnfinished()) return "dialog-warning-symbolic"
  if (u.available) return "software-update-available-symbolic"
  return "view-refresh-symbolic"
})

export function setUpdaterMonitor(monitor: Gdk.Monitor) {
  if (updaterWin) updaterWin.gdkmonitor = monitor
}

export function openUpdaterModal(autoStart = false) {
  ensureWindow()
  if (activeModule.get()) closeAllModules()
  if (termLines.get().length === 0) {
    appendLine(
      tx("› MacDots Updater · repo: {0} · remoto: origin/main", PROJECT_DIR),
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
  // Un clic fuera no corta una actualización a medias: sigue por detrás.
  if (runPhase.get() !== "running") {
    runSeq++
    stopRunningProc()
  }
  setUpdaterVisible(false)
}

export function UpdaterModal(monitor: Gdk.Monitor) {
  const size = fit(monitor, 820, 600)
  const phaseLabel = runPhase((p) => {
    switch (p) {
      case "checking":
        return tx("Comprobando remoto...")
      case "running":
        return tx("Actualizando...")
      case "done":
        return tx("Actualizado")
      case "error":
        return tx("Error")
      default:
        return tx("Listo")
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
      cssClasses={["TransparentWindow"]}
      gdkmonitor={monitor}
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
        app.add_window(win)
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
        <button
          hexpand
          vexpand
          cssClasses={["backdrop"]}
          onClicked={() => closeUpdaterModal()}
        />

        <box
          $type="overlay"
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
          orientation={Gtk.Orientation.VERTICAL}
          cssClasses={["upd-window"]}
          widthRequest={size.width}
          heightRequest={size.height}
          overflow={Gtk.Overflow.HIDDEN}
        >
          {/* Barra superior nativa */}
          <centerbox cssClasses={["upd-topbar"]}>
            <box $type="start" spacing={10} valign={Gtk.Align.CENTER}>
              <box cssClasses={phaseDotCls} valign={Gtk.Align.CENTER} />
              <label
                cssClasses={["upd-title"]}
                label={tx("Actualizador de MacDots")}
              />
              <label
                cssClasses={["upd-branch-pill"]}
                label={updateStatus((u) =>
                  u.localSha ? tx("origin/main · {0}", u.localSha) : "origin/main",
                )}
              />
            </box>
            <box $type="end" spacing={10} valign={Gtk.Align.CENTER}>
              <label cssClasses={["upd-status-txt"]} label={phaseLabel} />
              <button
                cssClasses={["set-close-btn"]}
                tooltipText={tx("Cerrar (Esc)")}
                onClicked={() => closeUpdaterModal()}
              >
                <label label="×" />
              </button>
            </box>
          </centerbox>

          {/* Resumen: qué está pasando y cuánto queda */}
          <box spacing={16} cssClasses={["upd-summary"]}>
            <box cssClasses={runPhase((p) => ["upd-badge", p])} valign={Gtk.Align.CENTER} hexpand={false}>
              <image iconName={badge} pixelSize={26} widthRequest={56} />
            </box>
            <box orientation={Gtk.Orientation.VERTICAL} spacing={5} hexpand valign={Gtk.Align.CENTER}>
              <label cssClasses={["upd-headline"]} xalign={0} ellipsize={Pango.EllipsizeMode.END} label={headline} />
              <label cssClasses={["upd-detail"]} xalign={0} ellipsize={Pango.EllipsizeMode.MIDDLE} maxWidthChars={70} label={detail} />
              <Gtk.ProgressBar
                cssClasses={["upd-bar"]}
                visible={runPhase((p) => p === "running" || p === "done" || p === "error")}
                fraction={createComputed([progress, runPhase], (p, phase) => fraction(p, phase === "running"))}
              />
            </box>
            <label cssClasses={["upd-time"]} valign={Gtk.Align.START} label={elapsedSec((t) => (t > 0 ? `${t}s` : ""))} />
          </box>

          <box spacing={6} cssClasses={["upd-tabs"]}>
            <button cssClasses={showLog((l) => (l ? ["upd-tab"] : ["upd-tab", "active"]))} onClicked={() => setShowLog(false)}>
              <label label={tx("Pasos")} />
            </button>
            <button cssClasses={showLog((l) => (l ? ["upd-tab", "active"] : ["upd-tab"]))} onClicked={() => setShowLog(true)}>
              <label label={hasTerminal() ? "Terminal" : tx("Registro")} />
            </button>
            <box hexpand />
            <button
              cssClasses={["upd-tab"]}
              visible={showLog}
              onClicked={(btn: Gtk.Button) =>
                btn.get_clipboard().set_content(
                  Gdk.ContentProvider.new_for_value(termLines.get().map((l) => l.text).join("\n")),
                )
              }
            >
              <label label={tx("Copiar registro")} />
            </button>
          </box>

          {/* La terminal queda debajo, invisible: oculta del todo GTK no la
              actualiza y no se vería que está pidiendo la contraseña. */}
          <Gtk.Overlay vexpand>
          <box cssClasses={["upd-term-frame"]} orientation={Gtk.Orientation.VERTICAL} opacity={showLog((l) => (l ? 1 : 0))} canTarget={showLog}>
            {hasTerminal() ? (
              <Gtk.ScrolledWindow
                vexpand
                hexpand
                cssClasses={["upd-vte"]}
                $={(sw: Gtk.ScrolledWindow) => {
                  terminal = createTerminal(() => {
                    setShowLog(true)
                    terminal.grab_focus()
                  })
                  sw.set_child(terminal)
                }}
              />
            ) : (
            <Gtk.ScrolledWindow
              vexpand
              hexpand
              $={follow}
            >
              <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["upd-term-body"]} spacing={2}>
                <For each={termLines} id={(l) => l.id}>
                  {(line: TermLine) => (
                    <label
                      cssClasses={["upd-line", `upd-${line.kind}`]}
                      xalign={0}
                      selectable
                      wrap
                      wrapMode={Pango.WrapMode.WORD_CHAR}
                      label={line.text}
                    />
                  )}
                </For>
              </box>
            </Gtk.ScrolledWindow>
            )}
          </box>

          <Gtk.ScrolledWindow
            $type="overlay"
            cssClasses={["upd-steps"]}
            visible={showLog((l) => !l)}
            hscrollbarPolicy={Gtk.PolicyType.NEVER}
            $={follow}
          >
            <box orientation={Gtk.Orientation.VERTICAL} spacing={4} valign={Gtk.Align.START}>
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={6}
                cssClasses={["upd-empty"]}
                halign={Gtk.Align.CENTER}
                visible={progress((p) => p.steps.length === 0)}
              >
                <label cssClasses={["upd-empty-title"]} label={tx("Aquí verás cada paso de la actualización")} />
                <label
                  cssClasses={["upd-empty-sub"]}
                  wrap
                  justify={Gtk.Justification.CENTER}
                  maxWidthChars={52}
                  label={tx("Pulsa «Actualizar ahora» para descargar la última versión. Tu configuración y tus archivos se conservan.")}
                />
              </box>
              <For each={progress((p) => p.steps)} id={(x: Step) => `${x.id}:${x.state}:${x.done}:${x.notes.length}`}>
                {(step: Step) => <StepRow step={step} />}
              </For>
            </box>
          </Gtk.ScrolledWindow>
          </Gtk.Overlay>

          <box
            cssClasses={["upd-pass"]}
            orientation={Gtk.Orientation.VERTICAL}
            spacing={6}
            visible={asking}
          >
            <label xalign={0} label={tx("Escribe tu contraseña para instalar lo que falta")} />
            <box spacing={8}>
              <Gtk.PasswordEntry
                hexpand
                showPeekIcon
                cssClasses={["set-entry"]}
                $={(e: Gtk.PasswordEntry) => {
                  const send = () => {
                    const value = e.text
                    e.set_text("")
                    givePassword(value)
                  }
                  e.connect("activate", send)
                  asking.subscribe(() => asking.get() && e.grab_focus())
                }}
              />
              <button cssClasses={["set-btn"]} onClicked={() => givePassword("")}>
                <label label={tx("Omitir")} />
              </button>
            </box>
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
                <label label={tx("Comprobar remoto")} />
              </button>
              <button
                cssClasses={["set-btn"]}
                onClicked={() => {
                  setTermLines([])
                  setProgress({ steps: [], activity: "", totals: null, blank: false })
                }}
              >
                <label label={tx("Limpiar consola")} />
              </button>
            </box>
            <box $type="end" spacing={8}>
              <button
                cssClasses={["set-btn"]}
                onClicked={() => closeUpdaterModal()}
              >
                <label label={tx("Cerrar")} />
              </button>
              <button
                cssClasses={["set-btn", "primary"]}
                sensitive={runPhase((p) => p !== "running")}
                onClicked={() => runNativeUpdate()}
              >
                <label
                  label={runPhase((p) =>
                    p === "running"
                      ? tx("Actualizando...")
                      : p === "done"
                        ? tx("Sincronizar de nuevo")
                        : tx("Actualizar ahora"),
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
