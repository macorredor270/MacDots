import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { Accessor, For, createComputed, createState, createRoot } from "ags"
import { execAsync } from "ags/process"
import Pango from "gi://Pango"
import {
  ICONS_DIR,
  activeModule,
  closeAllModules,
  setVolumeLive,
  toggleMuteLive,
  volState,
} from "../services/state"
import {
  btBusyMac,
  btDevices,
  btEnabled,
  handleWifiClick,
  refreshBluetooth,
  refreshWifi,
  setWifiPassSsid,
  submitWifiPassword,
  toggleBtDevice,
  toggleBtPower,
  toggleWifiPower,
  wifiBusySsid,
  wifiEnabled,
  wifiError,
  wifiNetworks,
  wifiPassSsid,
} from "../services/network"
import {
  applyIdle,
  applyNightLight,
  HAS_NIGHT_LIGHT,
} from "../services/desktop"
import {
  updateSettings,
  aboutInfo,
  applyPowerProfile,
  audioApps,
  audioSinks,
  audioSources,
  brightnessPct,
  btScanning,
  EQ_PROFILES,
  eqProfile,
  eqServiceActive,
  setEqProfile,
  forgetBtDevice,
  forgetSavedWifi,
  micMuted,
  micVol,
  monitorsList,
  netSummary,
  powerProfile,
  refreshAboutInfo,
  refreshAudioDetail,
  refreshBrightness,
  refreshEqStatus,
  refreshMonitors,
  refreshNetSummary,
  refreshPowerProfile,
  resetHyprlandDefaults,
  savedNotice,
  selectAudioSink,
  selectAudioSource,
  setAnimationsEnabled,
  setAppVolume,
  setBarOption,
  setBlurEnabled,
  setBlurPasses,
  setBlurSize,
  setBorderSize,
  setBrightness,
  setDndEnabled,
  setGameMode,
  setGapsIn,
  setGapsOut,
  setHighOpacity,
  setKbLayout,
  setMicVolume,
  setMonitorScale,
  setMouseSens,
  setNaturalScroll,
  setOsdEnabled,
  setReducedMotion,
  setRounding,
  startBtScan,
  syncLiveSettings,
  toggleAppMute,
  toggleMacEq,
  toggleMicMute,
  userSettings,
} from "../services/settings"
import { openFondosModal } from "../fondos/Fondos"
import { openLockScreen } from "../lockscreen/LockScreen"
import { openUpdaterModal } from "../updater/UpdaterModal"
import { openTaskManager } from "../taskmanager/TaskManager"
import { MacAscii3D } from "../components/MacAscii3D"
import { updateStatus } from "../services/updater"
import {
  DiagItem,
  diagItems,
  diagRunning,
  diagUpdatedAt,
  runSystemDiagnostics,
} from "../services/diagnostics"

type SettingsTab =
  | "escritorio"
  | "barra"
  | "pantallas"
  | "audio"
  | "red"
  | "bluetooth"
  | "sistema"
  | "diagnostico"
  | "acerca"

type PowerConfirm = "reboot" | "poweroff" | "logout" | null

interface NavSection {
  title: string
  items: { id: SettingsTab; label: string; icon: string }[]
}

const NAV_SECTIONS: NavSection[] = [
  {
    title: "Entorno",
    items: [
      { id: "escritorio", label: "Escritorio y Hyprland", icon: "desktop.svg" },
      { id: "barra", label: "Barra e interfaz", icon: "bar.svg" },
      { id: "pantallas", label: "Pantallas y entrada", icon: "display.svg" },
    ],
  },
  {
    title: "Dispositivos",
    items: [
      { id: "audio", label: "Audio y mezclador", icon: "vol.svg" },
      { id: "red", label: "Red", icon: "wifi.svg" },
      { id: "bluetooth", label: "Bluetooth", icon: "bluetooth.svg" },
    ],
  },
  {
    title: "Equipo",
    items: [
      { id: "sistema", label: "Sistema y energía", icon: "power.svg" },
      { id: "diagnostico", label: "Diagnóstico", icon: "cpu.svg" },
      { id: "acerca", label: "Acerca de MacDots", icon: "arch.svg" },
    ],
  },
]

export const [settingsVisible, setSettingsVisible] = createState(false)
const [activeTab, setActiveTab] = createState<SettingsTab>("escritorio")
const [pendingPower, setPendingPower] = createState<PowerConfirm>(null)
const [wifiPassInput, setWifiPassInput] = createState("")
let settingsWin: Astal.Window | null = null

// La ventana se construye al abrirla por primera vez: menos memoria y arranque.
function ensureWindow() {
  const monitor = app.get_monitors()[0]
  if (!settingsWin && monitor) createRoot(() => Settings(monitor))
}


const micLabel = createComputed([micVol, micMuted], (vol, muted) =>
  muted ? "Silenciado" : `${vol}%`,
)

export function setSettingsMonitor(monitor: Gdk.Monitor) {
  if (settingsWin) settingsWin.gdkmonitor = monitor
}

function refreshTabData(tab: SettingsTab) {
  if (tab === "escritorio" || tab === "barra") {
    void syncLiveSettings()
  } else if (tab === "pantallas") {
    void refreshMonitors()
    void refreshBrightness()
  } else if (tab === "audio") {
    void refreshAudioDetail()
    void refreshEqStatus()
  } else if (tab === "red") {
    void refreshNetSummary()
    void refreshWifi(false)
  } else if (tab === "bluetooth") {
    void refreshBluetooth()
  } else if (tab === "diagnostico") {
    void runSystemDiagnostics()
  } else if (tab === "sistema" || tab === "acerca") {
    void syncLiveSettings()
    void refreshPowerProfile()
    void refreshAboutInfo()
  }
}

// La pestaña puede llegar de `ags request`: una desconocida dejaba el panel
// en blanco, incluso al volver a abrirlo.
function knownTab(tab?: string): SettingsTab | undefined {
  return NAV_SECTIONS.flatMap((s) => s.items).find((i) => i.id === tab)?.id
}

export function openSettingsModal(requested?: SettingsTab) {
  const tab = knownTab(requested)
  ensureWindow()
  if (activeModule.get()) closeAllModules()
  if (tab) setActiveTab(tab)
  setPendingPower(null)
  setWifiPassInput("")
  setSettingsVisible(true)
  settingsWin?.present()
  refreshTabData(activeTab.get())
}

export function closeSettingsModal() {
  setPendingPower(null)
  setWifiPassSsid(null)
  setWifiPassInput("")
  setSettingsVisible(false)
}

export function toggleSettingsModal(requested?: SettingsTab) {
  const tab = knownTab(requested)
  if (settingsVisible.get() && (!tab || activeTab.get() === tab)) {
    closeSettingsModal()
  } else {
    openSettingsModal(tab)
  }
}

function runPowerAction(action: Exclude<PowerConfirm, null>) {
  closeSettingsModal()
  if (action === "reboot") {
    execAsync(["systemctl", "reboot"]).catch(() => {})
  } else if (action === "poweroff") {
    execAsync(["systemctl", "poweroff"]).catch(() => {})
  } else if (action === "logout") {
    execAsync(["hyprctl", "eval", "hl.dispatch(hl.dsp.exit())"]).catch(() => {})
  }
}

function PageHeader(props: {
  title: string
  subtitle: string
  actionLabel?: string
  onAction?: () => void
}) {
  return (
    <centerbox cssClasses={["set-page-head"]}>
      <box $type="start" orientation={Gtk.Orientation.VERTICAL} spacing={3}>
        <label
          cssClasses={["set-page-title-plain"]}
          xalign={0}
          label={props.title}
        />
        <label
          cssClasses={["set-page-sub"]}
          xalign={0}
          label={props.subtitle}
        />
      </box>
      {props.actionLabel && props.onAction ? (
        <button
          $type="end"
          valign={Gtk.Align.CENTER}
          cssClasses={["set-btn"]}
          onClicked={props.onAction}
        >
          <label label={props.actionLabel} />
        </button>
      ) : (
        <box $type="end" />
      )}
    </centerbox>
  )
}

const IDLE_CHOICES = [0, 5, 10, 30]

function IdleRow(props: { title: string; key_: "idleOffMin" | "idleLockMin" }) {
  return (
    <box
      orientation={Gtk.Orientation.VERTICAL}
      cssClasses={["set-row"]}
      spacing={10}
    >
      <label cssClasses={["set-row-title"]} xalign={0} label={props.title} />
      <box cssClasses={["set-segmented"]} homogeneous>
        {IDLE_CHOICES.map((min) => (
          <button
            cssClasses={userSettings((s) =>
              s[props.key_] === min ? ["set-seg", "active"] : ["set-seg"],
            )}
            onClicked={() => {
              updateSettings({ [props.key_]: min })
              applyIdle()
            }}
          >
            <label label={min === 0 ? "Nunca" : `${min} min`} />
          </button>
        ))}
      </box>
    </box>
  )
}

function SettingToggle(props: {
  title: string
  desc: string
  active: Accessor<boolean>
  onToggle: (next: boolean) => void
}) {
  return (
    <centerbox cssClasses={["set-row"]}>
      <box
        $type="start"
        orientation={Gtk.Orientation.VERTICAL}
        spacing={2}
        valign={Gtk.Align.CENTER}
      >
        <label cssClasses={["set-row-title"]} xalign={0} label={props.title} />
        <label cssClasses={["set-row-desc"]} xalign={0} label={props.desc} />
      </box>
      <Gtk.Switch
        $type="end"
        valign={Gtk.Align.CENTER}
        cssClasses={["set-gtk-switch"]}
        active={props.active}
        $={(sw: Gtk.Switch) => {
          sw.connect("state-set", (_s, state: boolean) => {
            if (state !== props.active.get()) {
              props.onToggle(state)
            }
            return true
          })
        }}
      />
    </centerbox>
  )
}

function SettingSlider(props: {
  title: string
  desc?: string
  valueLabel: Accessor<string>
  min: number
  max: number
  value: Accessor<number>
  onChange: (val: number) => void
}) {
  return (
    <box
      orientation={Gtk.Orientation.VERTICAL}
      cssClasses={["set-row"]}
      spacing={8}
    >
      <centerbox>
        <box $type="start" orientation={Gtk.Orientation.VERTICAL} spacing={1}>
          <label
            cssClasses={["set-row-title"]}
            xalign={0}
            label={props.title}
          />
          {props.desc ? (
            <label
              cssClasses={["set-row-desc"]}
              xalign={0}
              label={props.desc}
            />
          ) : (
            <box />
          )}
        </box>
        <label
          $type="end"
          valign={Gtk.Align.CENTER}
          cssClasses={["set-val-pill"]}
          label={props.valueLabel}
        />
      </centerbox>
      <slider
        cssClasses={["set-slider"]}
        min={props.min}
        max={props.max}
        value={props.value}
        onChangeValue={(_, __, value: number) => {
          if (Number.isFinite(value)) props.onChange(value)
          return false
        }}
      />
    </box>
  )
}

function InfoRow(props: { label: string; value: string | Accessor<string> }) {
  return (
    <centerbox cssClasses={["set-info-row"]}>
      <label $type="start" cssClasses={["set-info-lbl"]} label={props.label} />
      <label
        $type="end"
        cssClasses={["set-info-val"]}
        ellipsize={Pango.EllipsizeMode.END}
        maxWidthChars={50}
        label={props.value}
      />
    </centerbox>
  )
}

export function Settings(monitor: Gdk.Monitor) {
  return (
    <window
      name="typetest-settings"
      namespace="typetest-settings"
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
      visible={settingsVisible}
      $={(self: Astal.Window) => {
        settingsWin = self
        app.add_window(self)
        self.connect("destroy", () => {
          if (settingsWin === self) settingsWin = null
        })
      }}
    >
      <Gtk.EventControllerKey
        onKeyPressed={(_, keyval) => {
          if (keyval === Gdk.KEY_Escape) {
            if (pendingPower.get() !== null) setPendingPower(null)
            else if (wifiPassSsid.get() !== null) setWifiPassSsid(null)
            else closeSettingsModal()
          }
        }}
      />
      <Gtk.Overlay hexpand vexpand>
        <button
          cssClasses={["backdrop"]}
          hexpand
          vexpand
          onClicked={() => closeSettingsModal()}
        />

        <box
          $type="overlay"
          cssClasses={["settings-card"]}
          widthRequest={1060}
          heightRequest={680}
          overflow={Gtk.Overflow.HIDDEN}
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
        >
          {/* Sidebar estructurada */}
          <box
            orientation={Gtk.Orientation.VERTICAL}
            cssClasses={["settings-sidebar"]}
            widthRequest={240}
            spacing={14}
          >
            <centerbox cssClasses={["settings-top-bar"]}>
              <box $type="start" spacing={8} valign={Gtk.Align.CENTER}>
                <image
                  file={`${ICONS_DIR}/settings.svg`}
                  pixelSize={15}
                  cssClasses={["stat-icon"]}
                />
                <label cssClasses={["settings-brand"]} label="Ajustes" />
                <label
                  cssClasses={["set-saved-tag"]}
                  visible={savedNotice}
                  label="Guardado"
                />
              </box>
              <button
                $type="end"
                cssClasses={["set-close-btn"]}
                tooltipText="Cerrar (Esc)"
                onClicked={() => closeSettingsModal()}
              >
                <label label="×" />
              </button>
            </centerbox>

            <box orientation={Gtk.Orientation.VERTICAL} spacing={14}>
              {NAV_SECTIONS.map((sec) => (
                <box orientation={Gtk.Orientation.VERTICAL} spacing={3}>
                  <label
                    cssClasses={["settings-section-lbl"]}
                    xalign={0}
                    label={sec.title}
                  />
                  {sec.items.map((t) => (
                    <button
                      cssClasses={activeTab((cur) =>
                        cur === t.id
                          ? ["set-nav-btn", "active"]
                          : ["set-nav-btn"],
                      )}
                      onClicked={() => {
                        setActiveTab(t.id)
                        setPendingPower(null)
                        refreshTabData(t.id)
                      }}
                    >
                      <box spacing={10} valign={Gtk.Align.CENTER}>
                        <image
                          file={`${ICONS_DIR}/${t.icon}`}
                          pixelSize={16}
                          cssClasses={activeTab((cur) =>
                            cur === t.id
                              ? ["set-nav-svg", "active"]
                              : ["set-nav-svg"],
                          )}
                        />
                        <label label={t.label} xalign={0} hexpand />
                      </box>
                    </button>
                  ))}
                </box>
              ))}
            </box>

            <box vexpand />

            <box
              cssClasses={["set-sidebar-foot"]}
              orientation={Gtk.Orientation.VERTICAL}
              spacing={3}
            >
              <button
                cssClasses={["set-nav-btn"]}
                onClicked={() => {
                  closeSettingsModal()
                  openFondosModal()
                }}
              >
                <label label="Selector de fondos" xalign={0} hexpand />
              </button>
              <button
                cssClasses={["set-nav-btn"]}
                onClicked={() => {
                  closeSettingsModal()
                  openLockScreen()
                }}
              >
                <label label="Bloquear pantalla" xalign={0} hexpand />
              </button>
            </box>
          </box>

          {/* Panel derecho principal */}
          <Gtk.ScrolledWindow
            hscrollbarPolicy={Gtk.PolicyType.NEVER}
            propagateNaturalWidth={false}
            propagateNaturalHeight={false}
            hexpand
            vexpand
          >
            <box
              orientation={Gtk.Orientation.VERTICAL}
              cssClasses={["settings-body"]}
              spacing={20}
              hexpand
            >
              {/* ── 1. ESCRITORIO Y HYPRLAND ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "escritorio")}
              >
                <PageHeader
                  title="Escritorio y Hyprland"
                  subtitle="Se aplican y se guardan al instante"
                  actionLabel="Restaurar valores"
                  onAction={() => resetHyprlandDefaults()}
                />

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Geometría de ventanas"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <SettingSlider
                      title="Separación entre ventanas"
                      desc="Espacio interior entre mosaicos (general:gaps_in)"
                      valueLabel={userSettings((s) => `${s.gapsIn} px`)}
                      min={0}
                      max={20}
                      value={userSettings((s) => s.gapsIn)}
                      onChange={(v) => setGapsIn(v)}
                    />
                    <SettingSlider
                      title="Margen exterior"
                      desc="Separación respecto a los bordes de la pantalla (general:gaps_out)"
                      valueLabel={userSettings((s) => `${s.gapsOut} px`)}
                      min={0}
                      max={28}
                      value={userSettings((s) => s.gapsOut)}
                      onChange={(v) => setGapsOut(v)}
                    />
                    <SettingSlider
                      title="Radio de esquinas"
                      desc="Curvatura de las ventanas en Hyprland (decoration:rounding)"
                      valueLabel={userSettings((s) => `${s.rounding} px`)}
                      min={0}
                      max={20}
                      value={userSettings((s) => s.rounding)}
                      onChange={(v) => setRounding(v)}
                    />
                    <SettingSlider
                      title="Grosor de borde"
                      desc="Borde perimetral de las ventanas activas e inactivas"
                      valueLabel={userSettings((s) => `${s.borderSize} px`)}
                      min={0}
                      max={4}
                      value={userSettings((s) => s.borderSize)}
                      onChange={(v) => setBorderSize(v)}
                    />
                  </box>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Cristal, desenfoque y rendimiento"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <SettingToggle
                      title="Desenfoque de cristal (Blur)"
                      desc="Activa el desenfoque por capa del compositor"
                      active={userSettings((s) => s.blur)}
                      onToggle={(v) => setBlurEnabled(v)}
                    />
                    <SettingSlider
                      title="Radio de desenfoque"
                      valueLabel={userSettings((s) => `${s.blurSize}`)}
                      min={1}
                      max={16}
                      value={userSettings((s) => s.blurSize)}
                      onChange={(v) => setBlurSize(v)}
                    />
                    <SettingSlider
                      title="Pasadas de desenfoque"
                      valueLabel={userSettings((s) => `${s.blurPasses}`)}
                      min={1}
                      max={5}
                      value={userSettings((s) => s.blurPasses)}
                      onChange={(v) => setBlurPasses(v)}
                    />
                    <SettingToggle
                      title="Animaciones del compositor"
                      desc="Transiciones al abrir, mover y cambiar escritorios"
                      active={userSettings((s) => s.animations)}
                      onToggle={(v) => setAnimationsEnabled(v)}
                    />
                    <SettingToggle
                      title="Game Mode"
                      desc="Desactiva blur, sombras, gaps y animaciones para máximos FPS"
                      active={userSettings((s) => s.gameMode)}
                      onToggle={(v) => setGameMode(v)}
                    />
                  </box>
                </box>
              </box>

              {/* ── 2. BARRA E INTERFAZ ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "barra")}
              >
                <PageHeader
                  title="Barra e interfaz"
                  subtitle="Qué muestra la barra y cómo se mueve la interfaz"
                />

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Módulos visibles"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <SettingToggle
                      title="Chip de música"
                      desc="Muestra la pista activa en la isla izquierda"
                      active={userSettings((s) => s.showMediaChip)}
                      onToggle={(v) => setBarOption("showMediaChip", v)}
                    />
                    <SettingToggle
                      title="Uso de CPU"
                      desc="Porcentaje en tiempo real en la isla derecha"
                      active={userSettings((s) => s.showCpu)}
                      onToggle={(v) => setBarOption("showCpu", v)}
                    />
                    <SettingToggle
                      title="Temperatura del procesador"
                      desc="Lectura térmica en °C"
                      active={userSettings((s) => s.showTemp)}
                      onToggle={(v) => setBarOption("showTemp", v)}
                    />
                    <SettingToggle
                      title="Memoria RAM"
                      desc="Porcentaje de memoria utilizada"
                      active={userSettings((s) => s.showMem)}
                      onToggle={(v) => setBarOption("showMem", v)}
                    />
                    <SettingToggle
                      title="Velocidad de red"
                      desc="Tráfico de descarga en vivo"
                      active={userSettings((s) => s.showNet)}
                      onToggle={(v) => setBarOption("showNet", v)}
                    />
                    <SettingToggle
                      title="Reloj en formato 24 horas"
                      desc="Desactiva para usar formato 12h AM/PM"
                      active={userSettings((s) => s.clock24h)}
                      onToggle={(v) => setBarOption("clock24h", v)}
                    />
                  </box>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Legibilidad y movimiento"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <SettingToggle
                      title="Opacidad alta"
                      desc="Superficies casi sólidas para fondos muy claros o saturados"
                      active={userSettings((s) => s.highOpacity)}
                      onToggle={(v) => setHighOpacity(v)}
                    />
                    <SettingToggle
                      title="Movimiento reducido"
                      desc="Desactiva transiciones y desplazamientos en toda la shell"
                      active={userSettings((s) => s.reducedMotion)}
                      onToggle={(v) => setReducedMotion(v)}
                    />
                    <SettingToggle
                      title="Indicador OSD flotante"
                      desc="Muestra barra discreta al ajustar volumen, micro o brillo"
                      active={userSettings((s) => s.osdEnabled)}
                      onToggle={(v) => setOsdEnabled(v)}
                    />
                  </box>
                </box>
              </box>

              {/* ── 3. PANTALLAS Y ENTRADA ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "pantallas")}
              >
                <PageHeader
                  title="Pantallas y entrada"
                  subtitle="Escala, teclado y ratón"
                  actionLabel="Detectar"
                  onAction={() => void refreshMonitors()}
                />

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Monitores"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <For each={monitorsList}>
                      {(mon) => (
                        <box
                          orientation={Gtk.Orientation.VERTICAL}
                          cssClasses={["set-row"]}
                          spacing={10}
                        >
                          <centerbox>
                            <label
                              $type="start"
                              cssClasses={["set-row-title"]}
                              label={mon.name}
                            />
                            <label
                              $type="end"
                              cssClasses={["set-val-pill"]}
                              label={`${mon.width}×${mon.height} · ${mon.refreshRate} Hz · ${mon.scale}x`}
                            />
                          </centerbox>
                          <box cssClasses={["set-segmented"]} homogeneous>
                            {[1, 1.25, 1.5, 2].map((sc) => (
                              <button
                                cssClasses={
                                  Math.abs(mon.scale - sc) < 0.05
                                    ? ["set-seg", "active"]
                                    : ["set-seg"]
                                }
                                onClicked={() => setMonitorScale(mon, sc)}
                              >
                                <label label={`${sc}x`} />
                              </button>
                            ))}
                          </box>
                        </box>
                      )}
                    </For>
                    <box visible={brightnessPct((b) => b !== null)}>
                      <SettingSlider
                        title="Brillo de pantalla"
                        valueLabel={brightnessPct((b) => `${b ?? 0}%`)}
                        min={5}
                        max={100}
                        value={brightnessPct((b) => b ?? 50)}
                        onChange={(v) => setBrightness(v)}
                      />
                    </box>
                    <box visible={HAS_NIGHT_LIGHT}>
                      <box hexpand orientation={Gtk.Orientation.VERTICAL}>
                        <SettingToggle
                          title="Luz nocturna"
                          desc="Colores cálidos para descansar la vista"
                          active={userSettings((s) => s.nightLight)}
                          onToggle={(v) => {
                            updateSettings({ nightLight: v })
                            applyNightLight(v)
                          }}
                        />
                      </box>
                    </box>
                  </box>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Teclado y ratón"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-row"]}
                      spacing={10}
                    >
                      <label
                        cssClasses={["set-row-title"]}
                        xalign={0}
                        label="Distribución de teclado"
                      />
                      <box cssClasses={["set-segmented"]} homogeneous>
                        {[
                          { id: "es", lbl: "Español (ES)" },
                          { id: "us", lbl: "Inglés (US)" },
                          { id: "latam", lbl: "Latinoamérica" },
                        ].map((kb) => (
                          <button
                            cssClasses={userSettings((s) =>
                              s.kbLayout === kb.id
                                ? ["set-seg", "active"]
                                : ["set-seg"],
                            )}
                            onClicked={() => setKbLayout(kb.id)}
                          >
                            <label label={kb.lbl} />
                          </button>
                        ))}
                      </box>
                    </box>

                    <SettingSlider
                      title="Sensibilidad del ratón"
                      desc="Aceleración del puntero (-1.00 lento · 0.00 neutro · +1.00 rápido)"
                      valueLabel={userSettings((s) => s.mouseSens.toFixed(2))}
                      min={-1}
                      max={1}
                      value={userSettings((s) => s.mouseSens)}
                      onChange={(v) => setMouseSens(v)}
                    />

                    <SettingToggle
                      title="Scroll natural en touchpad"
                      desc="Invierte la dirección de desplazamiento en portátiles y Surface"
                      active={userSettings((s) => s.naturalScroll)}
                      onToggle={(v) => setNaturalScroll(v)}
                    />
                  </box>
                </box>
              </box>

              {/* ── 4. AUDIO Y MEZCLADOR ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "audio")}
              >
                <PageHeader
                  title="Audio y mezclador"
                  subtitle="Volumen, dispositivos y ecualizador"
                  actionLabel="Actualizar"
                  onAction={() => void refreshAudioDetail()}
                />

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Aplicaciones activas"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <For each={audioApps} id={(s) => s.id}>
                      {(stream) => {
                        const sid = stream.id
                        return (
                          <box
                            orientation={Gtk.Orientation.VERTICAL}
                            cssClasses={["set-row"]}
                            spacing={8}
                          >
                            <centerbox>
                              <label
                                $type="start"
                                cssClasses={["set-row-title"]}
                                ellipsize={Pango.EllipsizeMode.END}
                                maxWidthChars={42}
                                label={audioApps(
                                  (list) =>
                                    list.find((a) => a.id === sid)?.name ??
                                    stream.name,
                                )}
                              />
                              <box $type="end" spacing={8}>
                                <label
                                  cssClasses={["set-val-pill"]}
                                  label={audioApps((list) => {
                                    const cur = list.find((a) => a.id === sid)
                                    if (!cur) return `${stream.vol}%`
                                    return cur.muted
                                      ? "Silenciado"
                                      : `${cur.vol}%`
                                  })}
                                />
                                <button
                                  cssClasses={["set-btn"]}
                                  onClicked={() => toggleAppMute(sid)}
                                >
                                  <label
                                    label={audioApps((list) => {
                                      const cur = list.find((a) => a.id === sid)
                                      return cur?.muted
                                        ? "Activar"
                                        : "Silenciar"
                                    })}
                                  />
                                </button>
                              </box>
                            </centerbox>
                            <Gtk.Scale
                              cssClasses={["set-slider"]}
                              hexpand
                              drawValue={false}
                              $={(self: Gtk.Scale) => {
                                self.set_range(0, 150)
                                self.set_increments(5, 10)
                                self.set_value(stream.vol)
                                const unsub = audioApps.subscribe(() => {
                                  const cur = audioApps
                                    .get()
                                    .find((a) => a.id === sid)
                                  if (
                                    cur &&
                                    Math.abs(self.get_value() - cur.vol) >= 1
                                  ) {
                                    self.set_value(cur.vol)
                                  }
                                })
                                self.connect("destroy", unsub)
                              }}
                              onChangeValue={(_, __, value: number) => {
                                if (Number.isFinite(value))
                                  setAppVolume(sid, value)
                                return false
                              }}
                            />
                          </box>
                        )
                      }}
                    </For>
                    <box
                      cssClasses={["set-row"]}
                      visible={audioApps((l) => l.length === 0)}
                    >
                      <label
                        cssClasses={["set-empty"]}
                        xalign={0}
                        label="No hay aplicaciones reproduciendo sonido ahora mismo."
                      />
                    </box>
                  </box>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Ecualizador y protección"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <SettingToggle
                      title="MAC EQ"
                      desc="Siete bandas, corte de subgraves y límite para que nunca sature"
                      active={eqServiceActive}
                      onToggle={(v) => toggleMacEq(v)}
                    />
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-row"]}
                      spacing={10}
                      visible={eqServiceActive}
                    >
                      <label
                        cssClasses={["set-row-title"]}
                        xalign={0}
                        label="Perfil de sonido"
                      />
                      <box cssClasses={["set-segmented"]} homogeneous>
                        {EQ_PROFILES.map((profile) => (
                          <button
                            cssClasses={eqProfile((cur) =>
                              cur === profile.id
                                ? ["set-seg", "active"]
                                : ["set-seg"],
                            )}
                            onClicked={() => void setEqProfile(profile.id)}
                          >
                            <label label={profile.label} />
                          </button>
                        ))}
                      </box>
                    </box>
                  </box>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Salida principal"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-row"]}
                      spacing={8}
                    >
                      <centerbox>
                        <label
                          $type="start"
                          cssClasses={["set-row-title"]}
                          label="Volumen maestro"
                        />
                        <box $type="end" spacing={8}>
                          <label
                            cssClasses={["set-val-pill"]}
                            label={volState((v) =>
                              v.muted ? "Silenciado" : `${v.vol}%`,
                            )}
                          />
                          <button
                            cssClasses={["set-btn"]}
                            onClicked={() => toggleMuteLive()}
                          >
                            <label
                              label={volState((v) =>
                                v.muted ? "Activar" : "Silenciar",
                              )}
                            />
                          </button>
                        </box>
                      </centerbox>
                      <slider
                        cssClasses={["set-slider"]}
                        min={0}
                        max={100}
                        value={volState((v) => v.vol)}
                        onChangeValue={(_, __, value: number) => {
                          if (Number.isFinite(value)) setVolumeLive(value)
                          return false
                        }}
                      />
                    </box>

                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-row"]}
                      spacing={4}
                    >
                      <For each={audioSinks}>
                        {(sink) => (
                          <button
                            cssClasses={
                              sink.active
                                ? ["set-list-item", "active"]
                                : ["set-list-item"]
                            }
                            onClicked={() => selectAudioSink(sink.name)}
                          >
                            <centerbox>
                              <label
                                $type="start"
                                ellipsize={Pango.EllipsizeMode.END}
                                maxWidthChars={56}
                                label={sink.desc}
                              />
                              <label
                                $type="end"
                                cssClasses={
                                  sink.active
                                    ? ["set-live-tag"]
                                    : ["set-mono-val"]
                                }
                                label={sink.active ? "Activo" : ""}
                              />
                            </centerbox>
                          </button>
                        )}
                      </For>
                    </box>
                  </box>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Entrada (Micrófono)"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-row"]}
                      spacing={8}
                    >
                      <centerbox>
                        <label
                          $type="start"
                          cssClasses={["set-row-title"]}
                          label="Ganancia"
                        />
                        <box $type="end" spacing={8}>
                          <label
                            cssClasses={["set-val-pill"]}
                            label={micLabel}
                          />
                          <button
                            cssClasses={["set-btn"]}
                            onClicked={() => toggleMicMute()}
                          >
                            <label
                              label={micMuted((m) =>
                                m ? "Activar" : "Silenciar",
                              )}
                            />
                          </button>
                        </box>
                      </centerbox>
                      <slider
                        cssClasses={["set-slider"]}
                        min={0}
                        max={100}
                        value={micVol}
                        onChangeValue={(_, __, value: number) => {
                          if (Number.isFinite(value)) setMicVolume(value)
                          return false
                        }}
                      />
                    </box>

                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-row"]}
                      spacing={4}
                    >
                      <For each={audioSources}>
                        {(src) => (
                          <button
                            cssClasses={
                              src.active
                                ? ["set-list-item", "active"]
                                : ["set-list-item"]
                            }
                            onClicked={() => selectAudioSource(src.name)}
                          >
                            <centerbox>
                              <label
                                $type="start"
                                ellipsize={Pango.EllipsizeMode.END}
                                maxWidthChars={56}
                                label={src.desc}
                              />
                              <label
                                $type="end"
                                cssClasses={
                                  src.active
                                    ? ["set-live-tag"]
                                    : ["set-mono-val"]
                                }
                                label={src.active ? "Activo" : ""}
                              />
                            </centerbox>
                          </button>
                        )}
                      </For>
                    </box>
                  </box>
                </box>
              </box>

              {/* ── 5. RED ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "red")}
              >
                <centerbox cssClasses={["set-page-head"]}>
                  <box
                    $type="start"
                    orientation={Gtk.Orientation.VERTICAL}
                    spacing={3}
                  >
                    <label
                      cssClasses={["set-page-title-plain"]}
                      xalign={0}
                      label="Red"
                    />
                    <label
                      cssClasses={["set-page-sub"]}
                      xalign={0}
                      label="Conexión Wi-Fi, dirección IP y perfiles guardados"
                    />
                  </box>
                  <box $type="end" valign={Gtk.Align.CENTER} spacing={6}>
                    <button
                      cssClasses={["set-btn"]}
                      onClicked={() => {
                        void refreshNetSummary()
                        void refreshWifi(true)
                      }}
                    >
                      <label label="Escanear" />
                    </button>
                    <button
                      cssClasses={wifiEnabled((on) =>
                        on ? ["set-btn", "primary"] : ["set-btn"],
                      )}
                      onClicked={() => void toggleWifiPower()}
                    >
                      <label
                        label={wifiEnabled((on) =>
                          on ? "Wi-Fi activo" : "Wi-Fi apagado",
                        )}
                      />
                    </button>
                  </box>
                </centerbox>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <centerbox cssClasses={["set-info-row"]}>
                    <label
                      $type="start"
                      cssClasses={["set-info-lbl"]}
                      label="Interfaz activa"
                    />
                    <label
                      $type="end"
                      cssClasses={["set-info-val"]}
                      label={netSummary((n) => `${n.iface} · ${n.ip}`)}
                    />
                  </centerbox>
                </box>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                  visible={wifiPassSsid((s) => s !== null)}
                >
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={8}
                  >
                    <label
                      cssClasses={["set-row-title"]}
                      xalign={0}
                      label={wifiPassSsid((s) => `Contraseña para ${s ?? ""}`)}
                    />
                    <box spacing={6}>
                      <entry
                        hexpand
                        visibility={false}
                        cssClasses={["set-entry"]}
                        placeholderText="Introduce la clave..."
                        $={(e: Gtk.Entry) => {
                          e.connect("notify::text", () =>
                            setWifiPassInput(e.text),
                          )
                          wifiPassSsid.subscribe(() => {
                            if (wifiPassSsid.get() === null) e.text = ""
                          })
                        }}
                        onActivate={() => {
                          const ssid = wifiPassSsid.get()
                          if (ssid && wifiPassInput.get()) {
                            void submitWifiPassword(ssid, wifiPassInput.get())
                          }
                        }}
                      />
                      <button
                        cssClasses={["set-btn", "primary"]}
                        onClicked={() => {
                          const ssid = wifiPassSsid.get()
                          if (ssid && wifiPassInput.get()) {
                            void submitWifiPassword(ssid, wifiPassInput.get())
                          }
                        }}
                      >
                        <label label="Conectar" />
                      </button>
                      <button
                        cssClasses={["set-btn"]}
                        onClicked={() => setWifiPassSsid(null)}
                      >
                        <label label="Cancelar" />
                      </button>
                    </box>
                  </box>
                </box>

                <label
                  cssClasses={["set-error"]}
                  xalign={0}
                  visible={wifiError((e) => e.length > 0)}
                  label={wifiError}
                />

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  spacing={6}
                  visible={wifiEnabled}
                >
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Redes cercanas"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-row"]}
                      spacing={4}
                    >
                      <For each={wifiNetworks}>
                        {(net) => (
                          <button
                            cssClasses={
                              net.inUse
                                ? ["set-list-item", "active"]
                                : ["set-list-item"]
                            }
                            onClicked={() => void handleWifiClick(net)}
                          >
                            <centerbox>
                              <label $type="start" label={net.ssid} />
                              <label
                                $type="end"
                                cssClasses={
                                  net.inUse
                                    ? ["set-live-tag"]
                                    : ["set-mono-val"]
                                }
                                label={wifiBusySsid((busy) =>
                                  busy === net.ssid
                                    ? "Conectando..."
                                    : net.inUse
                                      ? `Conectado · ${net.signal}%`
                                      : `${net.signal}%`,
                                )}
                              />
                            </centerbox>
                          </button>
                        )}
                      </For>
                    </box>
                  </box>
                </box>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  spacing={6}
                  visible={netSummary((n) => n.savedWifi.length > 0)}
                >
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Redes guardadas"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-row"]}
                      spacing={4}
                    >
                      <For each={netSummary((n) => n.savedWifi)}>
                        {(name: string) => (
                          <centerbox cssClasses={["set-saved-row"]}>
                            <label $type="start" label={name} />
                            <button
                              $type="end"
                              cssClasses={["set-btn"]}
                              onClicked={() => forgetSavedWifi(name)}
                            >
                              <label label="Olvidar" />
                            </button>
                          </centerbox>
                        )}
                      </For>
                    </box>
                  </box>
                </box>
              </box>

              {/* ── 6. BLUETOOTH ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "bluetooth")}
              >
                <centerbox cssClasses={["set-page-head"]}>
                  <box
                    $type="start"
                    orientation={Gtk.Orientation.VERTICAL}
                    spacing={3}
                  >
                    <label
                      cssClasses={["set-page-title-plain"]}
                      xalign={0}
                      label="Bluetooth"
                    />
                    <label
                      cssClasses={["set-page-sub"]}
                      xalign={0}
                      label="Empareja, conecta o elimina dispositivos cercanos"
                    />
                  </box>
                  <box $type="end" valign={Gtk.Align.CENTER} spacing={6}>
                    <button
                      cssClasses={["set-btn"]}
                      sensitive={btScanning((s) => !s)}
                      onClicked={() =>
                        startBtScan(() => void refreshBluetooth())
                      }
                    >
                      <label
                        label={btScanning((s) =>
                          s ? "Buscando..." : "Escanear",
                        )}
                      />
                    </button>
                    <button
                      cssClasses={btEnabled((on) =>
                        on ? ["set-btn", "primary"] : ["set-btn"],
                      )}
                      onClicked={() => void toggleBtPower()}
                    >
                      <label
                        label={btEnabled((on) => (on ? "Activo" : "Apagado"))}
                      />
                    </button>
                  </box>
                </centerbox>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={4}
                  >
                    <For each={btDevices}>
                      {(dev) => (
                        <centerbox cssClasses={["set-saved-row"]}>
                          <button
                            $type="start"
                            hexpand
                            cssClasses={
                              dev.connected
                                ? ["set-list-item", "active"]
                                : ["set-list-item"]
                            }
                            onClicked={() => void toggleBtDevice(dev)}
                          >
                            <centerbox>
                              <label $type="start" label={dev.name} />
                              <label
                                $type="end"
                                cssClasses={
                                  dev.connected
                                    ? ["set-live-tag"]
                                    : ["set-mono-val"]
                                }
                                label={btBusyMac((busy) =>
                                  busy === dev.mac
                                    ? "Conectando..."
                                    : dev.connected
                                      ? "Conectado"
                                      : "Disponible",
                                )}
                              />
                            </centerbox>
                          </button>
                          <button
                            $type="end"
                            cssClasses={["set-btn"]}
                            onClicked={() =>
                              forgetBtDevice(
                                dev.mac,
                                () => void refreshBluetooth(),
                              )
                            }
                          >
                            <label label="Olvidar" />
                          </button>
                        </centerbox>
                      )}
                    </For>
                    <label
                      cssClasses={["set-empty"]}
                      xalign={0}
                      visible={btDevices((l) => l.length === 0)}
                      label={btEnabled((on) =>
                        on
                          ? "Sin dispositivos emparejados. Pulsa Escanear."
                          : "Bluetooth apagado.",
                      )}
                    />
                  </box>
                </box>
              </box>

              {/* ── 7. SISTEMA Y ENERGÍA ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "sistema")}
              >
                <PageHeader
                  title="Sistema y energía"
                  subtitle="Sesión, energía y datos del equipo"
                />

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Sesión y apagado"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-row"]}
                      spacing={12}
                    >
                      <box spacing={10} homogeneous>
                        <button
                          cssClasses={["set-power-card"]}
                          onClicked={() => {
                            closeSettingsModal()
                            openLockScreen()
                          }}
                        >
                          <box
                            orientation={Gtk.Orientation.VERTICAL}
                            valign={Gtk.Align.CENTER}
                            spacing={2}
                          >
                            <label
                              cssClasses={["set-power-title"]}
                              label="Bloquear"
                            />
                            <label
                              cssClasses={["set-power-sub"]}
                              label="Super + L"
                            />
                          </box>
                        </button>
                        <button
                          cssClasses={["set-power-card"]}
                          onClicked={() => {
                            closeSettingsModal()
                            execAsync(["systemctl", "suspend"]).catch(() => {})
                          }}
                        >
                          <box
                            orientation={Gtk.Orientation.VERTICAL}
                            valign={Gtk.Align.CENTER}
                            spacing={2}
                          >
                            <label
                              cssClasses={["set-power-title"]}
                              label="Suspender"
                            />
                            <label
                              cssClasses={["set-power-sub"]}
                              label="Modo reposo"
                            />
                          </box>
                        </button>
                        <button
                          cssClasses={pendingPower((p) =>
                            p === "reboot"
                              ? ["set-power-card", "warn"]
                              : ["set-power-card"],
                          )}
                          onClicked={() =>
                            setPendingPower(
                              pendingPower.get() === "reboot" ? null : "reboot",
                            )
                          }
                        >
                          <box
                            orientation={Gtk.Orientation.VERTICAL}
                            valign={Gtk.Align.CENTER}
                            spacing={2}
                          >
                            <label
                              cssClasses={["set-power-title"]}
                              label="Reiniciar"
                            />
                            <label
                              cssClasses={["set-power-sub"]}
                              label="Con confirmación"
                            />
                          </box>
                        </button>
                        <button
                          cssClasses={pendingPower((p) =>
                            p === "poweroff"
                              ? ["set-power-card", "danger"]
                              : ["set-power-card"],
                          )}
                          onClicked={() =>
                            setPendingPower(
                              pendingPower.get() === "poweroff"
                                ? null
                                : "poweroff",
                            )
                          }
                        >
                          <box
                            orientation={Gtk.Orientation.VERTICAL}
                            valign={Gtk.Align.CENTER}
                            spacing={2}
                          >
                            <label
                              cssClasses={["set-power-title"]}
                              label="Apagar"
                            />
                            <label
                              cssClasses={["set-power-sub"]}
                              label="Con confirmación"
                            />
                          </box>
                        </button>
                      </box>

                      <centerbox
                        visible={pendingPower((p) => p !== null)}
                        cssClasses={["set-confirm-strip"]}
                      >
                        <label
                          $type="start"
                          cssClasses={["set-row-title"]}
                          label={pendingPower((p) =>
                            p === "reboot"
                              ? "¿Reiniciar el equipo ahora?"
                              : p === "poweroff"
                                ? "¿Apagar el equipo ahora?"
                                : "¿Cerrar la sesión actual de Hyprland?",
                          )}
                        />
                        <box $type="end" spacing={8}>
                          <button
                            cssClasses={["set-btn"]}
                            onClicked={() => setPendingPower(null)}
                          >
                            <label label="Cancelar" />
                          </button>
                          <button
                            cssClasses={["set-btn", "danger-solid"]}
                            onClicked={() => {
                              const p = pendingPower.get()
                              if (p) runPowerAction(p)
                            }}
                          >
                            <label label="Confirmar" />
                          </button>
                        </box>
                      </centerbox>

                      <centerbox>
                        <label
                          $type="start"
                          cssClasses={["set-row-desc"]}
                          label="Cerrar la sesión de Hyprland y volver al gestor de inicio"
                        />
                        <button
                          $type="end"
                          cssClasses={pendingPower((p) =>
                            p === "logout" ? ["set-btn", "warn"] : ["set-btn"],
                          )}
                          onClicked={() =>
                            setPendingPower(
                              pendingPower.get() === "logout" ? null : "logout",
                            )
                          }
                        >
                          <label label="Cerrar sesión" />
                        </button>
                      </centerbox>
                    </box>
                  </box>
                </box>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <SettingToggle
                    title="No molestar"
                    desc="Silencia las notificaciones emergentes"
                    active={userSettings((s) => s.dnd)}
                    onToggle={(v) => setDndEnabled(v)}
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={10}
                    visible={powerProfile((p) => p !== null)}
                  >
                    <label
                      cssClasses={["set-row-title"]}
                      xalign={0}
                      label="Perfil de energía"
                    />
                    <box cssClasses={["set-segmented"]} homogeneous>
                      {[
                        { id: "power-saver", lbl: "Ahorro" },
                        { id: "balanced", lbl: "Equilibrado" },
                        { id: "performance", lbl: "Rendimiento" },
                      ].map((pf) => (
                        <button
                          cssClasses={powerProfile((cur) =>
                            cur === pf.id ? ["set-seg", "active"] : ["set-seg"],
                          )}
                          onClicked={() => applyPowerProfile(pf.id)}
                        >
                          <label label={pf.lbl} />
                        </button>
                      ))}
                    </box>
                  </box>
                </box>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <IdleRow title="Apagar la pantalla" key_="idleOffMin" />
                  <IdleRow title="Bloquear la sesión" key_="idleLockMin" />
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label="Información del equipo"
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <InfoRow label="Sistema" value={aboutInfo((a) => a.os)} />
                    <InfoRow
                      label="Kernel"
                      value={aboutInfo((a) => a.kernel)}
                    />
                    <InfoRow
                      label="Compositor"
                      value={aboutInfo((a) => a.hypr)}
                    />
                    <InfoRow label="CPU" value={aboutInfo((a) => a.cpu)} />
                    <InfoRow label="GPU" value={aboutInfo((a) => a.gpu)} />
                    <InfoRow label="Memoria" value={aboutInfo((a) => a.ram)} />
                    <InfoRow
                      label="Tiempo activo"
                      value={aboutInfo((a) => a.uptime)}
                    />
                  </box>
                </box>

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
                        label="Actualizar MacDots"
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label="Descarga los últimos cambios y recarga únicamente los módulos modificados"
                      />
                    </box>
                    <button
                      $type="end"
                      cssClasses={["set-btn", "primary"]}
                      valign={Gtk.Align.CENTER}
                      onClicked={() => {
                        closeSettingsModal()
                        openUpdaterModal(true)
                      }}
                    >
                      <label label="Actualizar" />
                    </button>
                  </centerbox>
                </box>
              </box>

              {/* ── 8. DIAGNÓSTICO Y MONITOR (BTOP) ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "diagnostico")}
              >
                <PageHeader
                  title="Diagnóstico del sistema"
                  subtitle="Estado de los servicios y del escritorio"
                  actionLabel="Analizar"
                  onAction={() => {
                    void runSystemDiagnostics()
                  }}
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
                        label="Administrador de tareas"
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label="CPU por núcleo, RAM/Swap, búsqueda de procesos y señales POSIX en tiempo real"
                      />
                    </box>
                    <button
                      $type="end"
                      cssClasses={["set-btn", "primary"]}
                      valign={Gtk.Align.CENTER}
                      onClicked={() => {
                        closeSettingsModal()
                        openTaskManager()
                      }}
                    >
                      <label label="Abrir monitor" />
                    </button>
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
                        label="Acciones rápidas de mantenimiento"
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label={diagUpdatedAt((t) =>
                          t
                            ? `Último análisis a las ${t}`
                            : "Comprueba Hyprland, audio, enlaces y shell-core",
                        )}
                      />
                    </box>
                    <box $type="end" spacing={8} valign={Gtk.Align.CENTER}>
                      <button
                        cssClasses={["set-btn"]}
                        onClicked={() => {
                          execAsync(["hyprctl", "reload"]).catch(() => {})
                        }}
                      >
                        <label label="Recargar Hyprland" />
                      </button>
                      <button
                        cssClasses={["set-btn"]}
                        onClicked={() => {
                          closeSettingsModal()
                          openUpdaterModal(false)
                        }}
                      >
                        <label label="Actualizador" />
                      </button>
                    </box>
                  </centerbox>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label={diagRunning((r) =>
                      r
                        ? "Ejecutando comprobaciones..."
                        : "Resultado de comprobaciones",
                    )}
                  />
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
                            maxWidthChars={46}
                            label={item.detail}
                          />
                        </centerbox>
                      )}
                    </For>
                  </box>
                </box>
              </box>

              {/* ── 9. ACERCA DE MACDOTS ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "acerca")}
              >
                <PageHeader
                  title="Acerca de MacDots"
                  subtitle="Arch / CachyOS con Hyprland"
                />

                <box
                  cssClasses={["upd-hero", "set-about-hero"]}
                  orientation={Gtk.Orientation.VERTICAL}
                >
                  <MacAscii3D
                    active={createComputed(
                      [settingsVisible, activeTab],
                      (vis, tab) => vis && tab === "acerca",
                    )}
                    height={146}
                    subtitle="macdots · Arch / CachyOS + Hyprland"
                  />
                </box>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <InfoRow label="Proyecto" value="MacDots" />
                  <InfoRow label="Autor" value="macorredor270" />
                  <InfoRow
                    label="Repositorio"
                    value="github.com/macorredor270/MacDots"
                  />
                  <InfoRow
                    label="Versión local"
                    value={updateStatus((u) =>
                      u.localSha ? `main · ${u.localSha}` : "main",
                    )}
                  />
                  <InfoRow
                    label="Arquitectura"
                    value="AGS v3 + GTK4 + TypeScript · Rust workspace"
                  />
                </box>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <InfoRow label="Sistema" value={aboutInfo((a) => a.os)} />
                  <InfoRow label="Kernel" value={aboutInfo((a) => a.kernel)} />
                  <InfoRow
                    label="Compositor"
                    value={aboutInfo((a) => a.hypr)}
                  />
                  <InfoRow label="CPU" value={aboutInfo((a) => a.cpu)} />
                  <InfoRow label="GPU" value={aboutInfo((a) => a.gpu)} />
                  <InfoRow label="Memoria" value={aboutInfo((a) => a.ram)} />
                  <InfoRow
                    label="Tiempo activo"
                    value={aboutInfo((a) => a.uptime)}
                  />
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
                    <label label="Abrir GitHub" />
                  </button>
                  <button
                    cssClasses={["set-btn", "primary"]}
                    onClicked={() => {
                      closeSettingsModal()
                      openUpdaterModal(false)
                    }}
                  >
                    <label label="Abrir actualizador" />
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
