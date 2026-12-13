import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { Accessor, For, createState } from "ags"
import { execAsync } from "ags/process"
import Pango from "gi://Pango"
import {
  setVolumeLive,
  toggleMuteLive,
  volState,
} from "../services/state"
import {
  btDevices,
  btEnabled,
  handleWifiClick,
  refreshBluetooth,
  refreshWifi,
  toggleBtDevice,
  toggleBtPower,
  toggleWifiPower,
  wifiEnabled,
  wifiNetworks,
} from "../services/network"
import {
  aboutInfo,
  applyPowerProfile,
  audioSinks,
  audioSources,
  brightnessPct,
  btScanning,
  forgetBtDevice,
  forgetSavedWifi,
  launchUpdaterInTerminal,
  micMuted,
  micVol,
  netSummary,
  powerProfile,
  refreshAboutInfo,
  refreshAudioDetail,
  refreshBrightness,
  refreshNetSummary,
  refreshPowerProfile,
  selectAudioSink,
  selectAudioSource,
  setBlurEnabled,
  setBrightness,
  setDndEnabled,
  setGameMode,
  setHighOpacity,
  setMicVolume,
  setOsdEnabled,
  setReducedMotion,
  startBtScan,
  toggleMicMute,
  userSettings,
} from "../services/settings"
import { openFondosModal } from "../fondos/Fondos"
import { openLockScreen } from "../lockscreen/LockScreen"

type SettingsTab =
  | "apariencia"
  | "sistema"
  | "audio"
  | "red"
  | "bluetooth"
  | "acerca"

type PowerConfirm = "reboot" | "poweroff" | "logout" | null

const TABS: { id: SettingsTab; label: string; icon: string }[] = [
  { id: "apariencia", label: "Apariencia", icon: "\uf1fc" },
  { id: "sistema", label: "Sistema", icon: "\uf0e7" },
  { id: "audio", label: "Audio", icon: "\uf028" },
  { id: "red", label: "Red", icon: "\uf1eb" },
  { id: "bluetooth", label: "Bluetooth", icon: "\uf293" },
  { id: "acerca", label: "Equipo", icon: "\uf109" },
]

export const [settingsVisible, setSettingsVisible] = createState(false)
const [activeTab, setActiveTab] = createState<SettingsTab>("apariencia")
const [pendingPower, setPendingPower] = createState<PowerConfirm>(null)
let settingsWin: Astal.Window | null = null

export function setSettingsMonitor(monitor: Gdk.Monitor) {
  if (settingsWin) settingsWin.gdkmonitor = monitor
}

function refreshTabData(tab: SettingsTab) {
  if (tab === "sistema") {
    void refreshBrightness()
    void refreshPowerProfile()
  } else if (tab === "audio") {
    void refreshAudioDetail()
  } else if (tab === "red") {
    void refreshNetSummary()
    void refreshWifi(false)
  } else if (tab === "bluetooth") {
    void refreshBluetooth()
  } else if (tab === "acerca") {
    void refreshAboutInfo()
  }
}

export function openSettingsModal(tab?: SettingsTab) {
  if (tab) setActiveTab(tab)
  setPendingPower(null)
  setSettingsVisible(true)
  refreshTabData(activeTab.get())
}

export function closeSettingsModal() {
  setPendingPower(null)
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

function SwitchRow(props: {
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
      <button
        $type="end"
        valign={Gtk.Align.CENTER}
        cssClasses={props.active((on) =>
          on ? ["set-switch", "on"] : ["set-switch"],
        )}
        onClicked={() => props.onToggle(!props.active.get())}
      >
        <box cssClasses={["set-switch-knob"]} />
      </button>
    </centerbox>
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
        maxWidthChars={36}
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
          widthRequest={760}
          heightRequest={496}
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
        >
          {/* Sidebar izquierda */}
          <box
            orientation={Gtk.Orientation.VERTICAL}
            cssClasses={["settings-sidebar"]}
            widthRequest={188}
            spacing={2}
          >
            <label
              cssClasses={["settings-brand-title"]}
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
                <box spacing={9}>
                  <label cssClasses={["nf", "set-nav-icon"]} label={t.icon} />
                  <label label={t.label} xalign={0} hexpand />
                </box>
              </button>
            ))}

            <box vexpand />

            <button
              cssClasses={["set-nav-btn"]}
              onClicked={() => {
                closeSettingsModal()
                openFondosModal()
              }}
            >
              <box spacing={9}>
                <label cssClasses={["nf", "set-nav-icon"]} label={"\uf03e"} />
                <label label="Fondos" xalign={0} hexpand />
              </box>
            </button>

            {/* Barra de sesión y energía en el pie */}
            <box
              orientation={Gtk.Orientation.VERTICAL}
              cssClasses={["set-power-dock"]}
              spacing={6}
            >
              <box
                spacing={6}
                visible={pendingPower((p) => p !== null)}
                cssClasses={["set-confirm-bar"]}
              >
                <button
                  hexpand
                  cssClasses={["set-confirm-yes"]}
                  onClicked={() => {
                    const p = pendingPower.get()
                    if (p) runPowerAction(p)
                  }}
                >
                  <label
                    label={pendingPower((p) =>
                      p === "reboot"
                        ? "Reiniciar"
                        : p === "poweroff"
                          ? "Apagar"
                          : "Salir",
                    )}
                  />
                </button>
                <button
                  cssClasses={["set-confirm-no"]}
                  onClicked={() => setPendingPower(null)}
                >
                  <label cssClasses={["nf"]} label={"\uf00d"} />
                </button>
              </box>

              <box spacing={4} homogeneous>
                <button
                  cssClasses={["set-power-btn"]}
                  tooltipText="Bloquear pantalla"
                  onClicked={() => {
                    closeSettingsModal()
                    openLockScreen()
                  }}
                >
                  <label cssClasses={["nf"]} label={"\uf023"} />
                </button>
                <button
                  cssClasses={["set-power-btn"]}
                  tooltipText="Suspender"
                  onClicked={() => {
                    closeSettingsModal()
                    execAsync(["systemctl", "suspend"]).catch(() => {})
                  }}
                >
                  <label cssClasses={["nf"]} label={"\uf186"} />
                </button>
                <button
                  cssClasses={pendingPower((p) =>
                    p === "reboot"
                      ? ["set-power-btn", "warn"]
                      : ["set-power-btn"],
                  )}
                  tooltipText="Reiniciar"
                  onClicked={() =>
                    setPendingPower(
                      pendingPower.get() === "reboot" ? null : "reboot",
                    )
                  }
                >
                  <label cssClasses={["nf"]} label={"\uf021"} />
                </button>
                <button
                  cssClasses={pendingPower((p) =>
                    p === "poweroff"
                      ? ["set-power-btn", "danger"]
                      : ["set-power-btn"],
                  )}
                  tooltipText="Apagar"
                  onClicked={() =>
                    setPendingPower(
                      pendingPower.get() === "poweroff" ? null : "poweroff",
                    )
                  }
                >
                  <label cssClasses={["nf"]} label={"\uf011"} />
                </button>
              </box>
            </box>
          </box>

          {/* Contenido derecho */}
          <Gtk.ScrolledWindow
            hscrollbarPolicy={Gtk.PolicyType.NEVER}
            hexpand
            vexpand
          >
            <box
              orientation={Gtk.Orientation.VERTICAL}
              cssClasses={["settings-body"]}
              spacing={16}
              hexpand
            >
              {/* ── 1. APARIENCIA ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "apariencia")}
              >
                <label
                  cssClasses={["set-page-title"]}
                  xalign={0}
                  label="Apariencia"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <SwitchRow
                    title="Desenfoque de cristal"
                    desc="Blur por capa en barra, popovers y ventanas"
                    active={userSettings((s) => s.blur)}
                    onToggle={(v) => setBlurEnabled(v)}
                  />
                  <SwitchRow
                    title="Opacidad alta"
                    desc="Superficies más sólidas para fondos claros"
                    active={userSettings((s) => s.highOpacity)}
                    onToggle={(v) => setHighOpacity(v)}
                  />
                  <SwitchRow
                    title="Movimiento reducido"
                    desc="Desactiva transiciones en toda la shell"
                    active={userSettings((s) => s.reducedMotion)}
                    onToggle={(v) => setReducedMotion(v)}
                  />
                  <SwitchRow
                    title="OSD flotante"
                    desc="Indicador al ajustar volumen, micro o brillo"
                    active={userSettings((s) => s.osdEnabled)}
                    onToggle={(v) => setOsdEnabled(v)}
                  />
                </box>
              </box>

              {/* ── 2. SISTEMA Y ENERGÍA ── */}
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
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <SwitchRow
                    title="Game Mode"
                    desc="Desactiva blur, sombras y animaciones en Hyprland"
                    active={userSettings((s) => s.gameMode)}
                    onToggle={(v) => setGameMode(v)}
                  />
                  <SwitchRow
                    title="No molestar"
                    desc="Silencia las notificaciones de Mako"
                    active={userSettings((s) => s.dnd)}
                    onToggle={(v) => setDndEnabled(v)}
                  />
                </box>

                {/* Brillo (solo en equipos con backlight) */}
                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                  visible={brightnessPct((b) => b !== null)}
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
                        label="Brillo"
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

                {/* Perfil de energía (solo en portátiles) */}
                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                  visible={powerProfile((p) => p !== null)}
                >
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={8}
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
                              ? ["set-seg-btn", "active"]
                              : ["set-seg-btn"],
                          )}
                          onClicked={() => applyPowerProfile(pf.id)}
                        >
                          <label label={pf.lbl} />
                        </button>
                      ))}
                    </box>
                  </box>
                </box>

                {/* Acciones de sesión */}
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={10}
                  >
                    <label
                      cssClasses={["set-row-title"]}
                      xalign={0}
                      label="Sesión y apagado"
                    />
                    <box spacing={6} homogeneous>
                      <button
                        cssClasses={["set-action-btn"]}
                        onClicked={() => {
                          closeSettingsModal()
                          openLockScreen()
                        }}
                      >
                        <label label="Bloquear" />
                      </button>
                      <button
                        cssClasses={["set-action-btn"]}
                        onClicked={() => {
                          closeSettingsModal()
                          execAsync(["systemctl", "suspend"]).catch(() => {})
                        }}
                      >
                        <label label="Suspender" />
                      </button>
                      <button
                        cssClasses={pendingPower((p) =>
                          p === "logout"
                            ? ["set-action-btn", "warn"]
                            : ["set-action-btn"],
                        )}
                        onClicked={() =>
                          setPendingPower(
                            pendingPower.get() === "logout" ? null : "logout",
                          )
                        }
                      >
                        <label label="Cerrar sesión" />
                      </button>
                      <button
                        cssClasses={pendingPower((p) =>
                          p === "reboot"
                            ? ["set-action-btn", "warn"]
                            : ["set-action-btn"],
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
                            ? ["set-action-btn", "danger"]
                            : ["set-action-btn"],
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
                  </box>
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
                        label="Actualizar escritorio"
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label="Aplica cambios del repositorio con ./actualizar.sh"
                      />
                    </box>
                    <button
                      $type="end"
                      cssClasses={["set-primary-btn"]}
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

              {/* ── 3. AUDIO ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "audio")}
              >
                <label
                  cssClasses={["set-page-title"]}
                  xalign={0}
                  label="Audio"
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
                        label="Salida"
                      />
                      <box $type="end" spacing={8}>
                        <label
                          cssClasses={["set-mono-val"]}
                          label={volState((v) =>
                            v.muted ? "Silenciado" : `${v.vol}%`,
                          )}
                        />
                        <button
                          cssClasses={["set-action-btn"]}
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
                              ? ["set-device-btn", "active"]
                              : ["set-device-btn"]
                          }
                          onClicked={() => selectAudioSink(sink.name)}
                        >
                          <centerbox>
                            <label
                              $type="start"
                              ellipsize={Pango.EllipsizeMode.END}
                              maxWidthChars={42}
                              label={sink.desc}
                            />
                            <label
                              $type="end"
                              cssClasses={
                                sink.active
                                  ? ["set-live-tag"]
                                  : ["set-mono-val"]
                              }
                              label={sink.active ? "● Activo" : ""}
                            />
                          </centerbox>
                        </button>
                      )}
                    </For>
                  </box>
                </box>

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
                        label="Micrófono"
                      />
                      <box $type="end" spacing={8}>
                        <label
                          cssClasses={["set-mono-val"]}
                          label={micMuted((m) =>
                            m ? "Silenciado" : `${micVol.get()}%`,
                          )}
                        />
                        <button
                          cssClasses={["set-action-btn"]}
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
                              ? ["set-device-btn", "active"]
                              : ["set-device-btn"]
                          }
                          onClicked={() => selectAudioSource(src.name)}
                        >
                          <centerbox>
                            <label
                              $type="start"
                              ellipsize={Pango.EllipsizeMode.END}
                              maxWidthChars={42}
                              label={src.desc}
                            />
                            <label
                              $type="end"
                              cssClasses={
                                src.active
                                  ? ["set-live-tag"]
                                  : ["set-mono-val"]
                              }
                              label={src.active ? "● Activo" : ""}
                            />
                          </centerbox>
                        </button>
                      )}
                    </For>
                  </box>
                </box>
              </box>

              {/* ── 4. RED ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "red")}
              >
                <centerbox>
                  <label
                    $type="start"
                    cssClasses={["set-page-title"]}
                    label="Red"
                  />
                  <box $type="end" spacing={6}>
                    <button
                      cssClasses={["set-action-btn"]}
                      onClicked={() => {
                        void refreshNetSummary()
                        void refreshWifi(true)
                      }}
                    >
                      <label label="Escanear" />
                    </button>
                    <button
                      cssClasses={wifiEnabled((on) =>
                        on ? ["set-primary-btn"] : ["set-action-btn"],
                      )}
                      onClicked={() => void toggleWifiPower()}
                    >
                      <label
                        label={wifiEnabled((on) => (on ? "Wi-Fi on" : "Wi-Fi off"))}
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
                              ? ["set-device-btn", "active"]
                              : ["set-device-btn"]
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
                              label={
                                net.inUse
                                  ? `● ${net.signal}%`
                                  : `${net.signal}%`
                              }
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
                            cssClasses={["dir-del-btn"]}
                            tooltipText="Olvidar red"
                            onClicked={() => forgetSavedWifi(name)}
                          >
                            <label cssClasses={["nf"]} label={"\uf00d"} />
                          </button>
                        </centerbox>
                      )}
                    </For>
                  </box>
                </box>
              </box>

              {/* ── 5. BLUETOOTH ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "bluetooth")}
              >
                <centerbox>
                  <label
                    $type="start"
                    cssClasses={["set-page-title"]}
                    label="Bluetooth"
                  />
                  <box $type="end" spacing={6}>
                    <button
                      cssClasses={["set-action-btn"]}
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
                        on ? ["set-primary-btn"] : ["set-action-btn"],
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
                  visible={btEnabled}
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
                                ? ["set-device-btn", "active"]
                                : ["set-device-btn"]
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
                                label={
                                  dev.connected ? "● Conectado" : "Disponible"
                                }
                              />
                            </centerbox>
                          </button>
                          <button
                            $type="end"
                            cssClasses={["dir-del-btn"]}
                            tooltipText="Olvidar dispositivo"
                            onClicked={() =>
                              forgetBtDevice(dev.mac, () =>
                                void refreshBluetooth(),
                              )
                            }
                          >
                            <label cssClasses={["nf"]} label={"\uf00d"} />
                          </button>
                        </centerbox>
                      )}
                    </For>
                  </box>
                </box>
              </box>

              {/* ── 6. EQUIPO ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "acerca")}
              >
                <label
                  cssClasses={["set-page-title"]}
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
              </box>
            </box>
          </Gtk.ScrolledWindow>
        </box>
      </Gtk.Overlay>
    </window>
  )
}
