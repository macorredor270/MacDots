import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { Accessor, For, createState } from "ags"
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

type SettingsTab =
  | "apariencia"
  | "modos"
  | "audio"
  | "red"
  | "bluetooth"
  | "acerca"

const TABS: { id: SettingsTab; label: string; icon: string }[] = [
  { id: "apariencia", label: "Apariencia", icon: "\uf1fc" },
  { id: "modos", label: "Modos y sistema", icon: "\uf0e7" },
  { id: "audio", label: "Audio", icon: "\uf028" },
  { id: "red", label: "Red", icon: "\uf1eb" },
  { id: "bluetooth", label: "Bluetooth", icon: "\uf293" },
  { id: "acerca", label: "Acerca de", icon: "\uf05a" },
]

export const [settingsVisible, setSettingsVisible] = createState(false)
const [activeTab, setActiveTab] = createState<SettingsTab>("apariencia")
let settingsWin: Astal.Window | null = null

export function setSettingsMonitor(monitor: Gdk.Monitor) {
  if (settingsWin) settingsWin.gdkmonitor = monitor
}

function refreshTabData(tab: SettingsTab) {
  if (tab === "modos") {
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
  setSettingsVisible(true)
  refreshTabData(activeTab.get())
}

export function closeSettingsModal() {
  setSettingsVisible(false)
}

export function toggleSettingsModal(tab?: SettingsTab) {
  if (settingsVisible.get() && (!tab || activeTab.get() === tab)) {
    closeSettingsModal()
  } else {
    openSettingsModal(tab)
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
        maxWidthChars={38}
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
          if (keyval === Gdk.KEY_Escape) closeSettingsModal()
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
          widthRequest={800}
          heightRequest={520}
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
        >
          {/* Sidebar izquierda */}
          <box
            orientation={Gtk.Orientation.VERTICAL}
            cssClasses={["settings-sidebar"]}
            widthRequest={196}
            spacing={4}
          >
            <box cssClasses={["settings-brand"]} spacing={8}>
              <label cssClasses={["settings-brand-title"]} label="Ajustes" />
              <label cssClasses={["settings-brand-tag"]} label="TypeTest" />
            </box>

            {TABS.map((t) => (
              <button
                cssClasses={activeTab((cur) =>
                  cur === t.id ? ["set-nav-btn", "active"] : ["set-nav-btn"],
                )}
                onClicked={() => {
                  setActiveTab(t.id)
                  refreshTabData(t.id)
                }}
              >
                <box spacing={10}>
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
              <box spacing={10}>
                <label cssClasses={["nf", "set-nav-icon"]} label={"\uf03e"} />
                <label label="Fondos de pantalla" xalign={0} hexpand />
              </box>
            </button>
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
              spacing={14}
              hexpand
            >
              {/* ── 1. APARIENCIA ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={10}
                visible={activeTab((t) => t === "apariencia")}
              >
                <label
                  cssClasses={["set-page-title"]}
                  xalign={0}
                  label="Apariencia"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <SwitchRow
                    title="Desenfoque de cristal (Blur)"
                    desc="Blur real por capa de Hyprland en barra, popovers y modales"
                    active={userSettings((s) => s.blur)}
                    onToggle={(v) => setBlurEnabled(v)}
                  />
                  <SwitchRow
                    title="Opacidad alta"
                    desc="Superficies casi opacas para máxima legibilidad sobre fondos claros"
                    active={userSettings((s) => s.highOpacity)}
                    onToggle={(v) => setHighOpacity(v)}
                  />
                  <SwitchRow
                    title="Movimiento reducido"
                    desc="Desactiva transiciones y desplazamientos en toda la interfaz"
                    active={userSettings((s) => s.reducedMotion)}
                    onToggle={(v) => setReducedMotion(v)}
                  />
                  <SwitchRow
                    title="OSD flotante"
                    desc="Muestra indicador discreto al cambiar volumen, micro o brillo"
                    active={userSettings((s) => s.osdEnabled)}
                    onToggle={(v) => setOsdEnabled(v)}
                  />
                </box>
              </box>

              {/* ── 2. MODOS Y SISTEMA ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={10}
                visible={activeTab((t) => t === "modos")}
              >
                <label
                  cssClasses={["set-page-title"]}
                  xalign={0}
                  label="Modos y sistema"
                />
                <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
                  <SwitchRow
                    title="Game Mode"
                    desc="Desactiva animaciones, blur, sombras y gaps en Hyprland para máximos FPS"
                    active={userSettings((s) => s.gameMode)}
                    onToggle={(v) => setGameMode(v)}
                  />
                  <SwitchRow
                    title="No molestar"
                    desc="Silencia las notificaciones emergentes de Mako"
                    active={userSettings((s) => s.dnd)}
                    onToggle={(v) => setDndEnabled(v)}
                  />
                </box>

                {/* Brillo (solo si el equipo tiene backlight) */}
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

                {/* Perfil de energía (solo en portátiles con power-profiles-daemon) */}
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
                    <box spacing={8} homogeneous>
                      {[
                        { id: "power-saver", lbl: "Ahorro" },
                        { id: "balanced", lbl: "Equilibrado" },
                        { id: "performance", lbl: "Rendimiento" },
                      ].map((pf) => (
                        <button
                          cssClasses={powerProfile((cur) =>
                            cur === pf.id
                              ? ["toolbar-btn", "active"]
                              : ["toolbar-btn"],
                          )}
                          onClicked={() => applyPowerProfile(pf.id)}
                        >
                          <label label={pf.lbl} />
                        </button>
                      ))}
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
                      cssClasses={["toolbar-btn", "primary"]}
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
                spacing={10}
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
                        label="Volumen de salida"
                      />
                      <box $type="end" spacing={8}>
                        <label
                          cssClasses={["set-mono-val"]}
                          label={volState((v) =>
                            v.muted ? "Silenciado" : `${v.vol}%`,
                          )}
                        />
                        <button
                          cssClasses={["toolbar-btn"]}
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
                    spacing={6}
                  >
                    <label
                      cssClasses={["set-row-desc"]}
                      xalign={0}
                      label="Dispositivo de salida"
                    />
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
                              maxWidthChars={44}
                              label={sink.desc}
                            />
                            <label
                              $type="end"
                              cssClasses={["set-mono-val"]}
                              label={sink.active ? "Activo" : ""}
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
                          cssClasses={["toolbar-btn"]}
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
                    spacing={6}
                  >
                    <label
                      cssClasses={["set-row-desc"]}
                      xalign={0}
                      label="Dispositivo de entrada"
                    />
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
                              maxWidthChars={44}
                              label={src.desc}
                            />
                            <label
                              $type="end"
                              cssClasses={["set-mono-val"]}
                              label={src.active ? "Activo" : ""}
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
                spacing={10}
                visible={activeTab((t) => t === "red")}
              >
                <centerbox>
                  <label
                    $type="start"
                    cssClasses={["set-page-title"]}
                    label="Red"
                  />
                  <box $type="end" spacing={8}>
                    <button
                      cssClasses={["toolbar-btn"]}
                      onClicked={() => {
                        void refreshNetSummary()
                        void refreshWifi(true)
                      }}
                    >
                      <label label="Escanear" />
                    </button>
                    <button
                      cssClasses={wifiEnabled((on) =>
                        on ? ["toolbar-btn", "active"] : ["toolbar-btn"],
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
                  visible={wifiEnabled}
                >
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={6}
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
                              cssClasses={["set-mono-val"]}
                              label={
                                net.inUse
                                  ? `Conectado · ${net.signal}%`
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
                    spacing={6}
                  >
                    <label
                      cssClasses={["set-row-desc"]}
                      xalign={0}
                      label="Redes Wi-Fi guardadas"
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
                spacing={10}
                visible={activeTab((t) => t === "bluetooth")}
              >
                <centerbox>
                  <label
                    $type="start"
                    cssClasses={["set-page-title"]}
                    label="Bluetooth"
                  />
                  <box $type="end" spacing={8}>
                    <button
                      cssClasses={["toolbar-btn"]}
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
                        on ? ["toolbar-btn", "active"] : ["toolbar-btn"],
                      )}
                      onClicked={() => void toggleBtPower()}
                    >
                      <label
                        label={btEnabled((on) =>
                          on ? "Activo" : "Apagado",
                        )}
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
                    spacing={6}
                  >
                    <label
                      cssClasses={["set-row-desc"]}
                      xalign={0}
                      label="Dispositivos"
                    />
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
                                cssClasses={["set-mono-val"]}
                                label={
                                  dev.connected ? "Conectado" : "Desconectado"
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

              {/* ── 6. ACERCA DE ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={10}
                visible={activeTab((t) => t === "acerca")}
              >
                <label
                  cssClasses={["set-page-title"]}
                  xalign={0}
                  label="Acerca de este equipo"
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
