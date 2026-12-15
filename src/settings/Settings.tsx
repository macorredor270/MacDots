import app from "ags/gtk4/app"
import { fit } from "../services/fit"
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
  setMonitorResolution,
  parseResolution,
  pendingRes,
  resError,
  setResError,
  keepResolution,
  revertResolution,
  RES_MIN,
  RES_MAX,
  REVERT_SECONDS,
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
import { LANGS, lang, setLang, tx } from "../i18n"
import { allLayouts, mainLayout } from "../services/keyboard"
import { openFondosModal } from "../fondos/Fondos"
import { openLockScreen } from "../lockscreen/LockScreen"
import { openUpdaterModal } from "../updater/UpdaterModal"
import { openTaskManager } from "../taskmanager/TaskManager"
import { ProjectCard, refreshFailures } from "../components/ProjectCard"
import { MacAscii3D } from "../components/MacAscii3D"
import { CommunityPage } from "./Community"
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
  | "comunidad"

type PowerConfirm = "reboot" | "poweroff" | "logout" | null

interface NavSection {
  title: string
  items: { id: SettingsTab; label: string; icon: string }[]
}

const NAV_SECTIONS: NavSection[] = [
  {
    title: tx("Entorno"),
    items: [
      { id: "escritorio", label: tx("Escritorio y Hyprland"), icon: "desktop.svg" },
      { id: "barra", label: tx("Barra e interfaz"), icon: "bar.svg" },
      { id: "pantallas", label: tx("Pantallas y entrada"), icon: "display.svg" },
    ],
  },
  {
    title: tx("Dispositivos"),
    items: [
      { id: "audio", label: tx("Audio y mezclador"), icon: "vol.svg" },
      { id: "red", label: tx("Red"), icon: "wifi.svg" },
      { id: "bluetooth", label: "Bluetooth", icon: "bluetooth.svg" },
    ],
  },
  {
    title: tx("Equipo"),
    items: [
      { id: "sistema", label: tx("Sistema y energía"), icon: "power.svg" },
      { id: "diagnostico", label: tx("Diagnóstico"), icon: "cpu.svg" },
      { id: "acerca", label: tx("Acerca de MacDots"), icon: "mac.svg" },
    ],
  },
  {
    title: tx("Comunidad"),
    items: [{ id: "comunidad", label: tx("Chat"), icon: "chat.svg" }],
  },
]

export const [settingsVisible, setSettingsVisible] = createState(false)
const [activeTab, setActiveTab] = createState<SettingsTab>("escritorio")
const [pendingPower, setPendingPower] = createState<PowerConfirm>(null)
const [wifiPassInput, setWifiPassInput] = createState("")
const [resW, setResW] = createState("")
const [resH, setResH] = createState("")
const [resHz, setResHz] = createState("")
let settingsWin: Astal.Window | null = null

// La ventana se construye al abrirla por primera vez: menos memoria y arranque.
function ensureWindow() {
  const monitor = app.get_monitors()[0]
  if (!settingsWin && monitor) createRoot(() => Settings(monitor))
}


const micLabel = createComputed([micVol, micMuted], (vol, muted) =>
  muted ? tx("Silenciado") : `${vol}%`,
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
  refreshFailures()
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

// Se ve en cualquier idioma: quien arranque en uno que no entiende lo encuentra.
function LanguagePicker() {
  const filas = [0, 4, 8].map((i) => LANGS.slice(i, i + 4))
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
      <label
        cssClasses={["set-sub-lbl"]}
        xalign={0}
        label={lang === "en" ? "Language" : `${tx("Idioma")} · Language`}
      />
      <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-row"]} spacing={8}>
          {filas.map((fila) => (
            <box cssClasses={["set-segmented"]} homogeneous>
              {fila.map(([id, nombre]) => (
                <button
                  cssClasses={id === lang ? ["set-seg", "active"] : ["set-seg"]}
                  onClicked={() => setLang(id)}
                >
                  <label label={nombre} />
                </button>
              ))}
            </box>
          ))}
          <label
            cssClasses={["set-row-desc"]}
            xalign={0}
            wrap
            label={tx("Al cambiarlo, la barra se reinicia en unos segundos")}
          />
          <label
            cssClasses={["set-row-desc"]}
            xalign={0}
            wrap
            label={tx("El menú de arranque cambia al ejecutar ./instalar.sh")}
          />
        </box>
      </box>
    </box>
  )
}

function KeyboardPicker() {
  const layouts = allLayouts()
  const nombre = (id: string) => layouts.find((l) => l.id === id)?.name ?? id
  const [query, setQuery] = createState("")
  const shown = query((q) => {
    const t = q.trim().toLocaleLowerCase()
    if (!t) return layouts
    return layouts.filter((l) => l.name.toLocaleLowerCase().includes(t) || l.id.startsWith(t))
  })
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
      <label
        cssClasses={["set-row-desc"]}
        xalign={0}
        wrap
        label={userSettings((s) => {
          const actual = nombre(mainLayout(s.kbLayout))
          return s.kbLayout.includes(",") ? tx("{0} · Alt + Shift cambia a inglés", actual) : actual
        })}
      />
      <entry
        cssClasses={["set-entry"]}
        placeholderText={tx("Buscar distribución...")}
        onNotifyText={(self) => setQuery(self.text)}
      />
      <Gtk.ScrolledWindow heightRequest={190} hscrollbarPolicy={Gtk.PolicyType.NEVER}>
        <box orientation={Gtk.Orientation.VERTICAL} spacing={2}>
          <For each={shown}>
            {(l) => (
              <button
                cssClasses={userSettings((s) =>
                  mainLayout(s.kbLayout) === l.id ? ["set-list-item", "active"] : ["set-list-item"],
                )}
                onClicked={() => void setKbLayout(l.id)}
              >
                <box spacing={8}>
                  <label hexpand xalign={0} ellipsize={Pango.EllipsizeMode.END} label={l.name} />
                  <label cssClasses={["set-row-desc"]} label={l.id} />
                </box>
              </button>
            )}
          </For>
        </box>
      </Gtk.ScrolledWindow>
      <label
        cssClasses={["set-row-desc"]}
        visible={shown((l) => l.length === 0)}
        label={tx("Ningún teclado coincide")}
      />
    </box>
  )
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
            <label label={min === 0 ? tx("Nunca") : tx("{0} min", min)} />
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

function applyCustomRes(mon: { name: string; width: number; height: number; refreshRate: number; scale: number; modes: string[] }) {
  const r = parseResolution(resW.get() || String(mon.width), resH.get() || String(mon.height), resHz.get())
  if ("error" in r) return setResError(r.error)
  setMonitorResolution(mon, r.mode)
}

export function Settings(monitor: Gdk.Monitor) {
  const size = fit(monitor, 1060, 680)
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
          widthRequest={size.width}
          heightRequest={size.height}
          overflow={Gtk.Overflow.HIDDEN}
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
        >
          {/* Sidebar estructurada */}
          <box
            orientation={Gtk.Orientation.VERTICAL}
            cssClasses={["settings-sidebar"]}
            widthRequest={240}
            hexpand={false}
            spacing={14}
          >
            <centerbox cssClasses={["settings-top-bar"]}>
              <box $type="start" spacing={8} valign={Gtk.Align.CENTER}>
                <image
                  file={`${ICONS_DIR}/settings.svg`}
                  pixelSize={15}
                  cssClasses={["stat-icon"]}
                />
                <label cssClasses={["settings-brand"]} label={tx("Ajustes")} />
                <label
                  cssClasses={["set-saved-tag"]}
                  visible={savedNotice}
                  label={tx("Guardado")}
                />
              </box>
              <button
                $type="end"
                cssClasses={["set-close-btn"]}
                tooltipText={tx("Cerrar (Esc)")}
                onClicked={() => closeSettingsModal()}
              >
                <label label="×" />
              </button>
            </centerbox>

            <Gtk.ScrolledWindow vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER}>
            <box orientation={Gtk.Orientation.VERTICAL} spacing={14} valign={Gtk.Align.START}>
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
            </Gtk.ScrolledWindow>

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
                <label label={tx("Selector de fondos")} xalign={0} hexpand />
              </button>
              <button
                cssClasses={["set-nav-btn"]}
                onClicked={() => {
                  closeSettingsModal()
                  openLockScreen()
                }}
              >
                <label label={tx("Bloquear pantalla")} xalign={0} hexpand />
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
                  title={tx("Escritorio y Hyprland")}
                  subtitle={tx("Se aplican y se guardan al instante")}
                  actionLabel={tx("Restaurar valores")}
                  onAction={() => resetHyprlandDefaults()}
                />

                <LanguagePicker />

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label={tx("Geometría de ventanas")}
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <SettingSlider
                      title={tx("Separación entre ventanas")}
                      desc={tx("Espacio interior entre mosaicos")}
                      valueLabel={userSettings((s) => `${s.gapsIn} px`)}
                      min={0}
                      max={20}
                      value={userSettings((s) => s.gapsIn)}
                      onChange={(v) => setGapsIn(v)}
                    />
                    <SettingSlider
                      title={tx("Margen exterior")}
                      desc={tx("Separación respecto a los bordes de la pantalla")}
                      valueLabel={userSettings((s) => `${s.gapsOut} px`)}
                      min={0}
                      max={28}
                      value={userSettings((s) => s.gapsOut)}
                      onChange={(v) => setGapsOut(v)}
                    />
                    <SettingSlider
                      title={tx("Radio de esquinas")}
                      desc={tx("Curvatura de las ventanas en Hyprland")}
                      valueLabel={userSettings((s) => `${s.rounding} px`)}
                      min={0}
                      max={20}
                      value={userSettings((s) => s.rounding)}
                      onChange={(v) => setRounding(v)}
                    />
                    <SettingSlider
                      title={tx("Grosor de borde")}
                      desc={tx("Borde perimetral de las ventanas activas e inactivas")}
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
                    label={tx("Cristal, desenfoque y rendimiento")}
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <SettingToggle
                      title={tx("Desenfoque de cristal (Blur)")}
                      desc={tx("Activa el desenfoque por capa del compositor")}
                      active={userSettings((s) => s.blur)}
                      onToggle={(v) => setBlurEnabled(v)}
                    />
                    <SettingSlider
                      title={tx("Radio de desenfoque")}
                      valueLabel={userSettings((s) => `${s.blurSize}`)}
                      min={1}
                      max={16}
                      value={userSettings((s) => s.blurSize)}
                      onChange={(v) => setBlurSize(v)}
                    />
                    <SettingSlider
                      title={tx("Pasadas de desenfoque")}
                      valueLabel={userSettings((s) => `${s.blurPasses}`)}
                      min={1}
                      max={5}
                      value={userSettings((s) => s.blurPasses)}
                      onChange={(v) => setBlurPasses(v)}
                    />
                    <SettingToggle
                      title={tx("Animaciones del compositor")}
                      desc={tx("Transiciones al abrir, mover y cambiar escritorios")}
                      active={userSettings((s) => s.animations)}
                      onToggle={(v) => setAnimationsEnabled(v)}
                    />
                    <SettingToggle
                      title={tx("Game Mode")}
                      desc={tx("Desactiva blur, sombras, gaps y animaciones para máximos FPS")}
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
                  title={tx("Barra e interfaz")}
                  subtitle={tx("Qué muestra la barra y cómo se mueve la interfaz")}
                />

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label={tx("Módulos visibles")}
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <SettingToggle
                      title={tx("Chip de música")}
                      desc={tx("Muestra la pista activa en la isla izquierda")}
                      active={userSettings((s) => s.showMediaChip)}
                      onToggle={(v) => setBarOption("showMediaChip", v)}
                    />
                    <SettingToggle
                      title={tx("Uso de CPU")}
                      desc={tx("Porcentaje en tiempo real en la isla derecha")}
                      active={userSettings((s) => s.showCpu)}
                      onToggle={(v) => setBarOption("showCpu", v)}
                    />
                    <SettingToggle
                      title={tx("Temperatura del procesador")}
                      desc={tx("Lectura térmica en °C")}
                      active={userSettings((s) => s.showTemp)}
                      onToggle={(v) => setBarOption("showTemp", v)}
                    />
                    <SettingToggle
                      title={tx("Memoria RAM")}
                      desc={tx("Porcentaje de memoria utilizada")}
                      active={userSettings((s) => s.showMem)}
                      onToggle={(v) => setBarOption("showMem", v)}
                    />
                    <SettingToggle
                      title={tx("Velocidad de red")}
                      desc={tx("Tráfico de descarga en vivo")}
                      active={userSettings((s) => s.showNet)}
                      onToggle={(v) => setBarOption("showNet", v)}
                    />
                    <SettingToggle
                      title={tx("Reloj en formato 24 horas")}
                      desc={tx("Desactiva para usar formato 12h AM/PM")}
                      active={userSettings((s) => s.clock24h)}
                      onToggle={(v) => setBarOption("clock24h", v)}
                    />
                  </box>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label={tx("Legibilidad y movimiento")}
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <SettingToggle
                      title={tx("Opacidad alta")}
                      desc={tx("Superficies casi sólidas para fondos muy claros o saturados")}
                      active={userSettings((s) => s.highOpacity)}
                      onToggle={(v) => setHighOpacity(v)}
                    />
                    <SettingToggle
                      title={tx("Movimiento reducido")}
                      desc={tx("Desactiva transiciones y desplazamientos en toda la shell")}
                      active={userSettings((s) => s.reducedMotion)}
                      onToggle={(v) => setReducedMotion(v)}
                    />
                    <SettingToggle
                      title={tx("Indicador OSD flotante")}
                      desc={tx("Muestra barra discreta al ajustar volumen, micro o brillo")}
                      active={userSettings((s) => s.osdEnabled)}
                      onToggle={(v) => setOsdEnabled(v)}
                    />
                    <SettingToggle
                      title={tx("Ayuda al iniciar el equipo")}
                      desc={tx("Abre la ventana de Super + H cada vez que enciendes el equipo")}
                      active={userSettings((s) => s.welcomeOnBoot)}
                      onToggle={(v) => updateSettings({ welcomeOnBoot: v })}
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
                  title={tx("Pantallas y entrada")}
                  subtitle={tx("Escala, teclado y ratón")}
                  actionLabel={tx("Detectar")}
                  onAction={() => void refreshMonitors()}
                />

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label={tx("Monitores")}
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
                          <label
                            cssClasses={["set-sub-lbl"]}
                            xalign={0}
                            label="Resolución"
                          />
                          <box cssClasses={["set-segmented"]} homogeneous>
                            {mon.modes.slice(0, 5).map((m) => (
                              <button
                                cssClasses={
                                  m === `${mon.width}x${mon.height}`
                                    ? ["set-seg", "active"]
                                    : ["set-seg"]
                                }
                                onClicked={() => setMonitorResolution(mon, m)}
                              >
                                <label label={m.replace("x", "×")} />
                              </button>
                            ))}
                          </box>
                          <label
                            cssClasses={["set-row-sub"]}
                            xalign={0}
                            wrap
                            label={`O escribe una exacta (${RES_MIN}–${RES_MAX} px). Hz vacío = el máximo.`}
                          />
                          <box spacing={6}>
                            <entry
                              cssClasses={["set-entry"]}
                              widthChars={6}
                              placeholderText={String(mon.width)}
                              $={(e: Gtk.Entry) => {
                                e.connect("notify::text", () => setResW(e.text))
                              }}
                              onActivate={() => applyCustomRes(mon)}
                            />
                            <label label="×" />
                            <entry
                              cssClasses={["set-entry"]}
                              widthChars={6}
                              placeholderText={String(mon.height)}
                              $={(e: Gtk.Entry) => {
                                e.connect("notify::text", () => setResH(e.text))
                              }}
                              onActivate={() => applyCustomRes(mon)}
                            />
                            <label label="@" />
                            <entry
                              cssClasses={["set-entry"]}
                              widthChars={5}
                              placeholderText={String(mon.refreshRate)}
                              $={(e: Gtk.Entry) => {
                                e.connect("notify::text", () => setResHz(e.text))
                              }}
                              onActivate={() => applyCustomRes(mon)}
                            />
                            <label label="Hz" />
                            <button
                              cssClasses={["set-btn", "primary"]}
                              onClicked={() => applyCustomRes(mon)}
                            >
                              <label label="Aplicar" />
                            </button>
                          </box>
                          <label
                            cssClasses={["set-row-sub"]}
                            xalign={0}
                            wrap
                            visible={resError((e) => e !== "")}
                            label={resError((e) => e)}
                          />
                        </box>
                      )}
                    </For>
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-row"]}
                      spacing={8}
                      visible={pendingRes((p) => p !== null)}
                    >
                      <label
                        cssClasses={["set-row-title"]}
                        xalign={0}
                        wrap
                        label={pendingRes(
                          (p) =>
                            `¿Mantener ${p?.next.replace("x", "×").replace("@", " @ ")}? Se deshace solo en ${p?.left ?? REVERT_SECONDS} s`,
                        )}
                      />
                      <box spacing={6}>
                        <button
                          cssClasses={["set-btn", "primary"]}
                          onClicked={() => keepResolution()}
                        >
                          <label label="Mantener" />
                        </button>
                        <button
                          cssClasses={["set-btn"]}
                          onClicked={() => revertResolution()}
                        >
                          <label label="Volver a la anterior" />
                        </button>
                      </box>
                    </box>
                    <box visible={brightnessPct((b) => b !== null)}>
                      <SettingSlider
                        title={tx("Brillo de pantalla")}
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
                          title={tx("Luz nocturna")}
                          desc={tx("Colores cálidos para descansar la vista")}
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
                    label={tx("Teclado y ratón")}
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
                        label={tx("Distribución de teclado")}
                      />
                      <KeyboardPicker />
                    </box>

                    <SettingSlider
                      title={tx("Sensibilidad del ratón")}
                      desc={tx("Aceleración del puntero (-1.00 lento · 0.00 neutro · +1.00 rápido)")}
                      valueLabel={userSettings((s) => s.mouseSens.toFixed(2))}
                      min={-1}
                      max={1}
                      value={userSettings((s) => s.mouseSens)}
                      onChange={(v) => setMouseSens(v)}
                    />

                    <SettingToggle
                      title={tx("Scroll natural en touchpad")}
                      desc={tx("Invierte la dirección de desplazamiento en portátiles y Surface")}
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
                  title={tx("Audio y mezclador")}
                  subtitle={tx("Volumen, dispositivos y ecualizador")}
                  actionLabel={tx("Actualizar")}
                  onAction={() => void refreshAudioDetail()}
                />

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label={tx("Aplicaciones activas")}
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
                                      ? tx("Silenciado")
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
                                        ? tx("Activar")
                                        : tx("Silenciar")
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
                        label={tx("No hay aplicaciones reproduciendo sonido ahora mismo.")}
                      />
                    </box>
                  </box>
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label={tx("Ecualizador y protección")}
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <SettingToggle
                      title="MAC EQ"
                      desc={tx("Siete bandas, corte de subgraves y límite para que nunca sature")}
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
                        label={tx("Perfil de sonido")}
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
                    label={tx("Salida principal")}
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
                          label={tx("Volumen maestro")}
                        />
                        <box $type="end" spacing={8}>
                          <label
                            cssClasses={["set-val-pill"]}
                            label={volState((v) =>
                              v.muted ? tx("Silenciado") : `${v.vol}%`,
                            )}
                          />
                          <button
                            cssClasses={["set-btn"]}
                            onClicked={() => toggleMuteLive()}
                          >
                            <label
                              label={volState((v) =>
                                v.muted ? tx("Activar") : tx("Silenciar"),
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
                                label={sink.active ? tx("Activo") : ""}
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
                    label={tx("Entrada (Micrófono)")}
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
                          label={tx("Ganancia")}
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
                                m ? tx("Activar") : tx("Silenciar"),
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
                                label={src.active ? tx("Activo") : ""}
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
                      label={tx("Red")}
                    />
                    <label
                      cssClasses={["set-page-sub"]}
                      xalign={0}
                      label={tx("Conexión Wi-Fi, dirección IP y perfiles guardados")}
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
                      <label label={tx("Escanear")} />
                    </button>
                    <button
                      cssClasses={wifiEnabled((on) =>
                        on ? ["set-btn", "primary"] : ["set-btn"],
                      )}
                      onClicked={() => void toggleWifiPower()}
                    >
                      <label
                        label={wifiEnabled((on) =>
                          on ? tx("Wi-Fi activo") : tx("Wi-Fi apagado"),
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
                      label={tx("Interfaz activa")}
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
                      label={wifiPassSsid((s) => tx("Contraseña para {0}", s ?? ""))}
                    />
                    <box spacing={6}>
                      <entry
                        hexpand
                        visibility={false}
                        cssClasses={["set-entry"]}
                        placeholderText={tx("Introduce la clave...")}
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
                        <label label={tx("Conectar")} />
                      </button>
                      <button
                        cssClasses={["set-btn"]}
                        onClicked={() => setWifiPassSsid(null)}
                      >
                        <label label={tx("Cancelar")} />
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
                    label={tx("Redes cercanas")}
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
                                    ? tx("Conectando...")
                                    : net.inUse
                                      ? tx("Conectado · {0}%", net.signal)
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
                    label={tx("Redes guardadas")}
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
                              <label label={tx("Olvidar")} />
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
                      label={tx("Empareja, conecta o elimina dispositivos cercanos")}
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
                          s ? tx("Buscando...") : tx("Escanear"),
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
                        label={btEnabled((on) => (on ? tx("Activo") : tx("Apagado")))}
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
                                    ? tx("Conectando...")
                                    : dev.connected
                                      ? tx("Conectado")
                                      : tx("Disponible"),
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
                            <label label={tx("Olvidar")} />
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
                          ? tx("Sin dispositivos emparejados. Pulsa Escanear.")
                          : tx("Bluetooth apagado."),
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
                  title={tx("Sistema y energía")}
                  subtitle={tx("Sesión, energía y datos del equipo")}
                />

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label={tx("Sesión y apagado")}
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
                              label={tx("Bloquear")}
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
                              label={tx("Suspender")}
                            />
                            <label
                              cssClasses={["set-power-sub"]}
                              label={tx("Modo reposo")}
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
                              label={tx("Reiniciar")}
                            />
                            <label
                              cssClasses={["set-power-sub"]}
                              label={tx("Con confirmación")}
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
                              label={tx("Apagar")}
                            />
                            <label
                              cssClasses={["set-power-sub"]}
                              label={tx("Con confirmación")}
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
                              ? tx("¿Reiniciar el equipo ahora?")
                              : p === "poweroff"
                                ? tx("¿Apagar el equipo ahora?")
                                : tx("¿Cerrar la sesión actual de Hyprland?"),
                          )}
                        />
                        <box $type="end" spacing={8}>
                          <button
                            cssClasses={["set-btn"]}
                            onClicked={() => setPendingPower(null)}
                          >
                            <label label={tx("Cancelar")} />
                          </button>
                          <button
                            cssClasses={["set-btn", "danger-solid"]}
                            onClicked={() => {
                              const p = pendingPower.get()
                              if (p) runPowerAction(p)
                            }}
                          >
                            <label label={tx("Confirmar")} />
                          </button>
                        </box>
                      </centerbox>

                      <centerbox>
                        <label
                          $type="start"
                          cssClasses={["set-row-desc"]}
                          label={tx("Cerrar la sesión de Hyprland y volver al gestor de inicio")}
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
                          <label label={tx("Cerrar sesión")} />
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
                    title={tx("No molestar")}
                    desc={tx("Silencia las notificaciones emergentes")}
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
                      label={tx("Perfil de energía")}
                    />
                    <box cssClasses={["set-segmented"]} homogeneous>
                      {[
                        { id: "power-saver", lbl: tx("Ahorro") },
                        { id: "balanced", lbl: tx("Equilibrado") },
                        { id: "performance", lbl: tx("Rendimiento") },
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
                  <IdleRow title={tx("Apagar la pantalla")} key_="idleOffMin" />
                  <IdleRow title={tx("Bloquear la sesión")} key_="idleLockMin" />
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                  <label
                    cssClasses={["set-sub-lbl"]}
                    xalign={0}
                    label={tx("Información del equipo")}
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-group"]}
                  >
                    <InfoRow label={tx("Sistema")} value={aboutInfo((a) => a.os)} />
                    <InfoRow
                      label={tx("Kernel")}
                      value={aboutInfo((a) => a.kernel)}
                    />
                    <InfoRow
                      label={tx("Compositor")}
                      value={aboutInfo((a) => a.hypr)}
                    />
                    <InfoRow label="CPU" value={aboutInfo((a) => a.cpu)} />
                    <InfoRow label="GPU" value={aboutInfo((a) => a.gpu)} />
                    <InfoRow label={tx("Memoria")} value={aboutInfo((a) => a.ram)} />
                    <InfoRow
                      label={tx("Tiempo activo")}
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
                        label={tx("Actualizar MacDots")}
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label={tx("Descarga los últimos cambios y recarga únicamente los módulos modificados")}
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
                      <label label={tx("Actualizar")} />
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
                  title={tx("Diagnóstico del sistema")}
                  subtitle={tx("Estado de los servicios y del escritorio")}
                  actionLabel={tx("Analizar")}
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
                        label={tx("Administrador de tareas")}
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label={tx("CPU por núcleo, RAM/Swap, búsqueda de procesos y señales POSIX en tiempo real")}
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
                      <label label={tx("Abrir monitor")} />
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
                        label={tx("Acciones rápidas de mantenimiento")}
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label={diagUpdatedAt((t) =>
                          t
                            ? tx("Último análisis a las {0}", t)
                            : tx("Comprueba Hyprland, audio, enlaces y shell-core"),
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
                        <label label={tx("Recargar Hyprland")} />
                      </button>
                      <button
                        cssClasses={["set-btn"]}
                        onClicked={() => {
                          closeSettingsModal()
                          openUpdaterModal(false)
                        }}
                      >
                        <label label={tx("Actualizador")} />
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
                        ? tx("Ejecutando comprobaciones...")
                        : tx("Resultado de comprobaciones"),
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

              <CommunityPage
                visible={createComputed(
                  [settingsVisible, activeTab],
                  (vis, tab) => vis && tab === "comunidad",
                )}
                onLeave={closeSettingsModal}
              />

              {/* ── 9. ACERCA DE MACDOTS ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={16}
                visible={activeTab((t) => t === "acerca")}
              >
                <PageHeader
                  title={tx("Acerca de MacDots")}
                  subtitle={tx("Arch / CachyOS con Hyprland")}
                />

                <ProjectCard />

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
                    subtitle={tx("macdots · Arch / CachyOS + Hyprland")}
                  />
                </box>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <InfoRow label={tx("Proyecto")} value="MacDots" />
                  <InfoRow label={tx("Autor")} value="macorredor270" />
                  <InfoRow
                    label={tx("Repositorio")}
                    value="github.com/macorredor270/MacDots"
                  />
                  <InfoRow
                    label={tx("Versión local")}
                    value={updateStatus((u) =>
                      u.localSha ? tx("main · {0}", u.localSha) : "main",
                    )}
                  />
                  <InfoRow
                    label={tx("Arquitectura")}
                    value="AGS v3 + GTK4 + TypeScript · Rust workspace"
                  />
                </box>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <InfoRow label={tx("Sistema")} value={aboutInfo((a) => a.os)} />
                  <InfoRow label={tx("Kernel")} value={aboutInfo((a) => a.kernel)} />
                  <InfoRow
                    label={tx("Compositor")}
                    value={aboutInfo((a) => a.hypr)}
                  />
                  <InfoRow label="CPU" value={aboutInfo((a) => a.cpu)} />
                  <InfoRow label="GPU" value={aboutInfo((a) => a.gpu)} />
                  <InfoRow label={tx("Memoria")} value={aboutInfo((a) => a.ram)} />
                  <InfoRow
                    label={tx("Tiempo activo")}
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
                    <label label={tx("Abrir GitHub")} />
                  </button>
                  <button
                    cssClasses={["set-btn", "primary"]}
                    onClicked={() => {
                      closeSettingsModal()
                      openUpdaterModal(false)
                    }}
                  >
                    <label label={tx("Abrir actualizador")} />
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
