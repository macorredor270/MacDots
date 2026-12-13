import { tx } from "../i18n"
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { For, createState, createRoot } from "ags"
import { execAsync, subprocess, Process } from "ags/process"
import Pango from "gi://Pango"
import { CORE_BIN } from "../services/state"

export interface ProcRow {
  pid: number
  name: string
  cmd: string
  user: string
  state: string
  threads: number
  cpu: number
  mem_mb: number
}

interface ProcsSnapshot {
  cpu_total: number
  cores: number[]
  mem_total_mb: number
  mem_used_mb: number
  mem_cached_mb: number
  mem_avail_mb: number
  swap_total_mb: number
  swap_used_mb: number
  proc_count: number
  procs: ProcRow[]
}

type SortKey = "cpu" | "mem" | "pid" | "name"

export const [tmVisible, setTmVisible] = createState(false)
const [cpuTotal, setCpuTotal] = createState(0)
const [coresPct, setCoresPct] = createState<number[]>([])
const [memInfo, setMemInfo] = createState({
  totalGb: 0,
  usedGb: 0,
  cachedGb: 0,
  swapUsedGb: 0,
  swapTotalGb: 0,
  pct: 0,
})
const [procCount, setProcCount] = createState(0)
const [rawProcs, setRawProcs] = createState<ProcRow[]>([])
const [shownProcs, setShownProcs] = createState<ProcRow[]>([])
const [searchText, setSearchText] = createState("")
const [sortKey, setSortKey] = createState<SortKey>("cpu")
const [selectedPid, setSelectedPid] = createState<number | null>(null)
const [signalMsg, setSignalMsg] = createState("")

const cpuHistory: number[] = Array(60).fill(0)
let tmWin: Astal.Window | null = null

// La ventana se construye al abrirla por primera vez: menos memoria y arranque.
function ensureWindow() {
  const monitor = app.get_monitors()[0]
  if (!tmWin && monitor) createRoot(() => TaskManager(monitor))
}

let graphArea: Gtk.DrawingArea | null = null
let procSub: Process | null = null

export function setTaskManagerMonitor(monitor: Gdk.Monitor) {
  if (tmWin) tmWin.gdkmonitor = monitor
}

function recomputeProcs() {
  const q = searchText.get().trim().toLowerCase()
  const key = sortKey.get()
  const filtered = q
    ? rawProcs
        .get()
        .filter(
          (p) =>
            p.name.toLowerCase().includes(q) ||
            p.cmd.toLowerCase().includes(q) ||
            String(p.pid).includes(q) ||
            p.user.toLowerCase().includes(q),
        )
    : [...rawProcs.get()]

  filtered.sort((a, b) => {
    if (key === "mem") return b.mem_mb - a.mem_mb
    if (key === "pid") return a.pid - b.pid
    if (key === "name") return a.name.localeCompare(b.name)
    return b.cpu - a.cpu || b.mem_mb - a.mem_mb
  })
  setShownProcs(filtered.slice(0, 60))
}

function startProcsStream() {
  if (procSub) return
  try {
    procSub = subprocess([CORE_BIN, "--procs"], (line) => {
      try {
        const snap = JSON.parse(line) as ProcsSnapshot
        setCpuTotal(snap.cpu_total)
        setCoresPct(snap.cores ?? [])
        cpuHistory.push(snap.cpu_total)
        if (cpuHistory.length > 60) cpuHistory.shift()
        graphArea?.queue_draw()

        const totalGb = snap.mem_total_mb / 1024
        const usedGb = snap.mem_used_mb / 1024
        const cachedGb = snap.mem_cached_mb / 1024
        const swapUsedGb = snap.swap_used_mb / 1024
        const swapTotalGb = snap.swap_total_mb / 1024
        const pct =
          snap.mem_total_mb > 0
            ? Math.round((snap.mem_used_mb / snap.mem_total_mb) * 100)
            : 0
        setMemInfo({ totalGb, usedGb, cachedGb, swapUsedGb, swapTotalGb, pct })
        setProcCount(snap.proc_count)
        setRawProcs(snap.procs ?? [])
        recomputeProcs()
      } catch {}
    })
  } catch {}
}

function stopProcsStream() {
  if (procSub) {
    try {
      procSub.kill()
    } catch {}
    procSub = null
  }
  setRawProcs([])
  setShownProcs([])
  setSelectedPid(null)
  setSignalMsg("")
}

export function openTaskManager() {
  ensureWindow()
  setTmVisible(true)
  setSignalMsg("")
  startProcsStream()
}

export function closeTaskManager() {
  setTmVisible(false)
  stopProcsStream()
}

export function toggleTaskManager() {
  if (tmVisible.get()) closeTaskManager()
  else openTaskManager()
}

function sendSignalToSelected(sig: "TERM" | "KILL" | "STOP" | "CONT") {
  const pid = selectedPid.get()
  if (pid === null) return
  execAsync(["kill", `-${sig}`, String(pid)])
    .then(() => setSignalMsg(tx("Señal SIG{0} enviada a PID {1}", sig, pid)))
    .catch(() =>
      setSignalMsg(tx("No se pudo enviar SIG{0} a PID {1} (permisos)", sig, pid)),
    )
}

function fmtMem(mb: number): string {
  if (mb >= 1024) return `${(mb / 1024).toFixed(2)} GiB`
  return `${mb.toFixed(1)} MiB`
}

export function TaskManager(monitor: Gdk.Monitor) {
  return (
    <window
      name="typetest-taskmanager"
      namespace="typetest-taskmanager"
      cssClasses={["TransparentWindow"]}
      gdkmonitor={monitor}
      exclusivity={Astal.Exclusivity.IGNORE}
      layer={Astal.Layer.OVERLAY}
      anchor={
        Astal.WindowAnchor.TOP |
        Astal.WindowAnchor.BOTTOM |
        Astal.WindowAnchor.LEFT |
        Astal.WindowAnchor.RIGHT
      }
      keymode={Astal.Keymode.ON_DEMAND}
      visible={tmVisible}
      $={(self: Astal.Window) => {
        tmWin = self
        app.add_window(self)
        self.connect("destroy", () => {
          stopProcsStream()
          if (tmWin === self) tmWin = null
        })
      }}
    >
      <Gtk.EventControllerKey
        onKeyPressed={(_, keyval) => {
          if (keyval === Gdk.KEY_Escape) closeTaskManager()
        }}
      />
      <Gtk.Overlay hexpand vexpand>
        <button
          cssClasses={["backdrop"]}
          hexpand
          vexpand
          onClicked={() => closeTaskManager()}
        />

        <box
          $type="overlay"
          orientation={Gtk.Orientation.VERTICAL}
          cssClasses={["tm-card"]}
          widthRequest={1010}
          heightRequest={660}
          overflow={Gtk.Overflow.HIDDEN}
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
          spacing={14}
        >
          {/* Cabecera */}
          <centerbox cssClasses={["tm-header"]}>
            <box $type="start" spacing={10} valign={Gtk.Align.CENTER}>
              <label
                cssClasses={["set-page-title-plain"]}
                label={tx("Administrador de tareas")}
              />
              <label
                cssClasses={["set-val-pill"]}
                label={procCount((n) => tx("{0} procesos", n))}
              />
            </box>
            <button
              $type="end"
              cssClasses={["set-close-btn"]}
              tooltipText={tx("Cerrar (Esc)")}
              onClicked={() => closeTaskManager()}
            >
              <label label="×" />
            </button>
          </centerbox>

          {/* Fila superior de gráficas (CPU estilo btop + Memoria/Swap) */}
          <box spacing={12} homogeneous>
            <box
              orientation={Gtk.Orientation.VERTICAL}
              cssClasses={["tm-panel"]}
              spacing={8}
            >
              <centerbox>
                <label
                  $type="start"
                  cssClasses={["set-row-title"]}
                  label="CPU"
                />
                <label
                  $type="end"
                  cssClasses={["set-val-pill"]}
                  label={cpuTotal((v) => `${v.toFixed(1)}%`)}
                />
              </centerbox>
              <Gtk.DrawingArea
                heightRequest={76}
                hexpand
                $={(area: Gtk.DrawingArea) => {
                  graphArea = area
                  area.set_draw_func((_a, cr, w, h) => {
                    // Rejilla sutil
                    cr.setSourceRGBA(1, 1, 1, 0.06)
                    cr.setLineWidth(1)
                    for (let i = 1; i < 4; i++) {
                      const y = (h / 4) * i
                      cr.moveTo(0, y)
                      cr.lineTo(w, y)
                      cr.stroke()
                    }
                    // Área rellena + curva monocroma Geist
                    const n = cpuHistory.length
                    if (n < 2) return
                    const step = w / (n - 1)
                    cr.moveTo(0, h)
                    for (let i = 0; i < n; i++) {
                      const x = i * step
                      const y =
                        h - (Math.min(100, cpuHistory[i]) / 100) * (h - 6) - 2
                      cr.lineTo(x, y)
                    }
                    cr.lineTo(w, h)
                    cr.closePath()
                    cr.setSourceRGBA(0.93, 0.93, 0.93, 0.14)
                    cr.fill()

                    cr.setSourceRGBA(0.93, 0.93, 0.93, 0.92)
                    cr.setLineWidth(1.6)
                    for (let i = 0; i < n; i++) {
                      const x = i * step
                      const y =
                        h - (Math.min(100, cpuHistory[i]) / 100) * (h - 6) - 2
                      if (i === 0) cr.moveTo(x, y)
                      else cr.lineTo(x, y)
                    }
                    cr.stroke()
                  })
                }}
              />
              {/* Mini barras por núcleo */}
              <box spacing={4} homogeneous>
                <For
                  each={coresPct((arr) =>
                    arr.map((pct, idx) => ({ idx, pct })),
                  )}
                  id={(c) => `${c.idx}:${c.pct}`}
                >
                  {(c: { idx: number; pct: number }) => (
                    <Gtk.ProgressBar
                      cssClasses={["tm-core-bar"]}
                      fraction={Math.min(1, c.pct / 100)}
                      tooltipText={`Core ${c.idx}: ${c.pct}%`}
                    />
                  )}
                </For>
              </box>
            </box>

            <box
              orientation={Gtk.Orientation.VERTICAL}
              cssClasses={["tm-panel"]}
              spacing={10}
            >
              <centerbox>
                <label
                  $type="start"
                  cssClasses={["set-row-title"]}
                  label={tx("Memoria")}
                />
                <label
                  $type="end"
                  cssClasses={["set-val-pill"]}
                  label={memInfo(
                    (m) =>
                      `${m.usedGb.toFixed(1)} / ${m.totalGb.toFixed(1)} GiB (${m.pct}%)`,
                  )}
                />
              </centerbox>
              <Gtk.ProgressBar
                cssClasses={["tm-mem-bar"]}
                fraction={memInfo((m) => Math.min(1, m.pct / 100))}
              />
              <box spacing={16}>
                <box orientation={Gtk.Orientation.VERTICAL} spacing={2} hexpand>
                  <label
                    cssClasses={["set-row-desc"]}
                    xalign={0}
                    label={tx("Caché / Buffers")}
                  />
                  <label
                    cssClasses={["set-mono-val"]}
                    xalign={0}
                    label={memInfo((m) => `${m.cachedGb.toFixed(1)} GiB`)}
                  />
                </box>
                <box orientation={Gtk.Orientation.VERTICAL} spacing={2} hexpand>
                  <label
                    cssClasses={["set-row-desc"]}
                    xalign={0}
                    label={tx("Swap / Zram")}
                  />
                  <label
                    cssClasses={["set-mono-val"]}
                    xalign={0}
                    label={memInfo((m) =>
                      m.swapTotalGb > 0
                        ? `${m.swapUsedGb.toFixed(1)} / ${m.swapTotalGb.toFixed(1)} GiB`
                        : tx("Sin swap"),
                    )}
                  />
                </box>
              </box>
            </box>
          </box>

          {/* Barra de filtro y ordenación */}
          <box spacing={10}>
            <entry
              hexpand
              cssClasses={["set-entry"]}
              placeholderText={tx("Filtrar por proceso, PID, usuario o comando...")}
              $={(e: Gtk.Entry) => {
                e.connect("notify::text", () => {
                  setSearchText(e.text)
                  recomputeProcs()
                })
              }}
            />
            <box cssClasses={["set-segmented"]}>
              {(
                [
                  { id: "cpu", lbl: "CPU" },
                  { id: "mem", lbl: "RAM" },
                  { id: "pid", lbl: "PID" },
                  { id: "name", lbl: tx("Nombre") },
                ] as { id: SortKey; lbl: string }[]
              ).map((s) => (
                <button
                  cssClasses={sortKey((cur) =>
                    cur === s.id ? ["set-seg", "active"] : ["set-seg"],
                  )}
                  onClicked={() => {
                    setSortKey(s.id)
                    recomputeProcs()
                  }}
                >
                  <label label={s.lbl} />
                </button>
              ))}
            </box>
          </box>

          {/* Cabecera de tabla */}
          <box cssClasses={["tm-table-head"]} spacing={10}>
            <label
              cssClasses={["tm-col-pid"]}
              xalign={0}
              widthRequest={68}
              label="PID"
            />
            <label
              cssClasses={["tm-col-name"]}
              xalign={0}
              hexpand
              label={tx("Proceso")}
            />
            <label
              cssClasses={["tm-col-user"]}
              xalign={0}
              widthRequest={96}
              label={tx("Usuario")}
            />
            <label
              cssClasses={["tm-col-st"]}
              xalign={0}
              widthRequest={46}
              label={tx("Est")}
            />
            <label
              cssClasses={["tm-col-cpu"]}
              xalign={1}
              widthRequest={72}
              label="CPU %"
            />
            <label
              cssClasses={["tm-col-mem"]}
              xalign={1}
              widthRequest={96}
              label="RAM"
            />
          </box>

          {/* Lista de procesos */}
          <Gtk.ScrolledWindow
            hscrollbarPolicy={Gtk.PolicyType.NEVER}
            propagateNaturalWidth={false}
            propagateNaturalHeight={false}
            vexpand
            hexpand
          >
            <box orientation={Gtk.Orientation.VERTICAL} spacing={2}>
              <For each={shownProcs}>
                {(p: ProcRow) => (
                  <button
                    cssClasses={selectedPid((sel) =>
                      sel === p.pid ? ["tm-row", "active"] : ["tm-row"],
                    )}
                    tooltipText={p.cmd}
                    onClicked={() =>
                      setSelectedPid(selectedPid.get() === p.pid ? null : p.pid)
                    }
                  >
                    <box spacing={10}>
                      <label
                        cssClasses={["set-mono-val"]}
                        xalign={0}
                        widthRequest={68}
                        label={String(p.pid)}
                      />
                      <label
                        cssClasses={["tm-proc-name"]}
                        xalign={0}
                        hexpand
                        ellipsize={Pango.EllipsizeMode.END}
                        maxWidthChars={42}
                        label={p.name}
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        widthRequest={96}
                        ellipsize={Pango.EllipsizeMode.END}
                        label={p.user}
                      />
                      <label
                        cssClasses={["set-mono-val"]}
                        xalign={0}
                        widthRequest={46}
                        label={p.state}
                      />
                      <label
                        cssClasses={
                          p.cpu >= 50
                            ? ["set-mono-val", "warn"]
                            : ["set-mono-val"]
                        }
                        xalign={1}
                        widthRequest={72}
                        label={`${p.cpu.toFixed(1)}%`}
                      />
                      <label
                        cssClasses={["set-mono-val"]}
                        xalign={1}
                        widthRequest={96}
                        label={fmtMem(p.mem_mb)}
                      />
                    </box>
                  </button>
                )}
              </For>
            </box>
          </Gtk.ScrolledWindow>

          {/* Barra inferior de acciones POSIX */}
          <centerbox cssClasses={["tm-footer"]}>
            <label
              $type="start"
              cssClasses={["set-row-desc"]}
              label={signalMsg((m) =>
                m.length > 0
                  ? m
                  : selectedPid.get() !== null
                    ? tx("PID {0} seleccionado", selectedPid.get())
                    : tx("Selecciona un proceso para enviar señales"),
              )}
            />
            <box $type="end" spacing={8}>
              <button
                cssClasses={["set-btn"]}
                sensitive={selectedPid((s) => s !== null)}
                onClicked={() => sendSignalToSelected("STOP")}
              >
                <label label={tx("Pausar")} />
              </button>
              <button
                cssClasses={["set-btn"]}
                sensitive={selectedPid((s) => s !== null)}
                onClicked={() => sendSignalToSelected("CONT")}
              >
                <label label={tx("Reanudar")} />
              </button>
              <button
                cssClasses={["set-btn", "warn"]}
                sensitive={selectedPid((s) => s !== null)}
                onClicked={() => sendSignalToSelected("TERM")}
              >
                <label label={tx("Terminar (TERM)")} />
              </button>
              <button
                cssClasses={["set-btn", "danger-solid"]}
                sensitive={selectedPid((s) => s !== null)}
                onClicked={() => sendSignalToSelected("KILL")}
              >
                <label label={tx("Forzar (KILL)")} />
              </button>
            </box>
          </centerbox>
        </box>
      </Gtk.Overlay>
    </window>
  )
}
