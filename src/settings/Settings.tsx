import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { Accessor, For, createComputed, createState } from "ags"
import { execAsync } from "ags/process"
import Pango from "gi://Pango"
import {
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
  aboutInfo,
  applyPowerProfile,
  audioApps,
  audioSinks,
  audioSources,
  brightnessPct,
  btScanning,
  forgetBtDevice,
  forgetSavedWifi,
  launchUpdaterInTerminal,
  micMuted,
  micVol,
  monitorsList,
  netSummary,
  powerProfile,
  refreshAboutInfo,
  refreshAudioDetail,
  refreshBrightness,
  refreshMonitors,
  refreshNetSummary,
  refreshPowerProfile,
  resetHyprlandDefaults,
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
  toggleMicMute,
  userSettings,
} from "../services/settings"
import { openFondosModal } from "../fondos/Fondos"
import { openLockScreen } from "../lockscreen/LockScreen"

type SettingsTab =
  | "escritorio"
  | "barra"
  | "pantallas"
  | "audio"
  | "red"
  | "bluetooth"
  | "sistema"

type PowerConfirm = "reboot" | "poweroff" | "logout" | null

const TABS: { id: SettingsTab; label: string }[] = [
  { id: "escritorio", label: "Escritorio y Hyprland" },
  { id: "barra", label: "Barra e interfaz" },
  { id: "pantallas", label: "Pantallas y entrada" },
  { id: "audio", label: "Audio y mezclador" },
  { id: "red", label: "Red" },
  { id: "bluetooth", label: "Bluetooth" },
  { id: "sistema", label: "Sistema y energía" },
]

export const [settingsVisible, setSettingsVisible] = createState(false)
const [activeTab, setActiveTab] = createState<SettingsTab>("escritorio")
const [pendingPower, setPendingPower] = createState<PowerConfirm>(null)
const [wifiPassInput, setWifiPassInput] = createState("")
let settingsWin: Astal.Window | null = null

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
  } else if (tab === "red") {
    void refreshNetSummary()
    void refreshWifi(false)
  } else if (tab === "bluetooth") {
    void refreshBluetooth()
  } else if (tab === "sistema") {
    void syncLiveSettings()
    void refreshPowerProfile()
    void refreshAboutInfo()
  }
}

export function openSettingsModal(tab?: SettingsTab) {
  if (tab) setActiveTab(tab)
  setPendingPower(null)
  setWifiPassInput("")
  setSettingsVisible(true)
  refreshTabData(activeTab.get())
}

export function closeSettingsModal() {
  setPendingPower(null)
  setWifiPassSsid(null)
  setWifiPassInput("")
  setSettingsVisible(false)
}

export function toggleSettingsModal(tab?: SettingsTab) {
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
    execAsync(["hyprctl", "dispatch", "exit"]).catch(() => {})
  }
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
            return false
          })
        }}
      />
    </centerbox>
  )
}

function SettingSlider(props: {
  title: string
  valueLabel: Accessor<string>
  min: number
  max: number
  value: Accessor<number>
  onChange: (val: number) => void
}) {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-row"]} spacing={6}>
      <centerbox>
        <label $type="start" cssClasses={["set-row-title"]} label={props.title} />
        <label $type="end" cssClasses={["set-mono-val"]} label={props.valueLabel} />
      </centerbox>
      <slider
        cssClasses={["vol-slider"]}
        min={props.min}
        max={props.max}
        value={props.value}
        onChangeValue={({ value }: { value: number }) => props.onChange(value)}
      />
    </box>
  )
}

function InfoRow(props: { label: string; value: Accessor<string> }) {
  return (
    <centerbox cssClasses={["set-info-row"]}>
      <label $type="start" cssClasses={["set-info-lbl"]} label={props.label} />
      <label
        $type="end"
        cssClasses={["set-info-val"]}
        ellipsize={Pango.EllipsizeMode.END}
        maxWidthChars={44}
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
          widthRequest={920}
          heightRequest={600}
          overflow={Gtk.Overflow.HIDDEN}
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
        >
          {/* Sidebar izquierda */}
          <box
            orientation={Gtk.Orientation.VERTICAL}
            cssClasses={["settings-sidebar"]}
            widthRequest={216}
            spacing={3}
          >
            <label
              cssClasses={["settings-section-lbl"]}
              xalign={0}
              label="Ajustes"
            />

            {TABS.map((t) => (
              <button
                cssClasses={activeTab((cur) =>
                  cur === t.id ? ["set-nav-btn", "active"] : ["set-nav-btn"],
                )}
                onClicked={() => {
                  setActiveTab(t.id)
                  setPendingPower(null)
                  refreshTabData(t.id)
                }}
              >
                <label label={t.label} xalign={0} hexpand />
              </button>
            ))}

            <box vexpand />

            <box
              cssClasses={["set-sidebar-foot"]}
              orientation={Gtk.Orientation.VERTICAL}
              spacing={2}
            >
              <button
                cssClasses={["set-nav-btn"]}
                onClicked={() => {
                  closeSettingsModal()
                  openFondosModal()
                }}
              >
                <label label="Fondos de pantalla" xalign={0} hexpand />
              </button>
              <button
                cssClasses={["set-nav-btn"]}
                onClicked={() => {
                  closeSettingsModal()
                  openLockScreen()
                }}
              >
                <label label="Bloquear sesión" xalign={0} hexpand />
              </button>
            </box>
          </box>

          {/* Contenido derecho */}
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
              spacing={16}
              hexpand
            >
              {/* ── 1. ESCRITORIO Y HYPRLAND EN VIVO ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "escritorio")}
              >
                <centerbox cssClasses={["set-page-head"]}>
                  <label
                    $type="start"
                    cssClasses={["set-page-title-plain"]}
                    label="Escritorio y Hyprland"
                  />
                  <button
                    $type="end"
                    cssClasses={["set-btn"]}
                    onClicked={() => resetHyprlandDefaults()}
                  >
                    <label label="Restaurar valores" />
                  </button>
                </centerbox>

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Geometría de ventanas (en vivo)"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <SettingSlider
                    title="Separación entre ventanas (gaps_in)"
                    valueLabel={userSettings((s) => `${s.gapsIn} px`)}
                    min={0}
                    max={20}
                    value={userSettings((s) => s.gapsIn)}
                    onChange={(v) => setGapsIn(v)}
                  />
                  <SettingSlider
                    title="Margen exterior (gaps_out)"
                    valueLabel={userSettings((s) => `${s.gapsOut} px`)}
                    min={0}
                    max={28}
                    value={userSettings((s) => s.gapsOut)}
                    onChange={(v) => setGapsOut(v)}
                  />
                  <SettingSlider
                    title="Radio de esquinas (rounding)"
                    valueLabel={userSettings((s) => `${s.rounding} px`)}
                    min={0}
                    max={20}
                    value={userSettings((s) => s.rounding)}
                    onChange={(v) => setRounding(v)}
                  />
                  <SettingSlider
                    title="Grosor de borde (border_size)"
                    valueLabel={userSettings((s) => `${s.borderSize} px`)}
                    min={0}
                    max={4}
                    value={userSettings((s) => s.borderSize)}
                    onChange={(v) => setBorderSize(v)}
                  />
                </box>

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Cristal, desenfoque y rendimiento"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <SettingToggle
                    title="Desenfoque de cristal (Blur)"
                    desc="Blur por capa de Hyprland en ventanas y popovers"
                    active={userSettings((s) => s.blur)}
                    onToggle={(v) => setBlurEnabled(v)}
                  />
                  <SettingSlider
                    title="Intensidad del blur (size)"
                    valueLabel={userSettings((s) => `${s.blurSize}`)}
                    min={1}
                    max={16}
                    value={userSettings((s) => s.blurSize)}
                    onChange={(v) => setBlurSize(v)}
                  />
                  <SettingSlider
                    title="Pasadas del blur (passes)"
                    valueLabel={userSettings((s) => `${s.blurPasses}`)}
                    min={1}
                    max={5}
                    value={userSettings((s) => s.blurPasses)}
                    onChange={(v) => setBlurPasses(v)}
                  />
                  <SettingToggle
                    title="Animaciones de Hyprland"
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

              {/* ── 2. BARRA E INTERFAZ ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "barra")}
              >
                <label
                  cssClasses={["set-page-title"]}
                  xalign={0}
                  label="Barra e interfaz"
                />

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Módulos visibles en la barra"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <SettingToggle
                    title="Chip de música"
                    desc="Muestra la canción actual en la isla izquierda"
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
                    title="Temperatura"
                    desc="Temperatura del procesador en °C"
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
                    desc="Desactiva para mostrar formato 12h AM/PM"
                    active={userSettings((s) => s.clock24h)}
                    onToggle={(v) => setBarOption("clock24h", v)}
                  />
                </box>

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Accesibilidad y feedback"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <SettingToggle
                    title="Opacidad alta"
                    desc="Superficies más sólidas para máxima legibilidad"
                    active={userSettings((s) => s.highOpacity)}
                    onToggle={(v) => setHighOpacity(v)}
                  />
                  <SettingToggle
                    title="Movimiento reducido"
                    desc="Desactiva transiciones en toda la interfaz"
                    active={userSettings((s) => s.reducedMotion)}
                    onToggle={(v) => setReducedMotion(v)}
                  />
                  <SettingToggle
                    title="Indicador OSD flotante"
                    desc="Barra discreta al ajustar volumen, micro o brillo"
                    active={userSettings((s) => s.osdEnabled)}
                    onToggle={(v) => setOsdEnabled(v)}
                  />
                </box>
              </box>

              {/* ── 3. PANTALLAS Y ENTRADA ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "pantallas")}
              >
                <centerbox cssClasses={["set-page-head"]}>
                  <label
                    $type="start"
                    cssClasses={["set-page-title-plain"]}
                    label="Pantallas y entrada"
                  />
                  <button
                    $type="end"
                    cssClasses={["set-btn"]}
                    onClicked={() => void refreshMonitors()}
                  >
                    <label label="Actualizar" />
                  </button>
                </centerbox>

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Monitores activos (escala en vivo)"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <For each={monitorsList}>
                    {(mon) => (
                      <box
                        orientation={Gtk.Orientation.VERTICAL}
                        cssClasses={["set-row"]}
                        spacing={8}
                      >
                        <centerbox>
                          <label
                            $type="start"
                            cssClasses={["set-row-title"]}
                            label={mon.name}
                          />
                          <label
                            $type="end"
                            cssClasses={["set-mono-val"]}
                            label={`${mon.width}×${mon.height} @ ${mon.refreshRate} Hz · ${mon.scale}x`}
                          />
                        </centerbox>
                        <box spacing={6} homogeneous>
                          {[1, 1.25, 1.5, 2].map((sc) => (
                            <button
                              cssClasses={
                                Math.abs(mon.scale - sc) < 0.05
                                  ? ["set-btn", "primary"]
                                  : ["set-btn"]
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
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={8}
                    visible={brightnessPct((b) => b !== null)}
                  >
                    <centerbox>
                      <label
                        $type="start"
                        cssClasses={["set-row-title"]}
                        label="Brillo de pantalla"
                      />
                      <label
                        $type="end"
                        cssClasses={["set-mono-val"]}
                        label={brightnessPct((b) => `${b ?? 0}%`)}
                      />
                    </centerbox>
                    <slider
                      cssClasses={["vol-slider"]}
                      min={5}
                      max={100}
                      value={brightnessPct((b) => b ?? 50)}
                      onChangeValue={({ value }: { value: number }) =>
                        setBrightness(value)
                      }
                    />
                  </box>
                </box>

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Teclado y ratón"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={8}
                  >
                    <label
                      cssClasses={["set-row-title"]}
                      xalign={0}
                      label="Distribución de teclado"
                    />
                    <box spacing={6} homogeneous>
                      {[
                        { id: "es", lbl: "Español (ES)" },
                        { id: "us", lbl: "Inglés (US)" },
                        { id: "latam", lbl: "Latinoamérica" },
                      ].map((kb) => (
                        <button
                          cssClasses={userSettings((s) =>
                            s.kbLayout === kb.id
                              ? ["set-btn", "primary"]
                              : ["set-btn"],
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
                    valueLabel={userSettings((s) => s.mouseSens.toFixed(2))}
                    min={-1}
                    max={1}
                    value={userSettings((s) => s.mouseSens)}
                    onChange={(v) => setMouseSens(v)}
                  />

                  <SettingToggle
                    title="Scroll natural en touchpad"
                    desc="Invierte la dirección de desplazamiento en portátiles"
                    active={userSettings((s) => s.naturalScroll)}
                    onToggle={(v) => setNaturalScroll(v)}
                  />
                </box>
              </box>

              {/* ── 4. AUDIO Y MEZCLADOR POR APLICACIÓN ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "audio")}
              >
                <centerbox cssClasses={["set-page-head"]}>
                  <label
                    $type="start"
                    cssClasses={["set-page-title-plain"]}
                    label="Audio y mezclador"
                  />
                  <button
                    $type="end"
                    cssClasses={["set-btn"]}
                    onClicked={() => void refreshAudioDetail()}
                  >
                    <label label="Actualizar" />
                  </button>
                </centerbox>

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Mezclador por aplicación"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <For each={audioApps}>
                    {(stream) => (
                      <box
                        orientation={Gtk.Orientation.VERTICAL}
                        cssClasses={["set-row"]}
                        spacing={6}
                      >
                        <centerbox>
                          <label
                            $type="start"
                            cssClasses={["set-row-title"]}
                            ellipsize={Pango.EllipsizeMode.END}
                            maxWidthChars={34}
                            label={stream.name}
                          />
                          <box $type="end" spacing={8}>
                            <label
                              cssClasses={["set-mono-val"]}
                              label={stream.muted ? "Silenciado" : `${stream.vol}%`}
                            />
                            <button
                              cssClasses={["set-btn"]}
                              onClicked={() => toggleAppMute(stream.id)}
                            >
                              <label
                                label={stream.muted ? "Activar" : "Silenciar"}
                              />
                            </button>
                          </box>
                        </centerbox>
                        <slider
                          cssClasses={["vol-slider"]}
                          min={0}
                          max={150}
                          value={stream.vol}
                          onChangeValue={({ value }: { value: number }) =>
                            setAppVolume(stream.id, value)
                          }
                        />
                      </box>
                    )}
                  </For>
                  <box
                    cssClasses={["set-row"]}
                    visible={audioApps((l) => l.length === 0)}
                  >
                    <label
                      cssClasses={["set-empty"]}
                      xalign={0}
                      label="No hay aplicaciones reproduciendo audio en este momento."
                    />
                  </box>
                </box>

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Salida"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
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
                          cssClasses={["set-mono-val"]}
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
                      cssClasses={["vol-slider"]}
                      min={0}
                      max={100}
                      value={volState((v) => v.vol)}
                      onChangeValue={({ value }: { value: number }) =>
                        setVolumeLive(value)
                      }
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
                              maxWidthChars={48}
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

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Entrada (Micrófono)"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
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
                        <label cssClasses={["set-mono-val"]} label={micLabel} />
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
                      cssClasses={["vol-slider"]}
                      min={0}
                      max={100}
                      value={micVol}
                      onChangeValue={({ value }: { value: number }) =>
                        setMicVolume(value)
                      }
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
                              maxWidthChars={48}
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

              {/* ── 5. RED ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "red")}
              >
                <centerbox cssClasses={["set-page-head"]}>
                  <label
                    $type="start"
                    cssClasses={["set-page-title-plain"]}
                    label="Red"
                  />
                  <box $type="end" spacing={6}>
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

                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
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
                  cssClasses={["set-group"]}
                  visible={wifiEnabled}
                >
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={4}
                  >
                    <label
                      cssClasses={["set-row-desc"]}
                      xalign={0}
                      label="Redes cercanas"
                    />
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
                                net.inUse ? ["set-live-tag"] : ["set-mono-val"]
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

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                  visible={netSummary((n) => n.savedWifi.length > 0)}
                >
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={4}
                  >
                    <label
                      cssClasses={["set-row-desc"]}
                      xalign={0}
                      label="Redes guardadas"
                    />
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

              {/* ── 6. BLUETOOTH ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "bluetooth")}
              >
                <centerbox cssClasses={["set-page-head"]}>
                  <label
                    $type="start"
                    cssClasses={["set-page-title-plain"]}
                    label="Bluetooth"
                  />
                  <box $type="end" spacing={6}>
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

                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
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
                              forgetBtDevice(dev.mac, () =>
                                void refreshBluetooth(),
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
                spacing={12}
                visible={activeTab((t) => t === "sistema")}
              >
                <label
                  cssClasses={["set-page-title"]}
                  xalign={0}
                  label="Sistema y energía"
                />

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Sesión y apagado"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={10}
                  >
                    <box spacing={8} homogeneous>
                      <button
                        cssClasses={["set-power-tile"]}
                        onClicked={() => {
                          closeSettingsModal()
                          openLockScreen()
                        }}
                      >
                        <label label="Bloquear" />
                      </button>
                      <button
                        cssClasses={["set-power-tile"]}
                        onClicked={() => {
                          closeSettingsModal()
                          execAsync(["systemctl", "suspend"]).catch(() => {})
                        }}
                      >
                        <label label="Suspender" />
                      </button>
                      <button
                        cssClasses={pendingPower((p) =>
                          p === "reboot"
                            ? ["set-power-tile", "warn"]
                            : ["set-power-tile"],
                        )}
                        onClicked={() =>
                          setPendingPower(
                            pendingPower.get() === "reboot" ? null : "reboot",
                          )
                        }
                      >
                        <label label="Reiniciar" />
                      </button>
                      <button
                        cssClasses={pendingPower((p) =>
                          p === "poweroff"
                            ? ["set-power-tile", "danger"]
                            : ["set-power-tile"],
                        )}
                        onClicked={() =>
                          setPendingPower(
                            pendingPower.get() === "poweroff"
                              ? null
                              : "poweroff",
                          )
                        }
                      >
                        <label label="Apagar" />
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
                              : "¿Cerrar la sesión de Hyprland?",
                        )}
                      />
                      <box $type="end" spacing={6}>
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
                        label="Salir de la sesión actual de Hyprland"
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

                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <SettingToggle
                    title="No molestar"
                    desc="Silencia las notificaciones emergentes de Mako"
                    active={userSettings((s) => s.dnd)}
                    onToggle={(v) => setDndEnabled(v)}
                  />
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={8}
                    visible={powerProfile((p) => p !== null)}
                  >
                    <label
                      cssClasses={["set-row-title"]}
                      xalign={0}
                      label="Perfil de energía"
                    />
                    <box spacing={6} homogeneous>
                      {[
                        { id: "power-saver", lbl: "Ahorro" },
                        { id: "balanced", lbl: "Equilibrado" },
                        { id: "performance", lbl: "Rendimiento" },
                      ].map((pf) => (
                        <button
                          cssClasses={powerProfile((cur) =>
                            cur === pf.id
                              ? ["set-btn", "primary"]
                              : ["set-btn"],
                          )}
                          onClicked={() => applyPowerProfile(pf.id)}
                        >
                          <label label={pf.lbl} />
                        </button>
                      ))}
                    </box>
                  </box>
                </box>

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Equipo"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <InfoRow label="Sistema" value={aboutInfo((a) => a.os)} />
                  <InfoRow label="Kernel" value={aboutInfo((a) => a.kernel)} />
                  <InfoRow label="Compositor" value={aboutInfo((a) => a.hypr)} />
                  <InfoRow label="CPU" value={aboutInfo((a) => a.cpu)} />
                  <InfoRow label="GPU" value={aboutInfo((a) => a.gpu)} />
                  <InfoRow label="Memoria" value={aboutInfo((a) => a.ram)} />
                  <InfoRow label="Tiempo activo" value={aboutInfo((a) => a.uptime)} />
                </box>

                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <centerbox cssClasses={["set-row"]}>
                    <box
                      $type="start"
                      orientation={Gtk.Orientation.VERTICAL}
                      spacing={2}
                    >
                      <label
                        cssClasses={["set-row-title"]}
                        xalign={0}
                        label="Actualizar TypeTest"
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label="Trae cambios del repositorio y recarga solo lo modificado"
                      />
                    </box>
                    <button
                      $type="end"
                      cssClasses={["set-btn", "primary"]}
                      valign={Gtk.Align.CENTER}
                      onClicked={() => {
                        closeSettingsModal()
                        launchUpdaterInTerminal()
                      }}
                    >
                      <label label="Actualizar" />
                    </button>
                  </centerbox>
                </box>
              </box>
            </box>
          </Gtk.ScrolledWindow>
        </box>
      </Gtk.Overlay>
    </window>
  )
}
