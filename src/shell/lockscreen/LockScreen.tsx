import { tx } from "../../i18n"
import Gio from "gi://Gio"
import GLib from "gi://GLib"
import Pango from "gi://Pango"
import Gsk from "gi://Gsk"
import Graphene from "gi://Graphene"
import GObject from "gi://GObject"
import Gtk4SessionLock from "gi://Gtk4SessionLock?version=1.0"
import { For, createComputed, createRoot, createState } from "ags"
import { createPoll } from "ags/time"
import { Gtk, Gdk } from "ags/gtk4"
import { execAsync } from "ags/process"
import app from "ags/gtk4/app"
import { PROJECT_DIR } from "../../services/state"
import { mediaState, mediaPlayPause } from "../../services/media"
import { userSettings } from "../../services/settings"
import { type Note, clearNotifications, dismissNotification, history } from "../notifications/Notifications"

const SCRIPTS_DIR = `${PROJECT_DIR}/scripts`
const PASS_SCRIPT = `${SCRIPTS_DIR}/check_pass.py`
const BLUR_SCRIPT = `${SCRIPTS_DIR}/blur_lock_wall.py`
// Tu foto: ~/.face (la que usan SDDM y GNOME). Sin ella, tu inicial.
const FACE_PATH = `${GLib.get_home_dir()}/.face`
// Se mira al bloquear: si cambias la foto, el siguiente bloqueo ya la tiene.
const faceNow = () => (GLib.file_test(FACE_PATH, GLib.FileTest.EXISTS) ? FACE_PATH : "")
/** Vista previa (ags request -i typetest lock-preview): se dibuja sin bloquear ni apagar nada. */
let previewOnly = false

export const [lockVisible, setLockVisible] = createState(false)
export const [barHiddenForLock, setBarHiddenForLock] = createState(false)
const [lockPass, setLockPass] = createState("")
const [lockError, setLockError] = createState("")
const [lockChecking, setLockChecking] = createState(false)
const [showLockPass, setShowLockPass] = createState(false)
// Fondo inicial: el blur ya cacheado en disco (si existe). Sin esto, el
// primer bloqueo tras arrancar mostraba file=undefined en el Gtk.Picture
// y gnim abortaba la construcción de la ventana de bloqueo.
function initialLockBackdrop(): string {
  try {
    const dir = Gio.File.new_for_path(
      `${GLib.get_user_cache_dir()}/typetest-lock`,
    )
    if (!dir.query_exists(null)) return ""
    let best = ""
    let bestMtime = 0
    const enumerator = dir.enumerate_children(
      "standard::name,standard::time",
      Gio.FileQueryInfoFlags.NONE,
      null,
    )
    let info = enumerator.next_file(null)
    while (info !== null) {
      const name = info.get_name()
      if (name.startsWith("lock-") && name.endsWith(".jpg")) {
        const mtime = info.get_modification_date_time()?.to_unix() ?? 0
        if (mtime >= bestMtime) {
          bestMtime = mtime
          best = `${dir.get_path()}/${name}`
        }
      }
      info = enumerator.next_file(null)
    }
    return best
  } catch {
    return ""
  }
}
const [lockBackdrop, setLockBackdrop] = createState(initialLockBackdrop())
const [pendingPower, setPendingPower] = createState<PowerAction | null>(null)
const [powerError, setPowerError] = createState("")
const [shotHint, setShotHint] = createState("")

/** Letra, tamaño y grosor del reloj elegidos en Ajustes → Pantalla de bloqueo. */
let fontProvider: Gtk.CssProvider | null = null
function applyLockFont() {
  const display = Gdk.Display.get_default()
  if (!display) return
  if (!fontProvider) {
    fontProvider = new Gtk.CssProvider()
    Gtk.StyleContext.add_provider_for_display(display, fontProvider, Gtk.STYLE_PROVIDER_PRIORITY_USER + 10)
  }
  const s = userSettings.get()
  const font = s.lockFont.replace(/[^\p{L}\p{N} ._-]/gu, "") || "Inter"
  // En pantallas bajas (portátiles) el reloj se encoge para que quepa todo.
  const size = (k: number) => Math.round(s.lockClockSize * k)
  fontProvider.load_from_string(
    `.lk-time { font-family: "${font}"; font-size: ${s.lockClockSize}px; font-weight: ${s.lockClockWeight}; }\n` +
      `.lk-stage.medium .lk-time { font-size: ${size(0.78)}px; letter-spacing: -3px; }\n` +
      `.lk-stage.short .lk-time { font-size: ${size(0.6)}px; letter-spacing: -2px; }\n` +
      `.lk-date, .lk-user, .lk-note { font-family: "${font}"; }\n`,
  )
}
userSettings.subscribe(applyLockFont)
applyLockFont()

/** Fondo propio de Ajustes; si no hay o ya no existe, el del escritorio difuminado. */
const lockPicture = createComputed([lockBackdrop, userSettings], (blur, s) =>
  s.lockWallpaper && GLib.file_test(s.lockWallpaper, GLib.FileTest.EXISTS) ? s.lockWallpaper : blur,
)

/** Una notificación que se descarta deslizándola a un lado, como en el iPhone. */
function LockNote({ note }: { note: Note }) {
  const full = userSettings.get().lockNotifs === "todo"
  return (
    <box
      cssClasses={["lk-note"]}
      orientation={Gtk.Orientation.VERTICAL}
      spacing={2}
      $={(card: Gtk.Box) => {
        const drag = new Gtk.GestureDrag()
        drag.connect("drag-update", (_g, dx) => {
          card.marginStart = Math.max(0, dx)
          card.marginEnd = Math.max(0, -dx)
          card.opacity = Math.max(0.15, 1 - Math.abs(dx) / 260)
        })
        drag.connect("drag-end", (_g, dx) => {
          if (Math.abs(dx) > 110) {
            dismissNotification(note.id)
            return
          }
          card.marginStart = 0
          card.marginEnd = 0
          card.opacity = 1
        })
        card.add_controller(drag)
      }}
    >
      <box spacing={8}>
        <label cssClasses={["lk-note-app"]} xalign={0} hexpand ellipsize={Pango.EllipsizeMode.END} label={note.app} />
        <label cssClasses={["lk-note-time"]} label={note.time} />
        <button
          cssClasses={["lk-note-close"]}
          tooltipText={tx("Descartar notificación")}
          onClicked={() => dismissNotification(note.id)}
        >
          <image iconName="window-close-symbolic" pixelSize={12} />
        </button>
      </box>
      <label
        cssClasses={["lk-note-title"]}
        xalign={0}
        ellipsize={Pango.EllipsizeMode.END}
        maxWidthChars={44}
        label={note.summary || note.app}
      />
      {full && note.body ? (
        <label cssClasses={["lk-note-body"]} xalign={0} wrap lines={2} ellipsize={Pango.EllipsizeMode.END} maxWidthChars={48} label={note.body} />
      ) : (
        <box visible={false} />
      )}
    </box>
  )
}

/** Altura de la pantalla: «tall» ≥ 980 px, «medium» ≥ 820 px, «short» por debajo (portátiles). */
export type LockFit = "tall" | "medium" | "short"
export const lockFitFor = (height: number): LockFit => (height >= 980 ? "tall" : height >= 820 ? "medium" : "short")
/** Notificaciones a la vista a la vez según la altura; el resto, con la rueda o con un clic. */
const NOTES_VISIBLE: Record<LockFit, number> = { tall: 4, medium: 3, short: 2 }
/** Aire mínimo por encima y por debajo de la lista, y alto del botón «y N más». */
const NOTES_AIR = 28
const NOTES_MORE_H = 38

/**
 * Cuántas tarjetas caben entre el reloj y el acceso sin apretar nada: se mide
 * lo que ocupan los demás bloques de la columna con el alto real de la pantalla.
 */
function notesThatFit(sw: Gtk.Widget, row: number, total: number, fallback: number): number {
  let stage: Gtk.Widget | null = sw.get_parent()
  while (stage && !stage.has_css_class("lk-stage")) stage = stage.get_parent()
  if (!stage || row <= 0) return fallback
  // El alto de la pantalla (la ventana de bloqueo), no el de la columna: si el
  // contenido no cabe, la columna crece y la cuenta se haría sobre esa altura.
  let pantalla: Gtk.Widget | null = stage
  while (pantalla && !pantalla.has_css_class("lock-window")) pantalla = pantalla.get_parent()
  const total_h = (pantalla ?? stage.get_root() as Gtk.Widget | null)?.get_height() ?? 0
  const [ok, r] = stage.compute_bounds(stage.get_parent()!)
  const relleno = ok ? r.get_height() - stage.get_height() : 0
  const alto = total_h - relleno
  if (alto <= 0) return fallback
  let otros = 0
  for (let c = stage.get_first_child(); c; c = c.get_next_sibling()) {
    if (!c.get_visible() || sw.is_ancestor(c)) continue
    otros += c.measure(Gtk.Orientation.VERTICAL, stage.get_width())[1]
  }
  const libre = alto - otros - NOTES_AIR * 2
  // Todas caben sin botón ni tarjeta asomando.
  if (total * row - NOTES_GAP <= libre) return Math.min(total, 4)
  const caben = Math.floor((libre - NOTES_MORE_H - NOTES_PEEK) / row)
  return Math.max(1, Math.min(4, caben))
}

const AVATAR: Record<LockFit, number> = { tall: 76, medium: 64, short: 52 }
const FOOT_GAP: Record<LockFit, number> = { tall: 56, medium: 32, short: 14 }
const NOTES_GAP = 8
/** Lo que asoma de la siguiente tarjeta, ya difuminado: invita a bajar. */
const NOTES_PEEK = 30
/** Rigidez del muelle: ~0,35 s hasta asentarse, sin rebote (amortiguamiento crítico). */
const NOTES_OMEGA = 13
/** Alto del degradado de cada borde, en píxeles. */
const NOTES_FADE_TOP = 26
const NOTES_FADE_BOTTOM = 46

/** Cuánto se difumina cada borde (0 nada, 1 del todo), por ventana de desplazamiento. */
const edgeFade = new WeakMap<Gtk.Widget, { top: number; bottom: number }>()

function maskStop(offset: number, alpha: number) {
  const color = new Gdk.RGBA()
  color.red = color.green = color.blue = 1
  color.alpha = alpha
  return new Gsk.ColorStop({ offset, color })
}

/**
 * Ventana de desplazamiento con los bordes fundidos píxel a píxel: una máscara
 * de degradado (GskMaskNode) en vez de un corte seco. Solo se aplica cuando hay
 * algo por encima o por debajo; en reposo se dibuja como cualquier otra.
 */
const FadeScroll = GObject.registerClass(
  { GTypeName: "MacdotsFadeScroll" },
  class FadeScroll extends Gtk.ScrolledWindow {
    vfunc_snapshot(snap: Gtk.Snapshot) {
      const f = edgeFade.get(this)
      const w = this.get_width()
      const h = this.get_height()
      if (!f || h <= 0 || (f.top <= 0.001 && f.bottom <= 0.001)) {
        super.vfunc_snapshot(snap)
        return
      }
      const t = Math.min(0.4, NOTES_FADE_TOP / h)
      const b = Math.min(0.5, NOTES_FADE_BOTTOM / h)
      snap.push_mask(Gsk.MaskMode.ALPHA)
      snap.append_linear_gradient(
        new Graphene.Rect().init(0, 0, w, h),
        new Graphene.Point({ x: 0, y: 0 }),
        new Graphene.Point({ x: 0, y: h }),
        [
          maskStop(0, 1 - f.top),
          maskStop(t, 1),
          maskStop(1 - b, 1),
          // Curva suave al final: el último tramo cae más despacio, como una sombra.
          maskStop(1 - b * 0.45, 1 - f.bottom * 0.55),
          maskStop(1, 1 - f.bottom),
        ],
      )
      snap.pop()
      super.vfunc_snapshot(snap)
      snap.pop()
    }
  },
)

type NotesMore = { n: number; up: boolean }

/**
 * Desplazamiento «de cine» para la lista: la rueda o un clic fijan un destino y
 * un muelle críticamente amortiguado lo alcanza al ritmo del monitor
 * (temporizador de ~120 Hz con el tiempo real), sin rebote ni saltos. Solo trabaja mientras se mueve:
 * en reposo no hay ningún temporizador vivo.
 */
function cinematicScroll(
  sw: Gtk.ScrolledWindow,
  getList: () => Gtk.Box | null,
  shown: { subscribe: (cb: () => void) => () => void },
  setMore: (m: NotesMore) => void,
  fallbackVisible: number,
) {
  let visibleCount = fallbackVisible
  const adj = sw.get_vadjustment()
  let target = 0
  let pos = 0
  let vel = 0
  let last = 0
  let tick = 0
  let more = ""

  const cards = () => {
    const v: Gtk.Widget[] = []
    const list = getList()
    if (!list) return v
    for (let c = list.get_first_child(); c; c = c.get_next_sibling()) if (c.get_visible()) v.push(c)
    return v
  }
  const maxScroll = () => Math.max(0, adj.get_upper() - adj.get_page_size())
  // Alto real de una tarjeta con su relleno y borde (get_height() solo da el contenido).
  const row = () => {
    const c = cards()[0]
    const list = getList()
    const [ok, r] = c && list ? c.compute_bounds(list) : [false, null]
    return (ok && r ? r.get_height() : 53) + NOTES_GAP
  }

  // Bordes fundidos según lo que quede por encima y por debajo, y «y N más».
  const paint = () => {
    const list = getList()
    if (!list) return
    const top = adj.get_value()
    const bottom = top + adj.get_page_size()
    const rest = maxScroll() - top
    edgeFade.set(sw, {
      top: Math.min(1, top / NOTES_FADE_TOP),
      bottom: Math.min(1, rest / NOTES_FADE_BOTTOM),
    })
    sw.queue_draw()
    let hidden = 0
    for (const c of cards()) {
      const [ok, r] = c.compute_bounds(list)
      if (ok && r.get_y() + r.get_height() > bottom + 0.5) hidden++
    }
    const m = { n: hidden, up: hidden === 0 && top > 0.5 }
    const key = `${m.n}:${m.up}`
    if (key !== more) {
      more = key
      setMore(m)
    }
  }

  // Alto de las tarjetas que caben más un poco de la siguiente.
  const fit = () => {
    const cs = cards()
    const alto = cs[0] ? cs[0].measure(Gtk.Orientation.VERTICAL, 380)[1] + NOTES_GAP : 0
    visibleCount = notesThatFit(sw, alto, cs.length, fallbackVisible)
    let h = 0
    cs.slice(0, visibleCount).forEach((c, i) => {
      h += c.measure(Gtk.Orientation.VERTICAL, 380)[1] + (i ? NOTES_GAP : 0)
    })
    if (cs.length > visibleCount) h += NOTES_GAP + NOTES_PEEK
    sw.set_size_request(-1, Math.max(1, h))
    target = Math.min(target, maxScroll())
    paint()
  }

  // Cada ~8 ms (120 Hz) con el tiempo real transcurrido: la curva es la misma a
  // cualquier ritmo y no depende del reloj de fotogramas de la superficie (en la
  // de bloqueo no siempre sigue avanzando). Solo vive mientras hay movimiento.
  const step = () => {
    const now = GLib.get_monotonic_time() / 1e6
    const dt = Math.min(0.05, last ? now - last : 1 / 120)
    last = now
    target = Math.min(Math.max(target, 0), maxScroll())
    // Muelle críticamente amortiguado (Euler semiimplícito): suave al arrancar y al frenar.
    vel += (-2 * NOTES_OMEGA * vel - NOTES_OMEGA * NOTES_OMEGA * (pos - target)) * dt
    pos += vel * dt
    const quieto = Math.abs(pos - target) < 0.25 && Math.abs(vel) < 2
    if (quieto) {
      pos = target
      vel = 0
    }
    adj.set_value(pos)
    if (quieto) {
      tick = 0
      last = 0
      return GLib.SOURCE_REMOVE
    }
    return GLib.SOURCE_CONTINUE
  }

  const go = (to: number) => {
    target = Math.min(Math.max(to, 0), maxScroll())
    if (userSettings.get().reducedMotion) {
      pos = target
      vel = 0
      adj.set_value(pos)
      return
    }
    if (!tick) tick = GLib.timeout_add(GLib.PRIORITY_HIGH_IDLE, 8, step)
  }

  const scroll = new Gtk.EventControllerScroll({ flags: Gtk.EventControllerScrollFlags.VERTICAL })
  scroll.set_propagation_phase(Gtk.PropagationPhase.CAPTURE)
  scroll.connect("scroll", (_c, _dx, dy) => {
    if (cards().length <= visibleCount) return false
    const r = row()
    // Touchpad: sigue al dedo. Rueda: de tarjeta en tarjeta.
    go(scroll.get_unit() === Gdk.ScrollUnit.SURFACE ? target + dy : Math.round((target + dy * r) / r) * r)
    return true
  })
  sw.add_controller(scroll)

  adj.connect("value-changed", paint)
  adj.connect("changed", paint)
  const refit = () => GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => (fit(), GLib.SOURCE_REMOVE))
  // La pantalla puede recibir su tamaño final un poco después de aparecer: se
  // vuelve a medir unas veces en el primer segundo (solo si el alto cambió).
  let medido = -1
  const stageHeight = () => {
    let st: Gtk.Widget | null = sw.get_parent()
    while (st && !st.has_css_class("lk-stage")) st = st.get_parent()
    return st?.get_height() ?? 0
  }
  const recheck = () => {
    const h = stageHeight()
    if (h > 0 && h !== medido) {
      medido = h
      fit()
    }
  }
  sw.connect("map", () => {
    refit()
    for (const ms of [120, 400, 1000]) GLib.timeout_add(GLib.PRIORITY_DEFAULT, ms, () => (recheck(), GLib.SOURCE_REMOVE))
  })
  const unsub = shown.subscribe(refit)
  sw.connect("destroy", () => {
    unsub()
    if (tick) GLib.source_remove(tick)
    tick = 0
  })

  return {
    /** Clic en «y N más»: baja las que caben de una vez. */
    pageDown: () => go(Math.round(target / row()) * row() + row() * visibleCount),
    toTop: () => go(0),
  }
}

function LockNotes({ fit }: { fit: LockFit }) {
  const shown = createComputed([history, userSettings], (list, s) => (s.lockNotifs === "nada" ? [] : list))
  const [more, setMore] = createState<NotesMore>({ n: 0, up: false })
  let listBox: Gtk.Box | null = null
  let nav: ReturnType<typeof cinematicScroll> | null = null
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={8} halign={Gtk.Align.CENTER} widthRequest={380} cssClasses={["lk-notes"]}>
      <label
        cssClasses={["lk-note-count"]}
        halign={Gtk.Align.CENTER}
        visible={createComputed([shown, userSettings], (l, s) => l.length > 0 && s.lockNotifs === "numero")}
        label={shown((l) => (l.length === 1 ? tx("1 notificación") : tx("{0} notificaciones", l.length)))}
      />
      <box
        orientation={Gtk.Orientation.VERTICAL}
        spacing={8}
        visible={userSettings((s) => s.lockNotifs === "titulo" || s.lockNotifs === "todo")}
      >
        <FadeScroll
          cssClasses={["lk-notes-scroll"]}
          hscrollbarPolicy={Gtk.PolicyType.NEVER}
          vscrollbarPolicy={Gtk.PolicyType.EXTERNAL}
          propagateNaturalHeight={false}
          visible={shown((l) => l.length > 0)}
          $={(sw: Gtk.ScrolledWindow) => (nav = cinematicScroll(sw, () => listBox, shown, setMore, NOTES_VISIBLE[fit]))}
        >
          <box orientation={Gtk.Orientation.VERTICAL} spacing={NOTES_GAP} $={(b: Gtk.Box) => (listBox = b)}>
            <For each={shown} id={(n: Note) => `${n.id}`}>
              {(n: Note) => <LockNote note={n} />}
            </For>
          </box>
        </FadeScroll>
        <box halign={Gtk.Align.CENTER} spacing={8} visible={shown((l) => l.length > 0)}>
          <button
            cssClasses={["lk-note-more"]}
            visible={more((m) => m.n > 0 || m.up)}
            tooltipText={more((m) => (m.n > 0 ? tx("Ver más") : tx("Volver arriba")))}
            onClicked={() => (more.get().n > 0 ? nav?.pageDown() : nav?.toTop())}
          >
            <label label={more((m) => (m.n > 0 ? tx("y {0} más", m.n) : tx("Volver arriba")))} />
          </button>
          <button
            cssClasses={["lk-note-more", "lk-note-clear"]}
            tooltipText={tx("Borrar todas las notificaciones")}
            onClicked={clearNotifications}
          >
            <box spacing={6}>
              <image iconName="edit-clear-all-symbolic" pixelSize={13} />
              <label label={tx("Borrar todas")} />
            </box>
          </button>
        </box>
      </box>
    </box>
  )
}

let shotTimer: number | null = null

type PowerAction = "suspend" | "reboot" | "poweroff"

const POWER_ERROR: Record<PowerAction, string> = {
  suspend: tx("No se pudo suspender"),
  reboot: tx("No se pudo reiniciar"),
  poweroff: tx("No se pudo apagar"),
}

let lockEntries: Gtk.Entry[] = []
let primaryEntry: Gtk.Entry | null = null
let syncingPass = false
let lockInstance: Gtk4SessionLock.Instance | null = null
let lockStarting = false
let lockedByUs = false
let powerTimer: number | null = null
let backdropBusy = false
let backdropAgain = false
let logindProxy: Gio.DBusProxy | null = null
let lockInitDone = false


const lockClock = createPoll(
  { time: "", fullDate: "" },
  1000,
  () => {
    const now = new Date()
    const days = [
      tx("domingo"),
      tx("lunes"),
      tx("martes"),
      tx("miércoles"),
      tx("jueves"),
      tx("viernes"),
      tx("sábado"),
    ]
    const months = [
      tx("de enero"),
      tx("de febrero"),
      tx("de marzo"),
      tx("de abril"),
      tx("de mayo"),
      tx("de junio"),
      tx("de julio"),
      tx("de agosto"),
      tx("de septiembre"),
      tx("de octubre"),
      tx("de noviembre"),
      tx("de diciembre"),
    ]
    return {
      time: `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`,
      fullDate: tx("{0}, {1} {2}", days[now.getDay()], now.getDate(), months[now.getMonth()]),
    }
  },
)

function clearPassInput() {
  syncingPass = true
  setLockPass("")
  for (const entry of lockEntries) {
    if (entry.text !== "") entry.text = ""
  }
  syncingPass = false
}

function resetLockUi() {
  setLockError("")
  setLockChecking(false)
  setShowLockPass(false)
  cancelPower()
  clearPassInput()
}

function focusPrimaryEntry() {
  GLib.idle_add(GLib.PRIORITY_DEFAULT, () => {
    if (lockVisible.get()) primaryEntry?.grab_focus()
    return GLib.SOURCE_REMOVE
  })
}

function scheduleLockFocus() {
  GLib.timeout_add(GLib.PRIORITY_DEFAULT, 150, () => {
    if (lockVisible.get()) primaryEntry?.grab_focus()
    return GLib.SOURCE_REMOVE
  })
}

function captureScreenBackdropAsync(): Promise<void> {
  return new Promise((resolve) => {
    let settled = false
    let timerId: number | null = null
    let proc: Gio.Subprocess | null = null

    const finish = () => {
      if (settled) return
      settled = true
      if (timerId !== null) {
        GLib.source_remove(timerId)
        timerId = null
      }
      resolve()
    }

    try {
      proc = Gio.Subprocess.new(
        ["python3", BLUR_SCRIPT, "--screen"],
        Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE,
      )
    } catch {
      finish()
      return
    }

    timerId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1500, () => {
      timerId = null
      try {
        proc?.force_exit()
      } catch {}
      finish()
      return GLib.SOURCE_REMOVE
    })

    proc.communicate_utf8_async(null, null, (p, res) => {
      try {
        const [, stdout] = p!.communicate_utf8_finish(res)
        const path = (stdout ?? "").trim()
        if (path && GLib.file_test(path, GLib.FileTest.EXISTS)) {
          setLockBackdrop(path)
        }
      } catch {}
      finish()
    })
  })
}

export function refreshLockBackdrop() {
  if (backdropBusy) {
    backdropAgain = true
    return
  }

  backdropBusy = true
  try {
    const proc = Gio.Subprocess.new(
      ["python3", BLUR_SCRIPT],
      Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE,
    )
    proc.communicate_utf8_async(null, null, (p, res) => {
      backdropBusy = false
      try {
        const [, stdout] = p!.communicate_utf8_finish(res)
        const path = (stdout ?? "").trim()
        if (path && GLib.file_test(path, GLib.FileTest.EXISTS)) {
          setLockBackdrop(path)
        }
      } catch {}

      if (backdropAgain) {
        backdropAgain = false
        refreshLockBackdrop()
      }
    })
  } catch {
    backdropBusy = false
  }
}

function checkPasswordAsync(pwd: string): Promise<boolean> {
  return new Promise((resolve) => {
    let settled = false
    let timeoutId = 0
    let proc: Gio.Subprocess | null = null

    const finish = (ok: boolean) => {
      if (settled) return
      settled = true
      if (timeoutId !== 0) {
        GLib.source_remove(timeoutId)
        timeoutId = 0
      }
      resolve(ok)
    }

    try {
      proc = Gio.Subprocess.new(
        ["python3", PASS_SCRIPT],
        Gio.SubprocessFlags.STDIN_PIPE |
          Gio.SubprocessFlags.STDOUT_SILENCE |
          Gio.SubprocessFlags.STDERR_SILENCE,
      )
    } catch {
      finish(false)
      return
    }

    timeoutId = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 10, () => {
      timeoutId = 0
      try {
        proc?.force_exit()
      } catch {}
      finish(false)
      return GLib.SOURCE_REMOVE
    })

    proc.communicate_utf8_async(`${pwd}\n`, null, (p, res) => {
      try {
        p!.communicate_utf8_finish(res)
        finish(p!.get_successful())
      } catch {
        finish(false)
      }
    })
  })
}

async function verifyAndUnlock() {
  if (!lockedByUs || lockChecking.get()) return

  // Se permite intentar con contraseña vacía (cuentas nullok): PAM decide.
  // lockPass y todas las entradas multi-monitor se mantienen sincronizadas.
  const pwd = lockPass.get() || primaryEntry?.text || ""

  setLockChecking(true)
  setLockError("")

  const ok = await checkPasswordAsync(pwd)
  if (!lockedByUs) return

  setLockChecking(false)

  if (ok) {
    clearPassInput()
    lockInstance?.unlock()
  } else {
    clearPassInput()
    setLockError(tx("Contraseña incorrecta"))
    focusPrimaryEntry()
  }
}

function cancelPower() {
  if (powerTimer !== null) {
    GLib.source_remove(powerTimer)
    powerTimer = null
  }
  setPendingPower(null)
  setPowerError("")
}

function armPower(action: PowerAction) {
  if (pendingPower.get() === action) {
    cancelPower()
    return
  }

  setPendingPower(action)
  setPowerError("")

  if (powerTimer !== null) GLib.source_remove(powerTimer)
  powerTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 10000, () => {
    powerTimer = null
    setPendingPower(null)
    return GLib.SOURCE_REMOVE
  })
}

async function runPower(action: PowerAction) {
  cancelPower()
  if (previewOnly) return

  if (action === "suspend") {
    // Suspender CON el bloqueo retenido (como hyprlock): gjs y el
    // compositor pasan la S3 congelados y la lockscreen sigue ahí
    // al despertar. Soltarlo antes obligaba a re-bloquear al despertar
    // vía PrepareForSleep, camino que falló en vivo el 2026-12-12
    // (22:19: escritorio desbloqueado tras despertar).
    try {
      await execAsync(["systemctl", action])
    } catch {
      setPowerError(POWER_ERROR[action])
    }
    return
  }

  // reboot/poweroff: liberar NUESTRO bloqueo limpiamente antes de la
  // acción. Si gjs retiene ext-session-lock mientras logind mata la
  // sesión, Hyprland muestra su pantalla de crash. Soltando primero,
  // el compositor desbloquea normal y la máquina se apaga/reinicia limpia.
  try {
    lockInstance?.unlock()
  } catch {}

  // 600 ms para que el compositor procese el unlock (destruir superficies)
  // antes de que logind mate la sesión.
  GLib.timeout_add(GLib.PRIORITY_DEFAULT, 600, () => {
    execAsync(["systemctl", action]).catch(() => {
      setPowerError(POWER_ERROR[action])
    })
    return GLib.SOURCE_REMOVE
  })
}

export function fallbackToHyprlock(reason: string) {
  console.error(`[typetest-lock] ${reason}`)

  // Log persistente: si ext-session-lock falló, la ventana de exposición
  // hasta que hyprlock agarre la pantalla es inevitable (nadie retiene el
  // bloqueo), pero la causa queda registrada para diagnóstico.
  try {
    const logDir = `${GLib.get_home_dir()}/.local/state/typetest`
    GLib.mkdir_with_parents(logDir, 0o700)
    const file = Gio.File.new_for_path(`${logDir}/lock.log`)
    const stream = file.append_to(Gio.FileCreateFlags.NONE, null)
    stream.write_all(
      `${new Date().toISOString()} fallback hyprlock: ${reason}\n`,
      null,
    )
    stream.close(null)
  } catch {}

  const hyprlock = GLib.find_program_in_path("hyprlock")
  if (hyprlock) {
    try {
      Gio.Subprocess.new(
        [hyprlock],
        Gio.SubprocessFlags.STDOUT_SILENCE | Gio.SubprocessFlags.STDERR_SILENCE,
      )
    } catch (err) {
      console.error(`[typetest-lock] no se pudo lanzar hyprlock: ${err}`)
    }
  }

  execAsync([
    "notify-send",
    "-u",
    "critical",
    tx("Bloqueo de sesión"),
    tx("No se pudo usar la pantalla de bloqueo de TypeTest. Revisa el log."),
  ]).catch(() => {})
}

function disposeInstance(instance: Gtk4SessionLock.Instance) {
  if (lockInstance === instance) lockInstance = null
  // Sin run_dispose manual: el GC de GJS recoge la instancia al soltar la
  // referencia; un dispose manual arriesga doble dispose.
}

function listenForLogindLock() {
  try {
    const bus = Gio.DBus.system
    const reply = bus.call_sync(
      "org.freedesktop.login1",
      "/org/freedesktop/login1",
      "org.freedesktop.login1.Manager",
      "GetSession",
      new GLib.Variant("(s)", ["auto"]),
      new GLib.VariantType("(o)"),
      Gio.DBusCallFlags.NONE,
      -1,
      null,
    )
    const [sessionPath] = reply.deep_unpack() as [string]

    logindProxy = Gio.DBusProxy.new_sync(
      bus,
      Gio.DBusProxyFlags.NONE,
      null,
      "org.freedesktop.login1",
      sessionPath,
      "org.freedesktop.login1.Session",
      null,
    )

    logindProxy.connect("g-signal", (_proxy, _sender, signal) => {
      if (signal === "Lock") {
        openLockScreen()
      } else if (signal === "Unlock") {
        lockInstance?.unlock()
      }
    })
  } catch (err) {
    console.warn(`[typetest-lock] no se pudo escuchar a logind: ${err}`)
  }
}

// Libera nuestra instancia (si aún la retiene) y cae a hyprlock. Sin esto,
// un fallo al construir la ventana dejaba lockStarting=true para siempre:
// Super+L no hacía nada en absoluto, sin error visible ni fallback.
function unlockAndFallback(instance: Gtk4SessionLock.Instance, reason: string) {
  lockStarting = false
  lockedByUs = false
  setLockVisible(false)
  setBarHiddenForLock(false)
  resetLockUi()
  disposeInstance(instance)
  try {
    instance.unlock()
  } catch {}
  GLib.timeout_add(GLib.PRIORITY_DEFAULT, 500, () => {
    fallbackToHyprlock(reason)
    return GLib.SOURCE_REMOVE
  })
}

function buildLockWindow(
  instance: Gtk4SessionLock.Instance,
  monitor: Gdk.Monitor,
) {
  if (lockInstance !== instance) return

  const display = Gdk.Display.get_default()
  const firstMonitor = display?.get_monitors().get_item(0) as
    Gdk.Monitor | undefined
  const primaryConnector = firstMonitor?.get_connector() ?? ""
  const isPrimary = monitor.get_connector() === primaryConnector
  const compact = monitor.get_geometry().width < 1280
  // Tamaño lógico (ya con la escala): un portátil 1080p al 125 % mide 864 px de alto.
  const fit = lockFitFor(monitor.get_geometry().height)

  const win = Gtk.ApplicationWindow.new(app)
  win.set_decorated(false)
  // OJO: nunca set_resizable(false). La librería redimensiona la ventana
  // al tamaño del monitor; impedírselo provoca un error de protocolo
  // Wayland (EINVAL) que mata el proceso gjs con la sesión bloqueada.
  win.add_css_class("lock-window")

  let disposeRoot: (() => void) | null = null
  try {
    createRoot((dispose) => {
      disposeRoot = dispose
      win.set_child(
        (
          <LockSurface isPrimary={isPrimary} compact={compact} fit={fit} />
        ) as unknown as Gtk.Widget,
      )
    })
  } catch (err) {
    console.error(`[typetest-lock] no se pudo construir la interfaz: ${err}`)
    win.destroy()
    unlockAndFallback(instance, "no se pudo construir la interfaz de bloqueo")
    return
  }

  win.connect("destroy", () => {
    disposeRoot?.()
    disposeRoot = null
  })

  instance.assign_window_to_monitor(win, monitor)

  // Sin grab_focus aquí: la ventana aún no está mapeada (la mapea la
  // librería al asignarla) y enfocar un entry sin toplevel dispara
  // gdk_toplevel_focus assertion + error de protocolo. El foco se pide
  // en el handler "locked", cuando la superficie ya está configurada.
}

export function openLockScreen() {
  if (lockedByUs) {
    focusPrimaryEntry()
    return
  }
  if (lockStarting) return

  resetLockUi()
  setLockVisible(false)

  let supported = false
  try {
    supported = Gtk4SessionLock.is_supported()
  } catch (err) {
    console.warn(
      `[typetest-lock] no se pudo comprobar ext-session-lock: ${err}`,
    )
  }

  if (!supported) {
    fallbackToHyprlock("ext-session-lock no está disponible")
    return
  }

  setBarHiddenForLock(true)
  refreshLockBackdrop()
  lockStarting = true
  startSessionLock()
}

function startSessionLock() {
  const instance = Gtk4SessionLock.Instance.new()
  lockInstance = instance

  instance.connect("monitor", (_instance, monitor) => {
    buildLockWindow(instance, monitor)
  })

  instance.connect("locked", () => {
    if (lockInstance !== instance) return
    lockStarting = false
    lockedByUs = true
    setLockVisible(true)
    scheduleLockFocus()
  })

  instance.connect("failed", () => {
    if (lockInstance !== instance) return
    setBarHiddenForLock(false)
    // unlockAndFallback (no fallback directo): hyprlock debe lanzarse
    // DESPUÉS de liberar esta instancia; si no, el compositor la
    // rechaza porque aún figura otro locker registrado.
    unlockAndFallback(instance, "no se pudo adquirir el bloqueo de sesión")
  })

  instance.connect("unlocked", () => {
    if (lockInstance !== instance) return
    lockStarting = false
    lockedByUs = false
    setLockVisible(false)
    setBarHiddenForLock(false)
    resetLockUi()
    disposeInstance(instance)
  })

  if (!instance.lock() && lockInstance === instance) {
    lockStarting = false
    setBarHiddenForLock(false)
    disposeInstance(instance)
    fallbackToHyprlock("ext-session-lock rechazó la petición")
    return
  }

  // Watchdog: si ni "locked" ni "failed" llegan en 8 s, la adquisición
  // está colgada (p. ej. ventana no asignada). Liberar y caer a hyprlock
  // en vez de dejar Super+L mudo para siempre.
  GLib.timeout_add(GLib.PRIORITY_DEFAULT, 8000, () => {
    if (lockStarting && lockInstance === instance) {
      unlockAndFallback(
        instance,
        "tiempo agotado adquiriendo el bloqueo de sesión",
      )
    }
    return GLib.SOURCE_REMOVE
  })
}

export function LockScreen() {
  if (lockInitDone) return
  lockInitDone = true
  listenForLogindLock()
  // Sin refreshLockBackdrop al arrancar: solo se genera al bloquear
  // (openLockScreen) o al aplicar un fondo nuevo.
}

export function LockSurface({
  isPrimary,
  compact,
  fit = "tall",
}: {
  isPrimary: boolean
  compact: boolean
  fit?: LockFit
}) {
  const userName = GLib.get_user_name() || tx("usuario")
  const [capsLockOn, setCapsLockOn] = createState(false)
  const syncCapsLock = () => {
    try {
      const kb = Gdk.Display.get_default()?.get_default_seat()?.get_keyboard()
      if (kb) setCapsLockOn(kb.get_caps_lock_state())
    } catch {}
  }
  syncCapsLock()

  return (
    <Gtk.Overlay hexpand vexpand>
      <Gtk.EventControllerKey
        onKeyPressed={(_, keyval, __, mod) => {
          if (keyval === Gdk.KEY_Caps_Lock) {
            GLib.idle_add(GLib.PRIORITY_DEFAULT, () => {
              syncCapsLock()
              return GLib.SOURCE_REMOVE
            })
          } else {
            setCapsLockOn((mod & Gdk.ModifierType.LOCK_MASK) !== 0)
          }
          if (keyval === Gdk.KEY_Escape) {
            if (pendingPower.get() !== null) {
              cancelPower()
            } else {
              clearPassInput()
              setLockError("")
              setShowLockPass(false)
            }
            focusPrimaryEntry()
            return true
          }
          const ctrl = (mod & Gdk.ModifierType.CONTROL_MASK) !== 0
          const alt = (mod & Gdk.ModifierType.ALT_MASK) !== 0
          const sup = (mod & Gdk.ModifierType.SUPER_MASK) !== 0
          const isS = keyval === Gdk.KEY_s || keyval === Gdk.KEY_S
          if (
            keyval === Gdk.KEY_Print ||
            (isS && ((ctrl && alt) || sup)) ||
            ((keyval === Gdk.KEY_k || keyval === Gdk.KEY_K) && ctrl && alt)
          ) {
            execAsync(["screenshot", "full"])
              .then(() => {
                setShotHint(tx("Captura guardada"))
                if (shotTimer !== null) GLib.source_remove(shotTimer)
                shotTimer = GLib.timeout_add(
                  GLib.PRIORITY_DEFAULT,
                  1600,
                  () => {
                    shotTimer = null
                    setShotHint("")
                    return GLib.SOURCE_REMOVE
                  },
                )
              })
              .catch(() => {})
            return true
          }
          return false
        }}
      />
      <Gtk.Picture
        cssClasses={["lock-backdrop"]}
        file={
          lockPicture((path) =>
            path ? Gio.File.new_for_path(path) : null,
          ) as unknown as Gio.File
        }
        contentFit={Gtk.ContentFit.COVER}
        canShrink
        hexpand
        vexpand
      />

      <box $type="overlay" cssClasses={["lock-live-glass"]} hexpand vexpand>
        <box
          cssClasses={compact ? ["lk-stage", "compact", fit] : ["lk-stage", fit]}
          orientation={Gtk.Orientation.VERTICAL}
          hexpand
          vexpand
        >
          {/* Hora y fecha */}
          <box orientation={Gtk.Orientation.VERTICAL} halign={Gtk.Align.CENTER} spacing={2} cssClasses={["lk-clock"]}>
            <label cssClasses={["lk-time"]} halign={Gtk.Align.CENTER} label={lockClock((c) => c.time)} />
            <label cssClasses={["lk-date"]} halign={Gtk.Align.CENTER} label={lockClock((c) => c.fullDate)} />
          </box>

          <box vexpand />
          {isPrimary ? <LockNotes fit={fit} /> : <box />}
          <box vexpand />

          {/* Acceso: tú y tu contraseña */}
          <box orientation={Gtk.Orientation.VERTICAL} halign={Gtk.Align.CENTER} spacing={12} visible={isPrimary}>
            <box
              cssClasses={["lk-avatar"]}
              halign={Gtk.Align.CENTER}
              valign={Gtk.Align.CENTER}
              hexpand={false}
              vexpand={false}
              widthRequest={AVATAR[fit]}
              heightRequest={AVATAR[fit]}
              overflow={Gtk.Overflow.HIDDEN}
            >
              {faceNow() ? (
                <image file={faceNow()} pixelSize={AVATAR[fit]} halign={Gtk.Align.CENTER} valign={Gtk.Align.CENTER} />
              ) : (
                <label
                  cssClasses={["lk-initial"]}
                  widthRequest={AVATAR[fit]}
                  heightRequest={AVATAR[fit]}
                  halign={Gtk.Align.CENTER}
                  valign={Gtk.Align.CENTER}
                  label={userName.slice(0, 1).toUpperCase()}
                />
              )}
            </box>
            <label cssClasses={["lk-user"]} halign={Gtk.Align.CENTER} label={userName} />

            <box
              cssClasses={createComputed([lockError, lockChecking], (e, c) =>
                e ? ["lk-pass", "error"] : c ? ["lk-pass", "checking"] : ["lk-pass"],
              )}
              widthRequest={300}
              spacing={2}
              halign={Gtk.Align.CENTER}
            >
              <Gtk.Entry
                cssClasses={["lk-entry"]}
                hexpand
                placeholderText={tx("Contraseña")}
                sensitive={lockChecking((c) => !c)}
                $={(self: Gtk.Entry) => {
                  lockEntries.push(self)
                  if (isPrimary) primaryEntry = self
                  self.set_invisible_char("\u2022")
                  self.set_visibility(showLockPass.get())
                  self.connect("notify::text", () => {
                    if (syncingPass) return
                    const val = self.text
                    setLockPass(val)
                    if (lockError.get()) setLockError("")
                    syncingPass = true
                    for (const other of lockEntries) {
                      if (other !== self && other.text !== val) {
                        other.text = val
                      }
                    }
                    syncingPass = false
                  })
                  const uShow = showLockPass.subscribe(() => {
                    self.set_visibility(showLockPass.get())
                  })
                  self.connect("destroy", () => {
                    uShow()
                    const idx = lockEntries.indexOf(self)
                    if (idx >= 0) lockEntries.splice(idx, 1)
                    if (primaryEntry === self) primaryEntry = lockEntries[0] ?? null
                  })
                }}
                onActivate={() => verifyAndUnlock()}
              />
              <button
                cssClasses={["lk-icon-btn"]}
                focusable={false}
                visible={lockPass((p) => p.length > 0)}
                onClicked={() => {
                  setShowLockPass(!showLockPass.get())
                  focusPrimaryEntry()
                }}
              >
                <label cssClasses={["nf"]} label={showLockPass((v) => (v ? "\uf070" : "\uf06e"))} />
              </button>
              <button
                cssClasses={lockPass((p) => (p.length > 0 ? ["lk-go", "ready"] : ["lk-go"]))}
                focusable={false}
                sensitive={lockChecking((c) => !c)}
                onClicked={() => verifyAndUnlock()}
              >
                <label cssClasses={["nf"]} label={lockChecking((c) => (c ? "\uf110" : "\uf061"))} />
              </button>
            </box>

            {/* Una sola línea: solo dice algo cuando hay algo que decir */}
            <label
              cssClasses={lockError((e) => (e ? ["lk-status", "error"] : ["lk-status"]))}
              halign={Gtk.Align.CENTER}
              label={createComputed([lockError, capsLockOn], (e, caps) =>
                e ? e : caps ? tx("Bloq Mayús activado") : " ",
              )}
            />
          </box>

          <box heightRequest={compact ? Math.min(28, FOOT_GAP[fit]) : FOOT_GAP[fit]} />

          {/* Pie: lo que suena a la izquierda, apagar a la derecha */}
          <centerbox cssClasses={["lk-foot"]} visible={isPrimary}>
            <box $type="start" cssClasses={["lk-media"]} spacing={10} visible={mediaState((m) => m.hasPlayer)} valign={Gtk.Align.CENTER}>
              <button
                cssClasses={["lk-icon-btn"]}
                focusable={false}
                sensitive={mediaState((m) => m.canControl)}
                onClicked={() => mediaPlayPause()}
              >
                <label cssClasses={["nf"]} label={mediaState((m) => (m.status === "Playing" ? "\uf04c" : "\uf04b"))} />
              </button>
              <label
                cssClasses={["lk-media-text"]}
                ellipsize={Pango.EllipsizeMode.END}
                maxWidthChars={34}
                label={mediaState((m) => (m.artist ? `${m.title} · ${m.artist}` : m.title))}
              />
            </box>
            <box $type="end" spacing={6} valign={Gtk.Align.CENTER}>
              <box spacing={6} visible={pendingPower((p) => p !== null)} cssClasses={["lk-confirm"]}>
                <label
                  cssClasses={["lk-confirm-lbl"]}
                  label={pendingPower((p) =>
                    p === "reboot" ? tx("¿Reiniciar?") : p === "poweroff" ? tx("¿Apagar?") : tx("¿Suspender?"),
                  )}
                />
                <button
                  cssClasses={["lk-confirm-yes"]}
                  focusable={false}
                  onClicked={() => {
                    const action = pendingPower.get()
                    if (action) void runPower(action)
                  }}
                >
                  <label label={tx("Sí")} />
                </button>
                <button
                  cssClasses={["lk-confirm-no"]}
                  focusable={false}
                  onClicked={() => {
                    cancelPower()
                    focusPrimaryEntry()
                  }}
                >
                  <label label={tx("No")} />
                </button>
              </box>
              <box spacing={6} visible={pendingPower((p) => p === null)}>
                {(["suspend", "reboot", "poweroff"] as const).map((action) => (
                  <button
                    cssClasses={["lk-power"]}
                    focusable={false}
                    tooltipText={action === "suspend" ? tx("Suspender") : action === "reboot" ? tx("Reiniciar") : tx("Apagar")}
                    onClicked={() => armPower(action)}
                  >
                    <label cssClasses={["nf"]} label={action === "suspend" ? "\uf186" : action === "reboot" ? "\uf021" : "\uf011"} />
                  </button>
                ))}
              </box>
            </box>
          </centerbox>
          <label
            cssClasses={["lk-power-err"]}
            halign={Gtk.Align.END}
            visible={powerError((e) => e.length > 0)}
            label={powerError}
          />
        </box>
      </box>

      {/* Aviso sutil de captura abajo a la derecha */}
      <box
        $type="overlay"
        halign={Gtk.Align.END}
        valign={Gtk.Align.END}
        cssClasses={["lock-power-bar"]}
        visible={shotHint((s) => s.length > 0)}
      >
        <label cssClasses={["lock-confirm-lbl"]} label={shotHint} />
      </box>
    </Gtk.Overlay>
  )
}

/** Abre la pantalla de bloqueo en una ventana normal, para verla sin bloquear la sesión. */
export function previewLockScreen() {
  previewOnly = true
  const win = new Gtk.Window({ title: "Vista previa del bloqueo", defaultWidth: 1600, defaultHeight: 900 })
  win.add_css_class("lock-window")
  app.add_window(win)
  const keys = new Gtk.EventControllerKey()
  keys.propagationPhase = Gtk.PropagationPhase.CAPTURE
  keys.connect("key-pressed", (_c, key) => {
    if (key !== Gdk.KEY_q || !(keys.get_current_event_state() & Gdk.ModifierType.CONTROL_MASK)) return false
    win.close()
    return true
  })
  win.add_controller(keys)
  createRoot((dispose) => {
    win.set_child((<LockSurface isPrimary compact={false} />) as unknown as Gtk.Widget)
    win.connect("destroy", () => {
      dispose()
      previewOnly = false
    })
  })
  win.present()
}
