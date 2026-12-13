import { tx } from "../i18n"
import Gio from "gi://Gio"
import GLib from "gi://GLib"
import Pango from "gi://Pango"
import Gtk4SessionLock from "gi://Gtk4SessionLock?version=1.0"
import { Accessor, createRoot, createState } from "ags"
import { createPoll } from "ags/time"
import { Gtk, Gdk } from "ags/gtk4"
import { execAsync } from "ags/process"
import app from "ags/gtk4/app"
import {
  ICONS_DIR,
  PROJECT_DIR,
  state,
  volState,
  stepVolumeLive,
  toggleMuteLive,
} from "../services/state"
import {
  mediaState,
  mediaPlayPause,
  mediaNext,
  mediaPrev,
  formatMediaTime,
} from "../services/media"

const SCRIPTS_DIR = `${PROJECT_DIR}/scripts`
const PASS_SCRIPT = `${SCRIPTS_DIR}/check_pass.py`
const BLUR_SCRIPT = `${SCRIPTS_DIR}/blur_lock_wall.py`
const ARCH_ASSET = `${PROJECT_DIR}/assets/mac-iso.svg`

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

function readUptimeShort(): string {
  try {
    const [ok, bytes] = GLib.file_get_contents("/proc/uptime")
    if (!ok) return "—"
    const sec = Number.parseFloat(
      new TextDecoder().decode(bytes).split(" ")[0] ?? "0",
    )
    const h = Math.floor(sec / 3600)
    const m = Math.floor((sec % 3600) / 60)
    return h > 0 ? `${h}h ${m}m` : `${m}m`
  } catch {
    return "—"
  }
}

function readKernelVersion(): string {
  try {
    const [ok, bytes] = GLib.file_get_contents("/proc/sys/kernel/osrelease")
    if (!ok) return "Linux"
    return new TextDecoder().decode(bytes).trim().split("-")[0] || "Linux"
  } catch {
    return "Linux"
  }
}

const HOST_NAME = GLib.get_host_name() || "archlinux"
const KERNEL_VER = readKernelVersion()

const lockClock = createPoll(
  { time: "", fullDate: "", uptime: "" },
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
      uptime: readUptimeShort(),
    }
  },
)

function LockResourceRow({
  label,
  value,
  fraction,
}: {
  label: string
  value: Accessor<string>
  fraction: Accessor<number>
}) {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={5}>
      <centerbox>
        <label $type="start" cssClasses={["lock-res-lbl"]} label={label} />
        <label $type="end" cssClasses={["lock-res-val"]} label={value} />
      </centerbox>
      <Gtk.ProgressBar cssClasses={["thin-bar"]} fraction={fraction} />
    </box>
  )
}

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
          <LockSurface isPrimary={isPrimary} compact={compact} />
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

function LockSurface({
  isPrimary,
  compact,
}: {
  isPrimary: boolean
  compact: boolean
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
          lockBackdrop((path) =>
            path ? Gio.File.new_for_path(path) : null,
          ) as unknown as Gio.File
        }
        contentFit={Gtk.ContentFit.COVER}
        canShrink
        hexpand
        vexpand
      />

      <box $type="overlay" cssClasses={["lock-live-glass"]} hexpand vexpand>
        {/* Composición con aire: columnas laterales a 64px de los bordes y reloj+login protagonista en el centro */}
        <centerbox cssClasses={["lock-stage"]} hexpand vexpand>
          {/* COLUMNA IZQUIERDA (300px): Arch Linux + Multimedia (solo monitor principal) */}
          <box
            $type="start"
            cssClasses={["lock-col"]}
            orientation={Gtk.Orientation.VERTICAL}
            valign={Gtk.Align.CENTER}
            widthRequest={300}
            spacing={16}
            homogeneous
            visible={isPrimary && !compact}
          >
            {/* Tarjeta Arch Linux */}
            <box
              cssClasses={["lock-card"]}
              orientation={Gtk.Orientation.VERTICAL}
              valign={Gtk.Align.FILL}
              spacing={12}
            >
              <centerbox>
                <box $type="start" spacing={8} valign={Gtk.Align.CENTER}>
                  <image
                    file={ARCH_ASSET}
                    pixelSize={14}
                    cssClasses={["lock-arch-icon"]}
                    valign={Gtk.Align.CENTER}
                  />
                  <label cssClasses={["lock-section-tag"]} label="Arch Linux" />
                </box>
                <label
                  $type="end"
                  cssClasses={["lock-user-sub"]}
                  label={`${userName}@${HOST_NAME}`}
                />
              </centerbox>
              <box cssClasses={["lock-sep"]} />
              <box
                orientation={Gtk.Orientation.VERTICAL}
                valign={Gtk.Align.CENTER}
                vexpand
                spacing={10}
              >
                <centerbox valign={Gtk.Align.CENTER}>
                  <label
                    $type="start"
                    cssClasses={["lock-kv-key"]}
                    label="WM"
                  />
                  <label
                    $type="end"
                    cssClasses={["lock-kv-val"]}
                    label="Hyprland"
                  />
                </centerbox>
                <centerbox valign={Gtk.Align.CENTER}>
                  <label
                    $type="start"
                    cssClasses={["lock-kv-key"]}
                    label={tx("Kernel")}
                  />
                  <label
                    $type="end"
                    cssClasses={["lock-kv-val"]}
                    label={KERNEL_VER}
                  />
                </centerbox>
                <centerbox valign={Gtk.Align.CENTER}>
                  <label
                    $type="start"
                    cssClasses={["lock-kv-key"]}
                    label={tx("Tiempo activo")}
                  />
                  <label
                    $type="end"
                    cssClasses={["lock-kv-val"]}
                    label={lockClock((c) => c.uptime)}
                  />
                </centerbox>
              </box>
            </box>

            {/* Tarjeta Multimedia (Spotify / MPRIS) */}
            <box
              cssClasses={["lock-card"]}
              orientation={Gtk.Orientation.VERTICAL}
              valign={Gtk.Align.FILL}
              spacing={12}
            >
              <centerbox>
                <label
                  $type="start"
                  cssClasses={["lock-section-tag"]}
                  label={mediaState((m) =>
                    m.hasPlayer ? m.playerName : tx("Multimedia"),
                  )}
                />
                <label
                  $type="end"
                  cssClasses={["lock-user-sub"]}
                  label={mediaState((m) =>
                    !m.hasPlayer
                      ? tx("Inactivo")
                      : m.status === "Playing"
                        ? tx("Reproduciendo")
                        : tx("En pausa"),
                  )}
                />
              </centerbox>

              <box cssClasses={["lock-sep"]} />
              <box spacing={12} valign={Gtk.Align.CENTER} vexpand>
                <box
                  cssClasses={["media-art-box"]}
                  widthRequest={50}
                  heightRequest={50}
                  overflow={Gtk.Overflow.HIDDEN}
                  valign={Gtk.Align.CENTER}
                >
                  <image
                    cssClasses={["media-art-img"]}
                    visible={mediaState((m) => m.artPath.length > 0)}
                    file={mediaState((m) => m.artPath)}
                    pixelSize={48}
                    halign={Gtk.Align.CENTER}
                    valign={Gtk.Align.CENTER}
                  />
                  <image
                    file={`${ICONS_DIR}/music.svg`}
                    pixelSize={20}
                    visible={mediaState((m) => m.artPath.length === 0)}
                    cssClasses={["dim-icon"]}
                    hexpand
                    vexpand
                    halign={Gtk.Align.CENTER}
                    valign={Gtk.Align.CENTER}
                  />
                </box>
                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  valign={Gtk.Align.CENTER}
                  spacing={3}
                  hexpand
                >
                  <label
                    cssClasses={["media-title"]}
                    halign={Gtk.Align.START}
                    xalign={0}
                    ellipsize={Pango.EllipsizeMode.END}
                    maxWidthChars={19}
                    label={mediaState((m) =>
                      m.hasPlayer ? m.title : tx("Sin reproducción"),
                    )}
                  />
                  <label
                    cssClasses={["media-artist"]}
                    halign={Gtk.Align.START}
                    xalign={0}
                    ellipsize={Pango.EllipsizeMode.END}
                    maxWidthChars={21}
                    label={mediaState((m) =>
                      m.hasPlayer
                        ? m.artist || m.playerName
                        : tx("Abre Spotify o un reproductor"),
                    )}
                  />
                </box>
              </box>

              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={6}
                visible={mediaState((m) => m.hasPlayer)}
              >
                <Gtk.ProgressBar
                  cssClasses={["thin-bar"]}
                  visible={mediaState((m) => m.lengthSec > 0)}
                  fraction={mediaState((m) =>
                    m.lengthSec > 0
                      ? Math.max(0, Math.min(1, m.positionSec / m.lengthSec))
                      : 0,
                  )}
                />
                <box halign={Gtk.Align.CENTER} spacing={14}>
                  <button
                    focusable={false}
                    cssClasses={["media-ctrl-btn"]}
                    onClicked={() => mediaPrev()}
                  >
                    <label cssClasses={["nf"]} label={"\uf048"} />
                  </button>
                  <button
                    focusable={false}
                    cssClasses={["media-play-btn", "lock-media-play"]}
                    onClicked={() => mediaPlayPause()}
                  >
                    <label
                      cssClasses={["nf"]}
                      label={mediaState((m) =>
                        m.status === "Playing" ? "\uf04c" : "\uf04b",
                      )}
                    />
                  </button>
                  <button
                    focusable={false}
                    cssClasses={["media-ctrl-btn"]}
                    onClicked={() => mediaNext()}
                  >
                    <label cssClasses={["nf"]} label={"\uf051"} />
                  </button>
                </box>
              </box>
            </box>
          </box>

          {/* COLUMNA CENTRAL: Reloj enorme en el tercio superior + 48px de aire + Tarjeta de login (380px) */}
          <box
            $type="center"
            cssClasses={["lock-center-col"]}
            orientation={Gtk.Orientation.VERTICAL}
            halign={Gtk.Align.CENTER}
            valign={Gtk.Align.CENTER}
            spacing={48}
          >
            <box
              orientation={Gtk.Orientation.VERTICAL}
              halign={Gtk.Align.CENTER}
              spacing={8}
            >
              <label
                cssClasses={["win-lock-time"]}
                halign={Gtk.Align.CENTER}
                xalign={0.5}
                label={lockClock((c) => c.time)}
              />
              <label
                cssClasses={["win-lock-date"]}
                halign={Gtk.Align.CENTER}
                xalign={0.5}
                label={lockClock((c) => c.fullDate)}
              />
            </box>

            {/* Tarjeta de acceso protagonista (412px, solo monitor principal) */}
            <box
              cssClasses={["lock-card", "lock-auth-card"]}
              orientation={Gtk.Orientation.VERTICAL}
              widthRequest={412}
              spacing={16}
              visible={isPrimary}
            >
              <centerbox valign={Gtk.Align.CENTER}>
                <box
                  $type="start"
                  spacing={12}
                  halign={Gtk.Align.START}
                  valign={Gtk.Align.CENTER}
                >
                  <box
                    cssClasses={["arch-avatar"]}
                    widthRequest={42}
                    heightRequest={42}
                    halign={Gtk.Align.START}
                    valign={Gtk.Align.CENTER}
                  >
                    <image
                      file={ARCH_ASSET}
                      pixelSize={19}
                      cssClasses={["lock-arch-icon"]}
                      halign={Gtk.Align.CENTER}
                      valign={Gtk.Align.CENTER}
                      hexpand
                    />
                  </box>
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    valign={Gtk.Align.CENTER}
                    spacing={2}
                  >
                    <label
                      cssClasses={["win-lock-user"]}
                      halign={Gtk.Align.START}
                      xalign={0}
                      label={userName}
                    />
                    <label
                      cssClasses={["lock-user-sub"]}
                      halign={Gtk.Align.START}
                      xalign={0}
                      label={lockChecking((c) =>
                        c ? tx("Verificando credenciales...") : tx("Sesión bloqueada"),
                      )}
                    />
                  </box>
                </box>

                <box
                  $type="end"
                  cssClasses={lockError((e) =>
                    e.length > 0
                      ? ["lock-auth-pill", "error"]
                      : ["lock-auth-pill"],
                  )}
                  spacing={6}
                  valign={Gtk.Align.CENTER}
                >
                  <label
                    cssClasses={["nf", "lock-auth-pill-ico"]}
                    label={lockChecking((c) => (c ? "\uf110" : "\uf023"))}
                  />
                  <label
                    cssClasses={["lock-auth-pill-lbl"]}
                    label={lockError((e) =>
                      e.length > 0 ? tx("Reintenta") : "PAM",
                    )}
                  />
                </box>
              </centerbox>

              <box cssClasses={["lock-sep"]} />

              <box
                cssClasses={lockError((e) =>
                  e.length > 0
                    ? ["win-pass-box", "error"]
                    : lockChecking.get()
                      ? ["win-pass-box", "checking"]
                      : ["win-pass-box"],
                )}
                spacing={6}
                halign={Gtk.Align.FILL}
                hexpand
              >
                <label
                  cssClasses={["nf", "win-pass-lead"]}
                  label={"\uf084"}
                  valign={Gtk.Align.CENTER}
                />
                <Gtk.Entry
                  cssClasses={showLockPass((v) =>
                    v ? ["win-pass-entry", "revealed"] : ["win-pass-entry"],
                  )}
                  hexpand
                  placeholderText={tx("Introduce tu contraseña")}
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
                      if (primaryEntry === self)
                        primaryEntry = lockEntries[0] ?? null
                    })
                  }}
                  onActivate={() => verifyAndUnlock()}
                />

                <button
                  cssClasses={["win-eye-btn"]}
                  focusable={false}
                  tooltipText={tx("Mostrar u ocultar contraseña")}
                  visible={lockPass((p) => p.length > 0)}
                  onClicked={() => {
                    setShowLockPass(!showLockPass.get())
                    focusPrimaryEntry()
                  }}
                >
                  <label
                    cssClasses={["nf"]}
                    label={showLockPass((v) => (v ? "\uf070" : "\uf06e"))}
                  />
                </button>

                <button
                  cssClasses={lockPass((p) =>
                    p.length > 0
                      ? ["win-submit-btn", "ready"]
                      : ["win-submit-btn"],
                  )}
                  focusable={false}
                  sensitive={lockChecking((c) => !c)}
                  tooltipText={tx("Desbloquear (Enter)")}
                  onClicked={() => verifyAndUnlock()}
                >
                  <label
                    cssClasses={["nf"]}
                    label={lockChecking((c) => (c ? "\uf110" : "\uf061"))}
                  />
                </button>
              </box>

              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={4}
                cssClasses={["lock-feedback-slot"]}
                valign={Gtk.Align.CENTER}
              >
                <box
                  spacing={6}
                  halign={Gtk.Align.CENTER}
                  visible={capsLockOn}
                >
                  <label
                    cssClasses={["nf", "lock-caps-warn"]}
                    label={"\uf071"}
                  />
                  <label
                    cssClasses={["lock-caps-warn"]}
                    label={tx("Bloq Mayús activado")}
                  />
                </box>

                <label
                  cssClasses={["win-lock-err"]}
                  halign={Gtk.Align.CENTER}
                  xalign={0.5}
                  visible={lockError((e) => e.length > 0)}
                  label={lockError}
                />

                <label
                  cssClasses={["lock-pass-hint"]}
                  halign={Gtk.Align.CENTER}
                  xalign={0.5}
                  visible={lockError((e) => e.length === 0)}
                  label={lockPass((p) =>
                    p.length > 0
                      ? tx("Enter para desbloquear · Esc para limpiar")
                      : tx("Escribe tu contraseña para continuar"),
                  )}
                />
              </box>
            </box>
          </box>

          {/* COLUMNA DERECHA (300px): Sistema + Audio y energía (solo monitor principal) */}
          <box
            $type="end"
            cssClasses={["lock-col"]}
            orientation={Gtk.Orientation.VERTICAL}
            valign={Gtk.Align.CENTER}
            widthRequest={300}
            spacing={16}
            homogeneous
            visible={isPrimary && !compact}
          >
            {/* Tarjeta Sistema */}
            <box
              cssClasses={["lock-card"]}
              orientation={Gtk.Orientation.VERTICAL}
              valign={Gtk.Align.FILL}
              spacing={12}
            >
              <centerbox>
                <label
                  $type="start"
                  cssClasses={["lock-section-tag"]}
                  label={tx("Sistema")}
                />
                <label
                  $type="end"
                  cssClasses={["lock-user-sub", "mono"]}
                  label={state((s) => `${s.temp}°C`)}
                />
              </centerbox>
              <box cssClasses={["lock-sep"]} />
              <box
                orientation={Gtk.Orientation.VERTICAL}
                valign={Gtk.Align.CENTER}
                vexpand
                spacing={10}
              >
                <LockResourceRow
                  label="CPU"
                  value={state((s) => `${s.cpu}%`)}
                  fraction={state((s) => Math.max(0, Math.min(1, s.cpu / 100)))}
                />
                <LockResourceRow
                  label={tx("Memoria")}
                  value={state(
                    (s) =>
                      `${s.mem_used_gb.toFixed(1)} / ${s.mem_total_gb.toFixed(0)} GB`,
                  )}
                  fraction={state((s) =>
                    Math.max(0, Math.min(1, s.mem_pct / 100)),
                  )}
                />
                <LockResourceRow
                  label={tx("Disco")}
                  value={state((s) => `${s.disk_pct}%`)}
                  fraction={state((s) =>
                    Math.max(0, Math.min(1, s.disk_pct / 100)),
                  )}
                />
              </box>
            </box>

            {/* Tarjeta Audio y energía (botones cuadrados 72px, sin estirar) */}
            <box
              cssClasses={["lock-card"]}
              orientation={Gtk.Orientation.VERTICAL}
              valign={Gtk.Align.FILL}
              spacing={12}
            >
              <centerbox>
                <label
                  $type="start"
                  cssClasses={["lock-section-tag"]}
                  label={tx("Audio y energía")}
                />
                <button
                  $type="end"
                  focusable={false}
                  cssClasses={["lock-mute-pill"]}
                  tooltipText={tx("Click: silenciar · Rueda: ±5% volumen")}
                  onClicked={() => toggleMuteLive()}
                >
                  <Gtk.EventControllerScroll
                    flags={Gtk.EventControllerScrollFlags.VERTICAL}
                    onScroll={(_, __, dy) => {
                      stepVolumeLive(dy < 0 ? 5 : -5)
                      return true
                    }}
                  />
                  <box spacing={5} valign={Gtk.Align.CENTER}>
                    <image
                      file={`${ICONS_DIR}/vol.svg`}
                      pixelSize={12}
                      cssClasses={volState((v) =>
                        v.muted ? ["dim-icon"] : [],
                      )}
                    />
                    <label
                      cssClasses={["lock-kv-val"]}
                      label={volState((v) => (v.muted ? tx("Mute") : `${v.vol}%`))}
                    />
                  </box>
                </button>
              </centerbox>

              <box cssClasses={["lock-sep"]} />

              <box spacing={8} homogeneous valign={Gtk.Align.CENTER} vexpand>
                <button
                  focusable={false}
                  cssClasses={pendingPower((p) =>
                    p === "suspend"
                      ? ["lock-pwr-tile", "armed"]
                      : ["lock-pwr-tile"],
                  )}
                  onClicked={() => armPower("suspend")}
                >
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    spacing={6}
                    halign={Gtk.Align.CENTER}
                    valign={Gtk.Align.CENTER}
                  >
                    <label
                      cssClasses={["nf", "lock-pwr-ico"]}
                      label={"\uf186"}
                    />
                    <label cssClasses={["lock-pwr-lbl"]} label={tx("Suspender")} />
                  </box>
                </button>
                <button
                  focusable={false}
                  cssClasses={pendingPower((p) =>
                    p === "reboot"
                      ? ["lock-pwr-tile", "armed"]
                      : ["lock-pwr-tile"],
                  )}
                  onClicked={() => armPower("reboot")}
                >
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    spacing={6}
                    halign={Gtk.Align.CENTER}
                    valign={Gtk.Align.CENTER}
                  >
                    <label
                      cssClasses={["nf", "lock-pwr-ico"]}
                      label={"\uf021"}
                    />
                    <label cssClasses={["lock-pwr-lbl"]} label={tx("Reiniciar")} />
                  </box>
                </button>
                <button
                  focusable={false}
                  cssClasses={pendingPower((p) =>
                    p === "poweroff"
                      ? ["lock-pwr-tile", "armed"]
                      : ["lock-pwr-tile"],
                  )}
                  onClicked={() => armPower("poweroff")}
                >
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    spacing={6}
                    halign={Gtk.Align.CENTER}
                    valign={Gtk.Align.CENTER}
                  >
                    <label
                      cssClasses={["nf", "lock-pwr-ico"]}
                      label={"\uf011"}
                    />
                    <label cssClasses={["lock-pwr-lbl"]} label={tx("Apagar")} />
                  </box>
                </button>
              </box>

              <box
                cssClasses={["lock-power-confirm"]}
                spacing={8}
                visible={pendingPower((p) => p !== null)}
              >
                <label
                  cssClasses={["lock-confirm-lbl"]}
                  hexpand
                  halign={Gtk.Align.START}
                  label={pendingPower((p) =>
                    p === "reboot"
                      ? tx("¿Reiniciar?")
                      : p === "poweroff"
                        ? tx("¿Apagar?")
                        : tx("¿Suspender?"),
                  )}
                />
                <button
                  cssClasses={["lock-confirm-btn"]}
                  focusable={false}
                  onClicked={() => {
                    const action = pendingPower.get()
                    if (action) void runPower(action)
                  }}
                >
                  <label label={tx("Sí")} />
                </button>
                <button
                  cssClasses={["lock-cancel-btn"]}
                  focusable={false}
                  onClicked={() => {
                    cancelPower()
                    focusPrimaryEntry()
                  }}
                >
                  <label label={tx("No")} />
                </button>
              </box>

              <label
                cssClasses={["lock-power-err"]}
                halign={Gtk.Align.START}
                visible={powerError((e) => e.length > 0)}
                label={powerError}
              />
            </box>
          </box>
        </centerbox>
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
