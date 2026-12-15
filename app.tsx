import GLib from "gi://GLib"
import { openSetup, pendingSetup, setupNeverRun } from "./src/apps/setup/Setup"
import { countThisMachine, sendCrashReports } from "./src/apps/settings/Reports"
import { startTimezoneSync } from "./src/services/timezone"
import { askSecurityPassword } from "./src/apps/settings/Security"
import { mediaNext, mediaPlayPause, mediaPrev, mediaSeekBy, mediaState } from "./src/services/media"
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { execAsync } from "ags/process"
import style from "./style.css"
import { syncThemeWithWallpaper } from "./src/services/theme"
import { Bar } from "./src/shell/bar/Bar"
import { Popovers } from "./src/shell/popovers/Popovers"
import { removeIoBoxRef, toggleModule } from "./src/services/state"
import { LockScreen, openLockScreen, previewLockScreen } from "./src/shell/lockscreen/LockScreen"
import {
  applyRandomWallpaper,
  openFondosModal,
  setFondosMonitor,
  toggleFondosModal,
} from "./src/apps/fondos/Fondos"
import {
  setSettingsMonitor,
  toggleSettingsModal,
} from "./src/apps/settings/Settings"
import {
  setTaskManagerMonitor,
  openTaskManager,
  toggleTaskManager,
} from "./src/apps/taskmanager/TaskManager"
import {
  openWelcomeModal,
  setWelcomeMonitor,
  toggleWelcomeModal,
} from "./src/apps/welcome/Welcome"
import {
  openUpdaterModal,
  askPassword,
  setUpdaterMonitor,
} from "./src/apps/updater/UpdaterModal"
import { Osd } from "./src/shell/osd/Osd"
import { initDesktopServices } from "./src/services/desktop"
import { startCommunity } from "./src/services/community"
import { openChat, toggleChat } from "./src/apps/community/ChatWindow"
import { previewAvatarCrop } from "./src/apps/community/AvatarCrop"
import { startChatNotifications } from "./src/apps/community/notify"
import {
  initNotifications,
  toggleNotifications,
} from "./src/shell/notifications/Notifications"
import { initTray } from "./src/shell/tray/Tray"
import {
  applyWindowClasses,
  initSettingsRuntime,
  refreshBrightness,
  showOsd,
  toggleMicMute,
  userSettings,
} from "./src/services/settings"
import {
  checkFirstRunOrUpdated,
  isNewBoot,
  startUpdateChecker,
} from "./src/services/updater"

const monitorWindows = new Map<string, Astal.Window[]>()
let blurDisabled = false

function applyAccessibilityClasses(win: Gtk.Window) {
  const settings = Gtk.Settings.get_default()
  if (settings && !settings.gtk_enable_animations) {
    win.add_css_class("reduced-motion")
  }
  if (blurDisabled) {
    win.add_css_class("reduced-transparency")
  }
}

function monitorKey(monitor: Gdk.Monitor, idx: number): string {
  return monitor.get_connector() ?? `monitor-${idx}`
}

function addMonitorWindows(monitor: Gdk.Monitor, idx: number) {
  const key = monitorKey(monitor, idx)
  if (monitorWindows.has(key)) return
  const wins: Astal.Window[] = [
    Bar(monitor),
    ...Popovers(monitor),
    Osd(monitor),
  ]
  for (const w of wins) applyAccessibilityClasses(w)
  monitorWindows.set(key, wins)
}

function removeMonitorWindows(key: string) {
  const wins = monitorWindows.get(key)
  if (!wins) return
  for (const win of wins) {
    try {
      win.close()
    } catch {}
  }
  monitorWindows.delete(key)
  removeIoBoxRef(key)
}

app.start({
  instanceName: "typetest",
  css: style,
  main() {
    // GTK ya ha leído el modo de dibujo: que no lo hereden las apps que se
    // abran desde la barra (se quedarían sin GPU).
    if (GLib.getenv("MACDOTS_CAIRO")) {
      for (const v of ["GSK_RENDERER", "GDK_DISABLE", "MACDOTS_CAIRO"]) {
        GLib.unsetenv(v)
      }
    }
    syncThemeWithWallpaper()
    // Las ventanas que se crean después heredan los ajustes de accesibilidad.
    app.connect("window-added", (_app: unknown, win: Gtk.Window) => {
      applyWindowClasses(userSettings.get())
      applyAccessibilityClasses(win)
    })
    app
      .get_monitors()
      .forEach((monitor, idx) => addMonitorWindows(monitor, idx))
    LockScreen()
    initSettingsRuntime()
    initDesktopServices()
    void initNotifications()
    void initTray()
    startUpdateChecker()
    startCommunity()
    startTimezoneSync()
    // Fallos de la shell: al minuto de arrancar y después cada media hora.
    GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 60, () => {
      sendCrashReports()
      countThisMachine()
      return GLib.SOURCE_REMOVE
    })
    GLib.timeout_add_seconds(GLib.PRIORITY_LOW, 1800, () => {
      sendCrashReports()
      return GLib.SOURCE_CONTINUE
    })
    startChatNotifications(openChat)

    // Abrir Bienvenida en primera instalación o Novedades tras actualizar
    GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1200, () => {
      void checkFirstRunOrUpdated().then((kind) => {
        // Siempre se apunta el arranque, para no abrirla al reiniciar la shell.
        const boot = isNewBoot()
        // Primera vez (o a medias tras cambiar el idioma): el asistente, como un sistema nuevo.
        // Quien actualiza desde una versión sin asistente también lo ve una vez.
        if (kind === "first" || pendingSetup() || (kind === "updated" && setupNeverRun())) openSetup()
        else if (kind === "updated") openWelcomeModal("novedades")
        else if (boot && userSettings.get().welcomeOnBoot) openWelcomeModal("bienvenida")
      })
      return GLib.SOURCE_REMOVE
    })

    // Plan B de legibilidad: si el blur de Hyprland está desactivado,
    // subir automáticamente la opacidad de las superficies de cristal.
    execAsync(["hyprctl", "getoption", "decoration:blur:enabled"])
      .then((out) => {
        if (out.includes("int: 0")) {
          blurDisabled = true
          for (const wins of monitorWindows.values()) {
            for (const w of wins) w.add_css_class("reduced-transparency")
          }
        }
      })
      .catch(() => {})

    // Hotplug por reconciliación periódica: en este stack no hay
    // señal usable (GdkWaylandDisplay no emite monitor-added y
    // app.get_monitors() es un array JS sin connect). Cada 5s se
    // compara el conjunto actual de conectores con monitorWindows.
    const reconcile = () => {
      const monitors = app.get_monitors()
      const current = new Set<string>()
      monitors.forEach((monitor, idx) => {
        current.add(monitorKey(monitor, idx))
        addMonitorWindows(monitor, idx)
      })
      for (const key of [...monitorWindows.keys()]) {
        if (!current.has(key)) removeMonitorWindows(key)
      }
      if (monitors.length > 0) {
        setFondosMonitor(monitors[0])
        setSettingsMonitor(monitors[0])
        setTaskManagerMonitor(monitors[0])
        setWelcomeMonitor(monitors[0])
        setUpdaterMonitor(monitors[0])
      }
    }
    GLib.timeout_add(GLib.PRIORITY_DEFAULT, 5000, () => {
      reconcile()
      return GLib.SOURCE_CONTINUE
    })
  },
  requestHandler(request, res) {
    const cmd = (
      Array.isArray(request) ? request.join(" ") : String(request)
    ).trim()
    const [verb, arg] = cmd.split(/\s+/)
    if (verb === "setup") {
      openSetup((arg as never) || "hola")
      return res("setup")
    }
    if (cmd === "lock-preview") {
      previewLockScreen()
      return res("lock-preview")
    }
    if (cmd === "lock") {
      openLockScreen()
      return res("locked")
    }
    if (cmd === "fondos") {
      openFondosModal()
      return res("fondos-open")
    }
    if (verb === "toggle-fondos" && arg === "aleatorio") {
      void applyRandomWallpaper()
      return res("fondo-aleatorio")
    }
    if (cmd === "toggle-fondos") {
      toggleFondosModal()
      return res("fondos-toggled")
    }
    if (verb === "toggle-settings" || verb === "settings") {
      toggleSettingsModal(arg as never)
      return res("settings-toggled")
    }
    if (cmd === "open-wifi") {
      toggleSettingsModal("red")
      return res("wifi-toggled")
    }
    if (cmd === "open-bluetooth") {
      toggleSettingsModal("bluetooth")
      return res("bluetooth-toggled")
    }
    if (cmd === "open-audio") {
      toggleSettingsModal("audio")
      return res("audio-toggled")
    }
    if (cmd === "open-power") {
      toggleSettingsModal("sistema")
      return res("power-toggled")
    }
    if (verb === "toggle-help" || verb === "help" || verb === "welcome") {
      toggleWelcomeModal()
      return res("help-toggled")
    }
    if (verb === "toggle-taskmanager" || verb === "taskmanager") {
      if (arg === "open") openTaskManager()
      else toggleTaskManager()
      return res("taskmanager-toggled")
    }
    if (cmd === "clave-lista") return res("si")
    if (cmd === "clave-seguridad") {
      askSecurityPassword(res)
      return
    }
    if (cmd === "clave") {
      askPassword(res)
      return
    }
    if (verb === "updater" || verb === "toggle-updater") {
      openUpdaterModal(arg === "run")
      return res("updater-opened")
    }
    if (verb === "module" && arg) {
      toggleModule(arg as never, app.get_monitors()[0]?.get_connector() ?? "")
      return res("module-toggled")
    }
    if (verb === "avatar-crop-test" && arg) {
      previewAvatarCrop(arg)
      return res("avatar-crop-opened")
    }
    // Controles del reproductor que enseña la barra (para atajos y pruebas).
    if (verb === "media") {
      const extra = cmd.split(/\s+/)[2]
      if (arg === "play-pause") mediaPlayPause()
      else if (arg === "next") mediaNext()
      else if (arg === "prev") mediaPrev()
      else if (arg === "seek-by" && extra) mediaSeekBy(Number(extra) || 0)
      else if (arg === "estado") {
        const m = mediaState.get()
        return res(JSON.stringify({ player: m.selectedPlayer, status: m.status, title: m.title, length: m.lengthSec,
          position: m.positionSec, canSeek: m.canSeek, canNext: m.canNext, hasLoop: m.hasLoop,
          sourceIcon: m.sourceIcon, appIcon: m.appIcon, art: m.artPath }))
      } else return res("media: play-pause | next | prev | seek-by N | estado")
      return res("ok")
    }
    if (verb === "chat") {
      if (arg === "open") openChat()
      else toggleChat()
      return res("chat-toggled")
    }
    if (cmd === "notifications") {
      toggleNotifications()
      return res("notifications-toggled")
    }
    if (cmd === "osd-brightness") {
      void refreshBrightness().then((pct) => {
        if (pct !== null) showOsd("brightness", pct, false)
      })
      return res("osd-brightness")
    }
    if (cmd === "osd-mic") {
      toggleMicMute()
      return res("osd-mic")
    }
    return res("unknown")
  },
})
