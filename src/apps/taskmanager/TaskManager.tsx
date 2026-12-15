import { tx } from "../../i18n"
import { fit } from "../../services/fit"
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { For, createComputed, createState, createRoot } from "ags"
import { execAsync, subprocess, Process } from "ags/process"
import Pango from "gi://Pango"
import { CORE_BIN } from "../../services/state"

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
let coresArea: Gtk.DrawingArea | null = null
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
        coresArea?.queue_draw()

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

function drawGraph(_a: unknown, cr: any, w: number, h: number) {
  const n = cpuHistory.length
  const x = (i: number) => (i * w) / (n - 1)
  const y = (v: number) => h - 2 - (Math.min(100, v) / 100) * (h - 4)
  cr.setLineWidth(1)
  cr.setSourceRGBA(1, 1, 1, 0.06)
  for (const at of [0, 50, 100]) {
    cr.moveTo(0, y(at))
    cr.lineTo(w, y(at))
    cr.stroke()
  }
  cr.moveTo(0, h)
  cpuHistory.forEach((v, i) => cr.lineTo(x(i), y(v)))
  cr.lineTo(w, h)
  cr.closePath()
  cr.setSourceRGBA(0.48, 0.72, 1, 0.12)
  cr.fill()
  cpuHistory.forEach((v, i) => (i ? cr.lineTo(x(i), y(v)) : cr.moveTo(x(i), y(v))))
  cr.setSourceRGBA(0.48, 0.72, 1, 0.95)
  cr.setLineWidth(1.5)
  cr.stroke()
}

// Un palito por núcleo: se ven de un vistazo aunque sean 64.
function drawCores(_a: unknown, cr: any, w: number, h: number) {
  const cores = coresPct.get()
  if (!cores.length) return
  const gap = 2
  const bar = (w - gap * (cores.length - 1)) / cores.length
  cores.forEach((pct, i) => {
    const x = i * (bar + gap)
    cr.setSourceRGBA(1, 1, 1, 0.07)
    cr.rectangle(x, 0, bar, h)
    cr.fill()
    const full = (Math.min(100, pct) / 100) * h
    cr.setSourceRGBA(0.93, 0.93, 0.93, 0.75)
    cr.rectangle(x, h - full, bar, full)
    cr.fill()
  })
}

function Figure({ label, value }: { label: string; value: any }) {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={2} hexpand>
      <label cssClasses={["tm-label"]} xalign={0} ellipsize={Pango.EllipsizeMode.END} label={label} />
      <label cssClasses={["tm-num"]} xalign={0} label={value} />
    </box>
  )
}

function Summary() {
  return (
    <box spacing={12} homogeneous vexpand={false}>
      <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tm-panel"]} spacing={8}>
        <box spacing={8}>
          <label cssClasses={["tm-label"]} xalign={0} hexpand label="CPU" />
          <label cssClasses={["tm-big"]} label={cpuTotal((v) => `${v.toFixed(0)}%`)} />
        </box>
        <Gtk.DrawingArea
          heightRequest={52}
          hexpand
          $={(area: Gtk.DrawingArea) => {
            graphArea = area
            area.set_draw_func(drawGraph)
          }}
        />
        <Gtk.DrawingArea
          heightRequest={18}
          hexpand
          $={(area: Gtk.DrawingArea) => {
            coresArea = area
            area.set_draw_func(drawCores)
          }}
        />
      </box>

      <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tm-panel"]} spacing={8}>
        <box spacing={8}>
          <label cssClasses={["tm-label"]} xalign={0} hexpand label={tx("Memoria")} />
          <label cssClasses={["tm-big"]} label={memInfo((m) => `${m.pct}%`)} />
        </box>
        <Gtk.ProgressBar cssClasses={["tm-mem-bar"]} fraction={memInfo((m) => Math.min(1, m.pct / 100))} />
        <box spacing={12} homogeneous vexpand valign={Gtk.Align.END}>
          <Figure label="RAM" value={memInfo((m) => `${m.usedGb.toFixed(1)} / ${m.totalGb.toFixed(1)} GiB`)} />
          <Figure label={tx("Caché / Buffers")} value={memInfo((m) => `${m.cachedGb.toFixed(1)} GiB`)} />
          <Figure
            label={tx("Swap / Zram")}
            value={memInfo((m) => (m.swapTotalGb > 0 ? `${m.swapUsedGb.toFixed(1)} / ${m.swapTotalGb.toFixed(1)} GiB` : tx("Sin swap")))}
          />
        </box>
      </box>
    </box>
  )
}

// Las cabeceras ordenan: no hace falta otra fila de botones.
function Head({ id, label, width, end }: { id?: SortKey; label: string; width?: number; end?: boolean }) {
  const inner = <label xalign={end ? 1 : 0} hexpand label={label} />
  if (!id)
    return (
      <box cssClasses={["tm-head"]} widthRequest={width} hexpand={false}>
        {inner}
      </box>
    )
  return (
    <button
      cssClasses={sortKey((cur) => (cur === id ? ["tm-head", "active"] : ["tm-head"]))}
      widthRequest={width}
      hexpand={!width}
      onClicked={() => {
        setSortKey(id)
        recomputeProcs()
      }}
    >
      {inner}
    </button>
  )
}

// La fila se crea una vez por proceso y solo cambian sus textos: nada parpadea.
function Row({ first }: { first: ProcRow }) {
  const pid = first.pid
  const row = shownProcs((list) => list.find((p) => p.pid === pid) ?? first)
  return (
    <button
      cssClasses={selectedPid((sel) => (sel === pid ? ["tm-row", "active"] : ["tm-row"]))}
      tooltipText={row((p) => p.cmd)}
      onClicked={() => {
        setSignalMsg("")
        setSelectedPid(selectedPid.get() === pid ? null : pid)
      }}
    >
      <box spacing={12}>
        <label cssClasses={["tm-mono", "dim"]} xalign={0} widthRequest={64} label={String(pid)} />
        <label cssClasses={["tm-proc-name"]} xalign={0} hexpand ellipsize={Pango.EllipsizeMode.END} maxWidthChars={20} label={row((p) => p.name)} />
        <label cssClasses={["tm-mono", "dim"]} xalign={0} widthRequest={90} maxWidthChars={10} ellipsize={Pango.EllipsizeMode.END} label={row((p) => p.user)} />
        <label cssClasses={["tm-mono", "dim"]} xalign={0} widthRequest={40} label={row((p) => p.state)} />
        <box orientation={Gtk.Orientation.VERTICAL} spacing={3} widthRequest={84} valign={Gtk.Align.CENTER}>
          <label cssClasses={row((p) => (p.cpu >= 50 ? ["tm-mono", "warn"] : ["tm-mono"]))} xalign={1} label={row((p) => `${p.cpu.toFixed(1)}%`)} />
          <Gtk.ProgressBar cssClasses={["tm-load"]} fraction={row((p) => Math.min(1, p.cpu / 100))} />
        </box>
        <label cssClasses={["tm-mono"]} xalign={1} widthRequest={90} label={row((p) => fmtMem(p.mem_mb))} />
      </box>
    </button>
  )
}

export function TaskManager(monitor: Gdk.Monitor) {
  const size = fit(monitor, 960, 640)
  const selected = createComputed([selectedPid, shownProcs], (pid, list) => list.find((p) => p.pid === pid))
  const chosen = selectedPid((s) => s !== null)
  return (
    <window
      name="typetest-taskmanager"
      namespace="typetest-taskmanager"
      cssClasses={["TransparentWindow"]}
      gdkmonitor={monitor}
      exclusivity={Astal.Exclusivity.IGNORE}
      layer={Astal.Layer.OVERLAY}
      anchor={Astal.WindowAnchor.TOP | Astal.WindowAnchor.BOTTOM | Astal.WindowAnchor.LEFT | Astal.WindowAnchor.RIGHT}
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
        <button cssClasses={["backdrop"]} hexpand vexpand onClicked={() => closeTaskManager()} />

        <box
          $type="overlay"
          orientation={Gtk.Orientation.VERTICAL}
          cssClasses={["tm-card"]}
          widthRequest={size.width}
          heightRequest={size.height}
          overflow={Gtk.Overflow.HIDDEN}
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
          spacing={12}
        >
          <box spacing={12} cssClasses={["tm-header"]}>
            <box orientation={Gtk.Orientation.VERTICAL} hexpand valign={Gtk.Align.CENTER}>
              <label cssClasses={["tm-title"]} xalign={0} ellipsize={Pango.EllipsizeMode.END} label={tx("Administrador de tareas")} />
              <label cssClasses={["tm-label"]} xalign={0} label={procCount((n) => tx("{0} procesos", n))} />
            </box>
            <entry
              cssClasses={["tm-search"]}
              widthChars={24}
              valign={Gtk.Align.CENTER}
              primaryIconName="system-search-symbolic"
              placeholderText={tx("Buscar")}
              tooltipText={tx("Filtrar por proceso, PID, usuario o comando...")}
              $={(e: Gtk.Entry) => {
                e.connect("notify::text", () => {
                  setSearchText(e.text)
                  recomputeProcs()
                })
              }}
            />
            <button cssClasses={["tm-close"]} valign={Gtk.Align.CENTER} tooltipText={tx("Cerrar (Esc)")} onClicked={() => closeTaskManager()}>
              <image iconName="window-close-symbolic" />
            </button>
          </box>

          <Summary />

          <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tm-table"]} vexpand>
            <box spacing={12} cssClasses={["tm-table-head"]}>
              <Head id="pid" label="PID" width={64} />
              <Head id="name" label={tx("Proceso")} />
              <Head label={tx("Usuario")} width={90} />
              <Head label={tx("Est")} width={40} />
              <Head id="cpu" label="CPU %" width={84} end />
              <Head id="mem" label="RAM" width={90} end />
            </box>
            <Gtk.ScrolledWindow hscrollbarPolicy={Gtk.PolicyType.NEVER} propagateNaturalHeight={false} vexpand hexpand>
              <box orientation={Gtk.Orientation.VERTICAL} valign={Gtk.Align.START}>
                <For each={shownProcs} id={(p: ProcRow) => p.pid}>
                  {(p: ProcRow) => <Row first={p} />}
                </For>
              </box>
            </Gtk.ScrolledWindow>
          </box>

          <box spacing={8} cssClasses={["tm-footer"]}>
            <label
              cssClasses={["tm-label"]}
              xalign={0}
              hexpand
              ellipsize={Pango.EllipsizeMode.END}
              maxWidthChars={20}
              label={createComputed([signalMsg, selected], (msg, p) =>
                msg ? msg : p ? `${p.name} · PID ${p.pid}` : tx("Selecciona un proceso para enviar señales"),
              )}
            />
            <button cssClasses={["tm-btn"]} sensitive={chosen} onClicked={() => sendSignalToSelected("STOP")}>
              <label label={tx("Pausar")} />
            </button>
            <button cssClasses={["tm-btn"]} sensitive={chosen} onClicked={() => sendSignalToSelected("CONT")}>
              <label label={tx("Reanudar")} />
            </button>
            <button cssClasses={["tm-btn", "warn"]} sensitive={chosen} onClicked={() => sendSignalToSelected("TERM")}>
              <label label={tx("Terminar (TERM)")} />
            </button>
            <button cssClasses={["tm-btn", "danger"]} sensitive={chosen} onClicked={() => sendSignalToSelected("KILL")}>
              <label label={tx("Forzar (KILL)")} />
            </button>
          </box>
        </box>
      </Gtk.Overlay>
    </window>
  )
}
