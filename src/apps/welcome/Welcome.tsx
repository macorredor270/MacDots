import { tx } from "../../i18n"
import { fit } from "../../services/fit"
import GLib from "gi://GLib"
import Pango from "gi://Pango"
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { For, createComputed, createState, createRoot } from "ags"
import { execAsync } from "ags/process"
import {
  ICONS_DIR,
  PROJECT_DIR,
  activeModule,
  closeAllModules,
  state as shellState,
} from "../../services/state"
import {
  DiagItem,
  diagItems,
  runSystemDiagnostics,
} from "../../services/diagnostics"
import {
  checkRemoteUpdate,
  getLocalHeadSha,
  getRecentChangelog,
  markWelcomeSeen,
  updateStatus,
} from "../../services/updater"
import { openSettingsModal } from "../settings/Settings"
import { updateSettings, userSettings } from "../../services/settings"
import { openChat } from "../community/ChatWindow"
import { openFondosModal } from "../fondos/Fondos"
import { openTaskManager } from "../taskmanager/TaskManager"
import { openUpdaterModal } from "../updater/UpdaterModal"
import { ProjectCard, refreshFailures } from "../../components/ProjectCard"
import { MacAscii3D } from "../../components/MacAscii3D"

export type WelcomeTab =
  "bienvenida" | "atajos" | "monitor" | "novedades" | "acerca"

export interface AboutInfo {
  os: string
  kernel: string
  wm: string
  cpu: string
  gpu: string
  mem: string
  commit: string
  repo: string
}

export const [aboutInfo, setAboutInfo] = createState<AboutInfo>({
  os: "Arch Linux",
  kernel: "—",
  wm: "Hyprland",
  cpu: "—",
  gpu: "—",
  mem: "—",
  commit: "—",
  repo: "github.com/macorredor270/MacDots",
})

let aboutLoaded = false

export async function loadAboutInfo(force = false) {
  if (aboutLoaded && !force) return
  aboutLoaded = true
  try {
    const script = [
      `OS=$(. /etc/os-release 2>/dev/null && printf '%s' "$PRETTY_NAME" || uname -s)`,
      `KERN=$(uname -r)`,
      `WM=$(hyprctl version 2>/dev/null | head -n 1 | awk '{print $1" "$2}')`,
      `CPU=$(awk -F': ' '/model name/{print $2; exit}' /proc/cpuinfo | sed 's/ (R)//g; s/ (TM)//g; s/ CPU @.*//')`,
      `GPU=$(lspci 2>/dev/null | grep -iE 'vga|3d|display' | head -n 1 | sed -E 's/.*: //; s/ \\(rev .*//; s/.*\\[([^]]+)\\]$/\\1/')`,
      `MEM=$(awk '/MemTotal/{printf "%.1f GiB", $2/1048576}' /proc/meminfo)`,
      `printf '%s\\n%s\\n%s\\n%s\\n%s\\n%s\\n' "$OS" "$KERN" "$WM" "$CPU" "$GPU" "$MEM"`,
    ].join("; ")
    const [sysOut, sha] = await Promise.all([
      execAsync(["sh", "-c", script]).catch(() => ""),
      getLocalHeadSha(),
    ])
    const lines = sysOut.split("\n")
    setAboutInfo({
      os: lines[0]?.trim() || "Arch Linux",
      kernel: lines[1]?.trim() || "—",
      wm: lines[2]?.trim() || "Hyprland",
      cpu: lines[3]?.trim() || "—",
      gpu: lines[4]?.trim() || "—",
      mem: lines[5]?.trim() || "—",
      commit: sha || "local",
      repo: "github.com/macorredor270/MacDots",
    })
  } catch {}
}

export const [welcomeVisible, setWelcomeVisible] = createState(false)
const [activeTab, setActiveTab] = createState<WelcomeTab>("bienvenida")
const [changelog, setChangelog] = createState<string[]>([])
const [checkingUpd, setCheckingUpd] = createState(false)

let welcomeWin: Astal.Window | null = null

// La ventana se construye al abrirla por primera vez: menos memoria y arranque.
function ensureWindow() {
  const monitor = app.get_monitors()[0]
  if (!welcomeWin && monitor) createRoot(() => Welcome(monitor))
}


const NAV_ITEMS: { id: WelcomeTab; label: string; icon: string }[] = [
  { id: "bienvenida", label: tx("Bienvenida"), icon: "mac.svg" },
  { id: "atajos", label: tx("Atajos de teclado"), icon: "desktop.svg" },
  { id: "monitor", label: tx("Monitor y diagnóstico"), icon: "cpu.svg" },
  { id: "novedades", label: tx("Novedades"), icon: "bar.svg" },
  { id: "acerca", label: tx("Acerca de"), icon: "display.svg" },
]

const SHORTCUT_GROUPS: {
  group: string
  items: { keys: string; desc: string }[]
}[] = [
  {
    group: tx("Escritorio y lanzadores"),
    items: [
      { keys: "Super + D / Alt + Space", desc: tx("Lanzador de aplicaciones (Rofi)") },
      { keys: "Super + Return / Ctrl + Alt + T", desc: tx("Abrir terminal (Kitty)") },
      { keys: "Super + E", desc: tx("Gestor de archivos (Nautilus)") },
      { keys: "Super + ,", desc: tx("Ajustes del sistema") },
      { keys: "Super + H", desc: tx("Bienvenida, diagnóstico y novedades") },
      { keys: "Ctrl + Shift + Esc", desc: tx("Monitor de procesos nativo") },
      { keys: "Ctrl + Alt + W", desc: tx("Selector de fondos") },
      { keys: "Super + L", desc: tx("Bloquear sesión") },
    ],
  },
  {
    group: tx("Conectividad, audio y capturas"),
    items: [
      { keys: "Super + W / B / A", desc: tx("Wi-Fi / Bluetooth / Audio y EQ") },
      { keys: "Super + Esc", desc: tx("Menú de energía y sesión") },
      { keys: "Super + Shift + V", desc: tx("Historial del portapapeles") },
      { keys: "Ctrl + Alt + ↑ / ↓", desc: tx("Volumen progresivo (±5%)") },
      { keys: "Super + S / Shift + S", desc: tx("Captura de región / pantalla") },
      { keys: "Ctrl + Alt + P", desc: tx("Copiar ruta de última captura") },
      { keys: "Super + Shift + A / R / C", desc: tx("Anotar / Grabar / Color") },
      { keys: "Super + N", desc: tx("Notificaciones") },
      { keys: "Super + M", desc: tx("Chat de la comunidad") },
      { keys: "Super + Q / F / V", desc: tx("Cerrar / Pantalla completa / Flotante") },
      { keys: "Super + 1–0 / Shift + 1–0", desc: tx("Cambiar / Mover de escritorio") },
    ],
  },
]

export function setWelcomeMonitor(monitor: Gdk.Monitor) {
  if (welcomeWin) welcomeWin.gdkmonitor = monitor
}

export function openWelcomeModal(initialTab: WelcomeTab = "bienvenida") {
  refreshFailures()
  ensureWindow()
  if (activeModule.get()) closeAllModules()
  setActiveTab(initialTab)
  setWelcomeVisible(true)
  welcomeWin?.present()
  loadAboutInfo(true).catch(() => {})
  getRecentChangelog(12)
    .then((c) => setChangelog(c))
    .catch(() => {})
  if (initialTab === "novedades") {
    checkRemoteUpdate().catch(() => {})
  }
  if (initialTab === "monitor") {
    runSystemDiagnostics().catch(() => {})
  }
}

export function closeWelcomeModal() {
  setWelcomeVisible(false)
  markWelcomeSeen().catch(() => {})
}

export function toggleWelcomeModal() {
  if (welcomeVisible.get()) closeWelcomeModal()
  else openWelcomeModal("bienvenida")
}

function WlcPageHead(props: { title: string; subtitle: string }) {
  return (
    <box
      orientation={Gtk.Orientation.VERTICAL}
      cssClasses={["set-page-head"]}
      spacing={3}
    >
      <label
        cssClasses={["set-page-title-plain"]}
        xalign={0}
        label={props.title}
      />
      <label cssClasses={["set-page-sub"]} xalign={0} label={props.subtitle} />
    </box>
  )
}

export function Welcome(monitor: Gdk.Monitor) {
  const size = fit(monitor, 1060, 620)
  const showSideLogo = createComputed(
    [welcomeVisible, activeTab],
    (vis, tab) => vis && tab !== "acerca",
  )
  const showAboutLogo = createComputed(
    [welcomeVisible, activeTab],
    (vis, tab) => vis && tab === "acerca",
  )

  return (
    <window
      name="welcome-modal"
      namespace="typetest-welcome"
      cssClasses={["TransparentWindow"]}
      gdkmonitor={monitor}
      visible={welcomeVisible}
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
        welcomeWin = win
        app.add_window(win)
        const kc = new Gtk.EventControllerKey()
        kc.connect("key-pressed", (_c, keyval) => {
          if (keyval === Gdk.KEY_Escape) {
            closeWelcomeModal()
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
          onClicked={() => closeWelcomeModal()}
        />

        {/* Misma arquitectura de 2 columnas que Ajustes: sidebar fija + contenido opaco */}
        <box
          $type="overlay"
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
          cssClasses={["settings-card", "wlc-window"]}
          widthRequest={size.width}
          heightRequest={size.height}
          overflow={Gtk.Overflow.HIDDEN}
        >
          {/* Barra lateral izquierda */}
          <box
            orientation={Gtk.Orientation.VERTICAL}
            cssClasses={["settings-sidebar"]}
            widthRequest={240}
            hexpand={false}
            spacing={12}
          >
            <box
              orientation={Gtk.Orientation.VERTICAL}
              cssClasses={["wlc-side-brand"]}
              spacing={6}
            >
              <MacAscii3D active={showSideLogo} height={66} />
              <centerbox>
                <label
                  $type="start"
                  cssClasses={["settings-brand"]}
                  label="MacDots"
                />
                <label
                  $type="end"
                  cssClasses={["upd-branch-pill"]}
                  label={aboutInfo((a) => a.commit)}
                />
              </centerbox>
            </box>

            <box orientation={Gtk.Orientation.VERTICAL} spacing={4} vexpand>
              {NAV_ITEMS.map((item) => (
                <button
                  cssClasses={activeTab((cur) =>
                    cur === item.id
                      ? ["set-nav-btn", "active"]
                      : ["set-nav-btn"],
                  )}
                  onClicked={() => {
                    setActiveTab(item.id)
                    if (item.id === "monitor") {
                      runSystemDiagnostics().catch(() => {})
                    }
                  }}
                >
                  <centerbox hexpand>
                    <box $type="start" spacing={10} valign={Gtk.Align.CENTER}>
                      <image
                        file={`${ICONS_DIR}/${item.icon}`}
                        pixelSize={16}
                        cssClasses={activeTab((cur) =>
                          cur === item.id
                            ? ["set-nav-svg", "active"]
                            : ["set-nav-svg"],
                        )}
                      />
                      <label label={item.label} />
                    </box>
                    {item.id === "novedades" ? (
                      <box
                        $type="end"
                        valign={Gtk.Align.CENTER}
                        cssClasses={["upd-dot", "ok"]}
                        visible={updateStatus((u) => u.available)}
                      />
                    ) : (
                      <box $type="end" />
                    )}
                  </centerbox>
                </button>
              ))}
            </box>

            <box
              orientation={Gtk.Orientation.VERTICAL}
              cssClasses={["set-sidebar-foot"]}
              spacing={6}
            >
              <Gtk.CheckButton
                cssClasses={["wlc-boot-check"]}
                label={tx("Mostrar al iniciar el equipo")}
                active={userSettings((s) => s.welcomeOnBoot)}
                $={(cb: Gtk.CheckButton) => {
                  cb.connect("toggled", () => {
                    if (cb.active !== userSettings.get().welcomeOnBoot) {
                      updateSettings({ welcomeOnBoot: cb.active })
                    }
                  })
                }}
              />
              <button
                cssClasses={["set-btn"]}
                onClicked={() => {
                  closeWelcomeModal()
                  openUpdaterModal(false)
                }}
              >
                <label label={tx("Abrir actualizador")} />
              </button>
              <button
                cssClasses={["set-btn"]}
                onClicked={() => closeWelcomeModal()}
              >
                <label label={tx("Cerrar (Esc)")} />
              </button>
            </box>
          </box>

          {/* Panel de contenido derecho */}
          <Gtk.ScrolledWindow
            hscrollbarPolicy={Gtk.PolicyType.NEVER}
            propagateNaturalWidth={false}
            propagateNaturalHeight={false}
            vexpand
            hexpand
          >
            <box
              orientation={Gtk.Orientation.VERTICAL}
              cssClasses={["settings-body"]}
              spacing={18}
            >
              {/* ── 1. BIENVENIDA ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "bienvenida")}
              >
                <WlcPageHead
                  title={tx("Bienvenido a MacDots")}
                  subtitle={tx("Arch / CachyOS con Hyprland")}
                />

                <box cssClasses={["wlc-feature"]} spacing={14}>
                  <image iconName="user-available-symbolic" pixelSize={32} />
                  <box orientation={Gtk.Orientation.VERTICAL} spacing={3} hexpand>
                    <label cssClasses={["wlc-feature-title"]} xalign={0} label={tx("Chat de la comunidad")} />
                    <label xalign={0} wrap label={tx("Habla en directo con quienes usan MacDots")} />
                  </box>
                  <button
                    cssClasses={["set-btn", "primary"]}
                    valign={Gtk.Align.CENTER}
                    onClicked={() => {
                      closeWelcomeModal()
                      openChat()
                    }}
                  >
                    <label label={tx("Abrir chat")} />
                  </button>
                </box>
                <ProjectCard />

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <centerbox cssClasses={["set-row"]}>
                    <box
                      $type="start"
                      orientation={Gtk.Orientation.VERTICAL}
                      spacing={2}
                    >
                      <label
                        cssClasses={["set-row-title"]}
                        xalign={0}
                        label={tx("Administrador de tareas")}
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label={tx("Monitor nativo de CPU, RAM y procesos")}
                      />
                    </box>
                    <box $type="end" spacing={8} valign={Gtk.Align.CENTER}>
                      <label cssClasses={["welcome-kbd"]} valign={Gtk.Align.CENTER} label="Ctrl + Shift + Esc" />
                      <button
                        cssClasses={["set-btn"]}
                        valign={Gtk.Align.CENTER}
                        onClicked={() => {
                          closeWelcomeModal()
                          openTaskManager()
                        }}
                      >
                        <label label={tx("Abrir")} />
                      </button>
                    </box>
                  </centerbox>

                  <centerbox cssClasses={["set-row"]}>
                    <box
                      $type="start"
                      orientation={Gtk.Orientation.VERTICAL}
                      spacing={2}
                    >
                      <label
                        cssClasses={["set-row-title"]}
                        xalign={0}
                        label={tx("Ajustes del sistema")}
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label={tx("Hyprland, barra, pantallas, audio, Wi-Fi y Bluetooth en tiempo real")}
                      />
                    </box>
                    <box $type="end" spacing={8} valign={Gtk.Align.CENTER}>
                      <label cssClasses={["welcome-kbd"]} valign={Gtk.Align.CENTER} label="Super + ," />
                      <button
                        cssClasses={["set-btn"]}
                        valign={Gtk.Align.CENTER}
                        onClicked={() => {
                          closeWelcomeModal()
                          openSettingsModal("escritorio")
                        }}
                      >
                        <label label={tx("Abrir")} />
                      </button>
                    </box>
                  </centerbox>

                  <centerbox cssClasses={["set-row"]}>
                    <box
                      $type="start"
                      orientation={Gtk.Orientation.VERTICAL}
                      spacing={2}
                    >
                      <label
                        cssClasses={["set-row-title"]}
                        xalign={0}
                        label={tx("Selector de fondos")}
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label={tx("Cambia el fondo y los colores del escritorio")}
                      />
                    </box>
                    <box $type="end" spacing={8} valign={Gtk.Align.CENTER}>
                      <label cssClasses={["welcome-kbd"]} valign={Gtk.Align.CENTER} label="Ctrl + Alt + W" />
                      <button
                        cssClasses={["set-btn"]}
                        valign={Gtk.Align.CENTER}
                        onClicked={() => {
                          closeWelcomeModal()
                          openFondosModal()
                        }}
                      >
                        <label label={tx("Abrir")} />
                      </button>
                    </box>
                  </centerbox>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label={tx("Resumen del sistema")}
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <centerbox cssClasses={["set-info-row"]}>
                      <label
                        $type="start"
                        cssClasses={["set-info-lbl"]}
                        label={tx("Sistema")}
                      />
                      <label
                        $type="end"
                        cssClasses={["set-info-val"]}
                        label={aboutInfo((a) => a.os)}
                      />
                    </centerbox>
                    <centerbox cssClasses={["set-info-row"]}>
                      <label
                        $type="start"
                        cssClasses={["set-info-lbl"]}
                        label={tx("Compositor")}
                      />
                      <label
                        $type="end"
                        cssClasses={["set-info-val"]}
                        label={aboutInfo((a) => a.wm)}
                      />
                    </centerbox>
                    <centerbox cssClasses={["set-info-row"]}>
                      <label
                        $type="start"
                        cssClasses={["set-info-lbl"]}
                        label={tx("Kernel")}
                      />
                      <label
                        $type="end"
                        cssClasses={["set-info-val"]}
                        label={aboutInfo((a) => a.kernel)}
                      />
                    </centerbox>
                    <centerbox cssClasses={["set-info-row"]}>
                      <label
                        $type="start"
                        cssClasses={["set-info-lbl"]}
                        label={tx("Memoria")}
                      />
                      <label
                        $type="end"
                        cssClasses={["set-info-val"]}
                        label={aboutInfo((a) => a.mem)}
                      />
                    </centerbox>
                  </box>
                </box>
              </box>

              {/* ── 2. ATAJOS ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "atajos")}
              >
                <WlcPageHead
                  title={tx("Atajos de teclado")}
                  subtitle={tx("Definidos en config/hypr/hyprland.lua")}
                />
                {SHORTCUT_GROUPS.map((grp) => (
                  <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                    <label
                      cssClasses={["set-sub-lbl"]}
                      xalign={0}
                      label={grp.group}
                    />
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-group"]}
                    >
                      {grp.items.map((sc) => (
                        <centerbox cssClasses={["set-info-row"]}>
                          <label
                            $type="start"
                            cssClasses={["set-row-title"]}
                            label={sc.desc}
                          />
                          <label
                            $type="end"
                            cssClasses={["welcome-kbd"]}
                            label={sc.keys}
                          />
                        </centerbox>
                      ))}
                    </box>
                  </box>
                ))}
              </box>

              {/* ── 3. MONITOR (BTOP) Y DIAGNÓSTICO ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "monitor")}
              >
                <WlcPageHead
                  title={tx("Monitor de tareas y diagnóstico")}
                  subtitle={tx("Estado del equipo y del escritorio")}
                />

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <centerbox cssClasses={["set-row"]}>
                    <box
                      $type="start"
                      orientation={Gtk.Orientation.VERTICAL}
                      spacing={2}
                    >
                      <label
                        cssClasses={["set-row-title"]}
                        xalign={0}
                        label={tx("Administrador de tareas completo")}
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label={tx("Gráfica CPU, barras por núcleo, RAM/Swap, buscador de procesos y señales POSIX")}
                      />
                    </box>
                    <button
                      $type="end"
                      cssClasses={["set-btn", "primary"]}
                      valign={Gtk.Align.CENTER}
                      onClicked={() => {
                        closeWelcomeModal()
                        openTaskManager()
                      }}
                    >
                      <label label={tx("Abrir monitor")} />
                    </button>
                  </centerbox>

                  <centerbox cssClasses={["set-info-row"]}>
                    <label
                      $type="start"
                      cssClasses={["set-info-lbl"]}
                      label={tx("Uso de CPU")}
                    />
                    <label
                      $type="end"
                      cssClasses={["set-info-val"]}
                      label={shellState((s) => `${s.cpu}%`)}
                    />
                  </centerbox>
                  <centerbox cssClasses={["set-info-row"]}>
                    <label
                      $type="start"
                      cssClasses={["set-info-lbl"]}
                      label={tx("Temperatura")}
                    />
                    <label
                      $type="end"
                      cssClasses={["set-info-val"]}
                      label={shellState((s) => `${s.temp}°C`)}
                    />
                  </centerbox>
                  <centerbox cssClasses={["set-info-row"]}>
                    <label
                      $type="start"
                      cssClasses={["set-info-lbl"]}
                      label={tx("Memoria RAM")}
                    />
                    <label
                      $type="end"
                      cssClasses={["set-info-val"]}
                      label={shellState(
                        (s) =>
                          `${s.mem_used_gb.toFixed(1)} / ${s.mem_total_gb.toFixed(0)} GB (${s.mem_pct}%)`,
                      )}
                    />
                  </centerbox>
                  <centerbox cssClasses={["set-info-row"]}>
                    <label
                      $type="start"
                      cssClasses={["set-info-lbl"]}
                      label={tx("Tráfico de red")}
                    />
                    <label
                      $type="end"
                      cssClasses={["set-info-val"]}
                      label={shellState((s) => s.net_text || "0 B/s")}
                    />
                  </centerbox>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <centerbox>
                    <label
                      $type="start"
                      cssClasses={["set-sub-lbl"]}
                      label={tx("Estado del entorno")}
                    />
                    <button
                      $type="end"
                      cssClasses={["set-btn"]}
                      onClicked={() => {
                        void runSystemDiagnostics()
                      }}
                    >
                      <label label={tx("Analizar ahora")} />
                    </button>
                  </centerbox>
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <For each={diagItems} id={(it) => `${it.id}:${it.detail}`}>
                      {(item: DiagItem) => (
                        <centerbox cssClasses={["set-info-row"]}>
                          <box
                            $type="start"
                            spacing={9}
                            valign={Gtk.Align.CENTER}
                          >
                            <box
                              cssClasses={[
                                "upd-dot",
                                item.status === "ok"
                                  ? "ok"
                                  : item.status === "warn"
                                    ? "busy"
                                    : "err",
                              ]}
                              valign={Gtk.Align.CENTER}
                            />
                            <label
                              cssClasses={["set-row-title"]}
                              label={item.name}
                            />
                          </box>
                          <label
                            $type="end"
                            cssClasses={["set-info-val"]}
                            ellipsize={Pango.EllipsizeMode.END}
                            maxWidthChars={42}
                            label={item.detail}
                          />
                        </centerbox>
                      )}
                    </For>
                  </box>
                </box>
              </box>

              {/* ── 4. NOVEDADES ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "novedades")}
              >
                <WlcPageHead
                  title={tx("Novedades y actualizaciones")}
                  subtitle={tx("Se compara con origin/main")}
                />

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <centerbox cssClasses={["set-row"]}>
                    <box
                      $type="start"
                      orientation={Gtk.Orientation.VERTICAL}
                      spacing={3}
                    >
                      <label
                        cssClasses={["set-row-title"]}
                        xalign={0}
                        label={updateStatus((u) =>
                          u.available
                            ? tx("Actualización disponible ({0})", u.remoteSha)
                            : tx("MacDots está al día"),
                        )}
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label={updateStatus((u) =>
                          u.checkedAt
                            ? tx("Local {0} · Remoto {1} · Comprobado {2}", u.localSha || "—", u.remoteSha || "—", u.checkedAt)
                            : tx("Pulsa Comprobar o abre el actualizador nativo"),
                        )}
                      />
                    </box>
                    <box $type="end" spacing={8} valign={Gtk.Align.CENTER}>
                      <button
                        cssClasses={["set-btn"]}
                        sensitive={checkingUpd((c) => !c)}
                        onClicked={() => {
                          setCheckingUpd(true)
                          checkRemoteUpdate()
                            .finally(() => setCheckingUpd(false))
                            .catch(() => {})
                        }}
                      >
                        <label
                          label={checkingUpd((c) =>
                            c ? tx("Comprobando...") : tx("Comprobar"),
                          )}
                        />
                      </button>
                      <button
                        cssClasses={["set-btn", "primary"]}
                        onClicked={() => {
                          closeWelcomeModal()
                          openUpdaterModal(true)
                        }}
                      >
                        <label label={tx("Actualizar ahora")} />
                      </button>
                    </box>
                  </centerbox>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label={tx("Últimos cambios")}
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <For each={changelog} id={(l) => l}>
                      {(line: string) => (
                        <box cssClasses={["set-info-row"]}>
                          <label
                            cssClasses={["upd-line"]}
                            xalign={0}
                            ellipsize={Pango.EllipsizeMode.END}
                            maxWidthChars={76}
                            label={line}
                          />
                        </box>
                      )}
                    </For>
                  </box>
                </box>
              </box>

              {/* ── 4. ACERCA DE ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "acerca")}
              >
                <WlcPageHead
                  title={tx("Acerca de MacDots")}
                  subtitle={tx("Escritorio para Arch / CachyOS con Hyprland")}
                />

                <box
                  cssClasses={["upd-hero", "set-about-hero"]}
                  orientation={Gtk.Orientation.VERTICAL}
                >
                  <MacAscii3D
                    active={showAboutLogo}
                    height={146}
                    subtitle={tx("macdots · Arch / CachyOS + Hyprland")}
                  />
                </box>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <centerbox cssClasses={["set-info-row"]}>
                    <label
                      $type="start"
                      cssClasses={["set-info-lbl"]}
                      label={tx("Autor")}
                    />
                    <label
                      $type="end"
                      cssClasses={["set-info-val"]}
                      label="macorredor270"
                    />
                  </centerbox>
                  <centerbox cssClasses={["set-info-row"]}>
                    <label
                      $type="start"
                      cssClasses={["set-info-lbl"]}
                      label={tx("Repositorio")}
                    />
                    <label
                      $type="end"
                      cssClasses={["set-info-val"]}
                      label={aboutInfo((a) => a.repo)}
                    />
                  </centerbox>
                  <centerbox cssClasses={["set-info-row"]}>
                    <label
                      $type="start"
                      cssClasses={["set-info-lbl"]}
                      label={tx("Commit local")}
                    />
                    <label
                      $type="end"
                      cssClasses={["set-info-val"]}
                      label={aboutInfo((a) => a.commit)}
                    />
                  </centerbox>
                  <centerbox cssClasses={["set-info-row"]}>
                    <label
                      $type="start"
                      cssClasses={["set-info-lbl"]}
                      label="CPU"
                    />
                    <label
                      $type="end"
                      cssClasses={["set-info-val"]}
                      ellipsize={Pango.EllipsizeMode.END}
                      maxWidthChars={48}
                      label={aboutInfo((a) => a.cpu)}
                    />
                  </centerbox>
                  <centerbox cssClasses={["set-info-row"]}>
                    <label
                      $type="start"
                      cssClasses={["set-info-lbl"]}
                      label="GPU"
                    />
                    <label
                      $type="end"
                      cssClasses={["set-info-val"]}
                      ellipsize={Pango.EllipsizeMode.END}
                      maxWidthChars={48}
                      label={aboutInfo((a) => a.gpu)}
                    />
                  </centerbox>
                  <centerbox cssClasses={["set-info-row"]}>
                    <label
                      $type="start"
                      cssClasses={["set-info-lbl"]}
                      label={tx("Ruta local")}
                    />
                    <label
                      $type="end"
                      cssClasses={["set-info-val"]}
                      ellipsize={Pango.EllipsizeMode.END}
                      maxWidthChars={48}
                      label={PROJECT_DIR}
                    />
                  </centerbox>
                </box>

                <box spacing={10} halign={Gtk.Align.END}>
                  <button
                    cssClasses={["set-btn"]}
                    onClicked={() => {
                      execAsync([
                        "xdg-open",
                        "https://github.com/macorredor270/MacDots",
                      ]).catch(() => {})
                    }}
                  >
                    <label label={tx("Abrir GitHub")} />
                  </button>
                  <button
                    cssClasses={["set-btn", "primary"]}
                    onClicked={() => {
                      closeWelcomeModal()
                      openUpdaterModal(false)
                    }}
                  >
                    <label label={tx("Actualizador")} />
                  </button>
                </box>
              </box>
            </box>
          </Gtk.ScrolledWindow>
        </box>
      </Gtk.Overlay>
    </window>
  )
}
