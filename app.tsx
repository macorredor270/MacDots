import GLib from "gi://GLib"
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { execAsync } from "ags/process"
import style from "./style.css"
import { syncThemeWithWallpaper } from "./src/services/theme"
import { Bar } from "./src/bar/Bar"
import { Popovers } from "./src/popovers/Popovers"
import { removeIoBoxRef, toggleModule } from "./src/services/state"
import { LockScreen, openLockScreen } from "./src/lockscreen/LockScreen"
import {
  applyRandomWallpaper,
  openFondosModal,
  setFondosMonitor,
  toggleFondosModal,
} from "./src/fondos/Fondos"
import {
  setSettingsMonitor,
  toggleSettingsModal,
} from "./src/settings/Settings"
import {
  setTaskManagerMonitor,
  openTaskManager,
  toggleTaskManager,
} from "./src/taskmanager/TaskManager"
import {
  openWelcomeModal,
  setWelcomeMonitor,
  toggleWelcomeModal,
} from "./src/welcome/Welcome"
import {
  openUpdaterModal,
  askPassword,
  setUpdaterMonitor,
} from "./src/updater/UpdaterModal"
import { Osd } from "./src/osd/Osd"
import { initDesktopServices } from "./src/services/desktop"
import { startCommunity } from "./src/services/community"
import { openChat, toggleChat } from "./src/community/ChatWindow"
import { previewAvatarCrop } from "./src/community/AvatarCrop"
import { startChatNotifications } from "./src/community/notify"
import {
  initNotifications,
  toggleNotifications,
} from "./src/notifications/Notifications"
import { initTray } from "./src/tray/Tray"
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
    startChatNotifications(openChat)

    // Abrir Bienvenida en primera instalación o Novedades tras actualizar
    GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1200, () => {
      void checkFirstRunOrUpdated().then((kind) => {
        // Siempre se apunta el arranque, para no abrirla al reiniciar la shell.
        const boot = isNewBoot()
        if (kind === "first") openWelcomeModal("bienvenida")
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
