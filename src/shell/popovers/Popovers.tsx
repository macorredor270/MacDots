import { tx } from "../../i18n"
import GLib from "gi://GLib"
import Pango from "gi://Pango"
import { Accessor, createState, createComputed, For } from "ags"
import { Astal, Gtk, Gdk } from "ags/gtk4"
import app from "ags/gtk4/app"
import { execAsync } from "ags/process"
import { openSettingsModal } from "../../apps/settings/Settings"
import { openTaskManager } from "../../apps/taskmanager/TaskManager"
import { openWelcomeModal } from "../../apps/welcome/Welcome"
import { openFondosModal } from "../../apps/fondos/Fondos"
import { openLockScreen } from "../lockscreen/LockScreen"
import { updateStatus } from "../../services/updater"
import {
  CORE_BIN,
  ICONS_DIR,
  state,
  volState,
  setVolumeLive,
  stepVolumeLive,
  toggleMuteLive,
  clockState,
  activeModule,
  systemMarginRight,
  closeAllModules,
  onCardHover,
  bindMotion,
} from "../../services/state"
import {
  wifiEnabled,
  wifiNetworks,
  wifiHeaderLabel,
  wifiListVisible,
  wifiExpanded,
  setWifiExpanded,
  wifiScanning,
  wifiPassSsid,
  setWifiPassSsid,
  wifiError,
  setWifiError,
  wifiBusySsid,
  refreshWifi,
  toggleWifiPower,
  handleWifiClick,
  submitWifiPassword,
  HIDDEN_SSID,
  wifiManualSsid,
  setWifiManualSsid,
  btEnabled,
  btDevices,
  btHeaderLabel,
  btListVisible,
  btExpanded,
  setBtExpanded,
  btScanning,
  btBusyMac,
  refreshBluetooth,
  toggleBtPower,
  scanBluetooth,
  toggleBtDevice,
} from "../../services/network"
import {
  mediaState,
  mediaPlayers,
  formatMediaTime,
  prettyPlayerName,
  mediaSelectPlayer,
  mediaPlayPause,
  mediaNext,
  mediaPrev,
  mediaSeekTo,
  mediaSeekBy,
  mediaToggleShuffle,
  mediaCycleLoop,
  mediaSetVolume,
} from "../../services/media"

const FULL_MONTHS = [
  tx("Enero"),
  tx("Febrero"),
  tx("Marzo"),
  tx("Abril"),
  tx("Mayo"),
  tx("Junio"),
  tx("Julio"),
  tx("Agosto"),
  tx("Septiembre"),
  tx("Octubre"),
  tx("Noviembre"),
  tx("Diciembre"),
]

interface CalendarCell {
  day: string
  isToday: boolean
  isWeekend: boolean
  isAdjacent: boolean
}

function buildCalendarData(monthOffset: number) {
  const now = new Date()
  const target = new Date(now.getFullYear(), now.getMonth() + monthOffset, 1)
  const year = target.getFullYear()
  const month = target.getMonth()
  const isCurrentMonth = year === now.getFullYear() && month === now.getMonth()
  const today = now.getDate()
  const firstDay = target.getDay()
  const offset = firstDay === 0 ? 6 : firstDay - 1
  const prevMonthDays = new Date(year, month, 0).getDate()
  const daysInMonth = new Date(year, month + 1, 0).getDate()
  const cells: CalendarCell[] = []
  for (let i = offset - 1; i >= 0; i--) {
    const col = cells.length % 7
    cells.push({
      day: String(prevMonthDays - i),
      isToday: false,
      isWeekend: col >= 5,
      isAdjacent: true,
    })
  }
  for (let d = 1; d <= daysInMonth; d++) {
    const col = cells.length % 7
    cells.push({
      day: String(d),
      isToday: isCurrentMonth && d === today,
      isWeekend: col >= 5,
      isAdjacent: false,
    })
  }
  let nextDay = 1
  while (cells.length % 7 !== 0) {
    const col = cells.length % 7
    cells.push({
      day: String(nextDay++),
      isToday: false,
      isWeekend: col >= 5,
      isAdjacent: true,
    })
  }
  const weeks: CalendarCell[][] = []
  for (let i = 0; i < cells.length; i += 7) weeks.push(cells.slice(i, i + 7))
  return {
    header: tx("{0} {1}|mes y año", FULL_MONTHS[month], year),
    weeks,
  }
}

// Estado del formulario de contraseña WiFi: único y compartido entre
// monitores (hay un solo formulario lógico, no uno por pantalla).
const [passInput, setPassInput] = createState("")
const [showPass, setShowPass] = createState(false)
const passEntryRefs = new Map<string, Gtk.Entry>()

// Solo se actualiza cuando cambia el día del mes, evitando reconstruir la
// cuadrícula del calendario cada segundo.
const [calendarDayKey, setCalendarDayKey] = createState(clockState.get().date)
clockState.subscribe(() => {
  const day = clockState.get().date
  if (day !== calendarDayKey.get()) setCalendarDayKey(day)
})

function focusPassEntry() {
  const conn = activeModule.get()?.connector
  const target =
    (conn ? passEntryRefs.get(conn) : undefined) ??
    passEntryRefs.values().next().value
  target?.grab_focus()
}

wifiPassSsid.subscribe(() => {
  if (wifiPassSsid.get() !== null) {
    setShowPass(false)
    setPassInput("")
    GLib.idle_add(GLib.PRIORITY_DEFAULT, () => {
      focusPassEntry()
      return GLib.SOURCE_REMOVE
    })
  }
})

function SysMetricRow({
  title,
  value,
  fraction,
  level,
}: {
  title: string
  value: Accessor<string>
  fraction: Accessor<number>
  level?: Accessor<"" | "warn" | "crit">
}) {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
      <centerbox>
        <label $type="start" cssClasses={["metric-lbl"]} label={title} />
        <label
          $type="end"
          cssClasses={
            level
              ? level((lv) => (lv ? ["metric-val", lv] : ["metric-val"]))
              : ["metric-val"]
          }
          label={value}
        />
      </centerbox>
      <Gtk.ProgressBar
        cssClasses={
          level
            ? level((lv) => (lv ? ["thin-bar", lv] : ["thin-bar"]))
            : ["thin-bar"]
        }
        fraction={fraction}
      />
    </box>
  )
}

export function Popovers(monitor: Gdk.Monitor): Astal.Window[] {
  const connector = monitor.get_connector() ?? ""
  const windows: Astal.Window[] = []
  const weekDays = tx("L M X J V S D").split(" ")
  const [calOffset, setCalOffset] = createState(0)
  const calendarData = createComputed(
    [calendarDayKey, calOffset],
    (_day, offset) => buildCalendarData(offset),
  )
  const calendarWeeks = calendarData((d) => d.weeks)
  const calendarHeader = calendarData((d) => d.header)

  void (
    <>
      {/* 0a. MAPA DE ESCRITORIOS 5x2 (clic derecho en indicador) */}
      <window
        name={`typetest-mod-workspaces-${connector}`}
        namespace="typetest-popover-workspaces"
        cssClasses={["TransparentWindow"]}
        gdkmonitor={monitor}
        exclusivity={Astal.Exclusivity.IGNORE}
        layer={Astal.Layer.TOP}
        anchor={Astal.WindowAnchor.TOP | Astal.WindowAnchor.LEFT}
        marginTop={44}
        marginLeft={8}
        keymode={Astal.Keymode.ON_DEMAND}
        visible={activeModule(
          (m) => m?.id === "workspaces" && m.connector === connector,
        )}
        $={(self: Astal.Window) => {
          windows.push(self)
          app.add_window(self)
        }}
      >
        <Gtk.EventControllerKey
          onKeyPressed={(_, keyval) => {
            if (keyval === Gdk.KEY_Escape) {
              closeAllModules()
              return true
            }
            return false
          }}
        />
        <box cssClasses={["popover-pad"]}>
          <Gtk.EventControllerMotion
            $={(ctrl: Gtk.EventControllerMotion) => {
              bindMotion(ctrl, (i) => onCardHover("workspaces", i, connector))
            }}
          />
          <box
            cssClasses={["dropdown-card", "ws-map-card"]}
            orientation={Gtk.Orientation.VERTICAL}
            spacing={8}
          >
            <label
              cssClasses={["cal-month"]}
              halign={Gtk.Align.START}
              label={tx("Escritorios")}
            />
            {[
              [1, 2, 3, 4, 5],
              [6, 7, 8, 9, 10],
            ].map((row) => (
              <box homogeneous spacing={8}>
                {row.map((ws) => (
                  <button
                    cssClasses={state((s) => {
                      const cls = ["ws-map-tile"]
                      if (s.active_ws === ws) cls.push("active")
                      else if (!s.occupied_ws.includes(ws)) cls.push("empty")
                      return cls
                    })}
                    tooltipText={state((s) => {
                      const apps = s.ws_apps[String(ws)] ?? []
                      const count = s.ws_windows[String(ws)] ?? 0
                      if (count === 0) return tx("Escritorio {0} · vacío", ws)
                      return apps.length > 0
                        ? tx("Escritorio {0} · {1}", ws, apps.join(", "))
                        : tx("Escritorio {0} · {1} ventanas", ws, count)
                    })}
                    onClicked={() => {
                      execAsync([CORE_BIN, "ws", String(ws)]).catch(() => {})
                      closeAllModules()
                    }}
                  >
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      halign={Gtk.Align.CENTER}
                      valign={Gtk.Align.CENTER}
                      spacing={2}
                    >
                      <label cssClasses={["ws-map-num"]} label={String(ws)} />
                      <label
                        cssClasses={["ws-map-count"]}
                        label={state((s) => {
                          const n = s.ws_windows[String(ws)] ?? 0
                          return n > 0 ? `${n}` : "·"
                        })}
                      />
                    </box>
                  </button>
                ))}
              </box>
            ))}
          </box>
        </box>
      </window>

      {/* 0b. MULTIMEDIA (MPRIS: Spotify, navegador, etc.) */}
      <window
        name={`typetest-mod-media-${connector}`}
        namespace="typetest-popover-media"
        cssClasses={["TransparentWindow"]}
        gdkmonitor={monitor}
        exclusivity={Astal.Exclusivity.IGNORE}
        layer={Astal.Layer.TOP}
        anchor={Astal.WindowAnchor.TOP | Astal.WindowAnchor.LEFT}
        marginTop={44}
        marginLeft={160}
        keymode={Astal.Keymode.ON_DEMAND}
        visible={activeModule(
          (m) => m?.id === "media" && m.connector === connector,
        )}
        $={(self: Astal.Window) => {
          windows.push(self)
          app.add_window(self)
        }}
      >
        <Gtk.EventControllerKey
          onKeyPressed={(_, keyval) => {
            if (keyval === Gdk.KEY_Escape) {
              closeAllModules()
              return true
            }
            return false
          }}
        />
        <box cssClasses={["popover-pad"]}>
          <Gtk.EventControllerMotion
            $={(ctrl: Gtk.EventControllerMotion) => {
              bindMotion(ctrl, (i) => onCardHover("media", i, connector))
            }}
          />
          <box
            cssClasses={["dropdown-card", "media-card"]}
            orientation={Gtk.Orientation.VERTICAL}
            widthRequest={336}
            spacing={12}
          >
            {/* Cabecera fija: Carátula 64px + Metadatos (sin saltos al cambiar pista) */}
            <box spacing={12} valign={Gtk.Align.CENTER} heightRequest={68}>
              <box
                cssClasses={["media-art-box"]}
                widthRequest={64}
                heightRequest={64}
                hexpand={false}
                overflow={Gtk.Overflow.HIDDEN}
                valign={Gtk.Align.CENTER}
              >
                <image
                  cssClasses={["media-art-img"]}
                  visible={mediaState((m) => m.artPath.length > 0)}
                  file={mediaState((m) => m.artPath)}
                  pixelSize={64}
                  halign={Gtk.Align.CENTER}
                  valign={Gtk.Align.CENTER}
                />
                {/* Sin carátula: icono de la web (WhatsApp, YouTube…) o de la app que suena */}
                <image
                  cssClasses={["media-source-icon"]}
                  visible={mediaState((m) => !m.artPath && !!m.sourceIcon)}
                  file={mediaState((m) => m.sourceIcon)}
                  pixelSize={36}
                  hexpand
                  vexpand
                  halign={Gtk.Align.CENTER}
                  valign={Gtk.Align.CENTER}
                />
                <image
                  cssClasses={["media-source-icon"]}
                  visible={mediaState((m) => !m.artPath && !m.sourceIcon && !!m.appIcon)}
                  iconName={mediaState((m) => m.appIcon || "audio-x-generic")}
                  pixelSize={36}
                  hexpand
                  vexpand
                  halign={Gtk.Align.CENTER}
                  valign={Gtk.Align.CENTER}
                />
                <image
                  file={`${ICONS_DIR}/music.svg`}
                  pixelSize={24}
                  visible={mediaState((m) => !m.artPath && !m.sourceIcon && !m.appIcon)}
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
                <box spacing={4} valign={Gtk.Align.CENTER}>
                  <label
                    cssClasses={["media-status-lbl"]}
                    visible={mediaPlayers((list) => list.length <= 1)}
                    label={mediaState((m) => m.playerName)}
                  />
                  <Gtk.ScrolledWindow
                    hscrollbarPolicy={Gtk.PolicyType.EXTERNAL}
                    vscrollbarPolicy={Gtk.PolicyType.NEVER}
                    propagateNaturalHeight
                    hexpand
                    visible={mediaPlayers((list) => list.length > 1)}
                  >
                  <box
                    spacing={4}
                    valign={Gtk.Align.CENTER}
                  >
                    <For each={mediaPlayers}>
                      {(player: string) => (
                        <button
                          focusable={false}
                          cssClasses={mediaState((m) =>
                            m.selectedPlayer === player
                              ? ["media-player-tab", "active"]
                              : ["media-player-tab"],
                          )}
                          onClicked={() => mediaSelectPlayer(player)}
                        >
                          <label label={prettyPlayerName(player)} />
                        </button>
                      )}
                    </For>
                  </box>
                  </Gtk.ScrolledWindow>
                </box>

                <label
                  cssClasses={["media-title"]}
                  halign={Gtk.Align.START}
                  xalign={0}
                  ellipsize={Pango.EllipsizeMode.END}
                  maxWidthChars={24}
                  label={mediaState((m) => m.title || tx("Sin reproducción"))}
                />
                <label
                  cssClasses={["media-artist"]}
                  halign={Gtk.Align.START}
                  xalign={0}
                  ellipsize={Pango.EllipsizeMode.END}
                  maxWidthChars={26}
                  label={mediaState((m) => m.artist || " ")}
                />
              </box>
            </box>

            {/* Sin duración conocida (audios de WhatsApp Web…): saltos de 10 s */}
            <box
              halign={Gtk.Align.CENTER}
              spacing={10}
              heightRequest={38}
              visible={mediaState((m) => m.lengthSec <= 0 && m.canSeek)}
            >
              <button focusable={false} cssClasses={["media-skip-btn"]} tooltipText={tx("Retroceder 10 s")} onClicked={() => mediaSeekBy(-10)}>
                <label label={tx("−10 s")} />
              </button>
              <label
                cssClasses={["media-time"]}
                valign={Gtk.Align.CENTER}
                label={mediaState((m) => formatMediaTime(m.positionSec))}
              />
              <button focusable={false} cssClasses={["media-skip-btn"]} tooltipText={tx("Adelantar 10 s")} onClicked={() => mediaSeekBy(10)}>
                <label label={tx("+10 s")} />
              </button>
            </box>

            {/* Progreso y seek (altura fija siempre) */}
            <box
              orientation={Gtk.Orientation.VERTICAL}
              spacing={4}
              visible={mediaState((m) => m.lengthSec > 0 || !m.canSeek)}
              sensitive={mediaState((m) => m.lengthSec > 0 && m.canSeek)}
            >
              <slider
                cssClasses={["vol-scale", "media-seek"]}
                hexpand
                min={0}
                max={mediaState((m) => Math.max(1, m.lengthSec))}
                value={mediaState((m) => m.positionSec)}
                onChangeValue={(_, __, value) => {
                  mediaSeekTo(value)
                  return false
                }}
              />
              <centerbox>
                <label
                  $type="start"
                  cssClasses={["media-time"]}
                  label={mediaState((m) => formatMediaTime(m.positionSec))}
                />
                <label
                  $type="end"
                  cssClasses={["media-time"]}
                  label={mediaState((m) => formatMediaTime(m.lengthSec))}
                />
              </centerbox>
            </box>

            {/* Controles de reproducción */}
            <box halign={Gtk.Align.CENTER} spacing={16}>
              <button
                focusable={false}
                tooltipText={mediaState((m) => (m.hasShuffle ? tx("Aleatorio") : tx("Este reproductor no lo permite")))}
                sensitive={mediaState((m) => m.hasShuffle && m.canControl)}
                cssClasses={mediaState((m) =>
                  m.shuffle ? ["media-ctrl-btn", "on"] : ["media-ctrl-btn"],
                )}
                onClicked={() => mediaToggleShuffle()}
              >
                <label cssClasses={["nf"]} label={"\uf074"} />
              </button>
              <button
                focusable={false}
                tooltipText={mediaState((m) => (m.canPrev ? tx("Anterior") : tx("Este reproductor no lo permite")))}
                sensitive={mediaState((m) => m.canPrev && m.canControl)}
                cssClasses={["media-ctrl-btn"]}
                onClicked={() => mediaPrev()}
              >
                <label cssClasses={["nf"]} label={"\uf048"} />
              </button>
              <button
                focusable={false}
                tooltipText={mediaState((m) =>
                  m.status === "Playing" ? tx("Pausar") : tx("Reproducir"),
                )}
                cssClasses={["media-play-btn"]}
                sensitive={mediaState((m) => m.canControl)}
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
                tooltipText={mediaState((m) => (m.canNext ? tx("Siguiente") : tx("Este reproductor no lo permite")))}
                sensitive={mediaState((m) => m.canNext && m.canControl)}
                cssClasses={["media-ctrl-btn"]}
                onClicked={() => mediaNext()}
              >
                <label cssClasses={["nf"]} label={"\uf051"} />
              </button>
              <button
                focusable={false}
                tooltipText={mediaState((m) =>
                  m.loop === "Track"
                    ? tx("Repetir canción")
                    : m.loop === "Playlist"
                      ? tx("Repetir lista")
                      : tx("Sin repetición"),
                )}
                sensitive={mediaState((m) => m.hasLoop && m.canControl)}
                cssClasses={mediaState((m) =>
                  m.loop !== "None"
                    ? ["media-ctrl-btn", "on"]
                    : ["media-ctrl-btn"],
                )}
                onClicked={() => mediaCycleLoop()}
              >
                <label
                  cssClasses={["nf"]}
                  label={mediaState((m) =>
                    m.loop === "Track" ? "\uf01e 1" : "\uf01e",
                  )}
                />
              </button>
            </box>

            {/* Volumen propio del reproductor en franja integrada */}
            <box
              cssClasses={["media-vol-strip"]}
              spacing={10}
              valign={Gtk.Align.CENTER}
            >
              <image
                file={`${ICONS_DIR}/vol.svg`}
                pixelSize={14}
                cssClasses={["stat-icon"]}
                valign={Gtk.Align.CENTER}
              />
              <slider
                cssClasses={["vol-scale"]}
                hexpand
                min={0}
                max={100}
                value={mediaState((m) => m.volume)}
                onChangeValue={(_, __, value) => {
                  mediaSetVolume(value)
                  return false
                }}
              />
              <label
                cssClasses={["media-vol-pct"]}
                xalign={1}
                label={mediaState((m) => `${m.volume}%`)}
              />
            </box>
          </box>
        </box>
      </window>

      {/* 1. RELOJ (solo calendario con navegación de mes) */}
      <window
        name={`typetest-mod-clock-${connector}`}
        namespace="typetest-popover-calendar"
        cssClasses={["TransparentWindow"]}
        gdkmonitor={monitor}
        exclusivity={Astal.Exclusivity.IGNORE}
        layer={Astal.Layer.TOP}
        anchor={Astal.WindowAnchor.TOP}
        marginTop={44}
        keymode={Astal.Keymode.ON_DEMAND}
        visible={activeModule(
          (m) => m?.id === "clock" && m.connector === connector,
        )}
        $={(self: Astal.Window) => {
          windows.push(self)
          app.add_window(self)
        }}
      >
        <Gtk.EventControllerKey
          onKeyPressed={(_, keyval) => {
            if (keyval === Gdk.KEY_Escape) {
              closeAllModules()
              return true
            }
            if (keyval === Gdk.KEY_Left) {
              setCalOffset((o) => o - 1)
              return true
            }
            if (keyval === Gdk.KEY_Right) {
              setCalOffset((o) => o + 1)
              return true
            }
            return false
          }}
        />
        <box cssClasses={["popover-pad"]}>
          <Gtk.EventControllerMotion
            $={(ctrl: Gtk.EventControllerMotion) =>
              bindMotion(ctrl, (i) => onCardHover("clock", i, connector))
            }
          />
          <box
            orientation={Gtk.Orientation.VERTICAL}
            cssClasses={["dropdown-card", "clock-card"]}
            spacing={12}
          >
            <centerbox>
              <label
                $type="start"
                cssClasses={["cal-month"]}
                label={calendarHeader}
              />
              <box $type="end" spacing={4} valign={Gtk.Align.CENTER}>
                <button
                  focusable={false}
                  cssClasses={["cal-today-btn"]}
                  visible={calOffset((o) => o !== 0)}
                  onClicked={() => setCalOffset(0)}
                >
                  <label label={tx("Hoy")} />
                </button>
                <button
                  focusable={false}
                  cssClasses={["cal-nav-btn"]}
                  tooltipText={tx("Mes anterior")}
                  onClicked={() => setCalOffset((o) => o - 1)}
                >
                  <label label="‹" />
                </button>
                <button
                  focusable={false}
                  cssClasses={["cal-nav-btn"]}
                  tooltipText={tx("Mes siguiente")}
                  onClicked={() => setCalOffset((o) => o + 1)}
                >
                  <label label="›" />
                </button>
              </box>
            </centerbox>
            <box orientation={Gtk.Orientation.VERTICAL} spacing={4}>
              <box homogeneous spacing={4}>
                {weekDays.map((d, idx) => (
                  <label
                    cssClasses={
                      idx >= 5 ? ["cal-header", "weekend"] : ["cal-header"]
                    }
                    halign={Gtk.Align.CENTER}
                    label={d}
                  />
                ))}
              </box>
              <For each={calendarWeeks}>
                {(week) => (
                  <box homogeneous spacing={4}>
                    {week.map((c) => (
                      <label
                        halign={Gtk.Align.CENTER}
                        valign={Gtk.Align.CENTER}
                        cssClasses={[
                          "cal-day",
                          ...(c.isToday ? ["today"] : []),
                          ...(c.isWeekend && !c.isToday ? ["weekend"] : []),
                          ...(c.isAdjacent ? ["adjacent"] : []),
                        ]}
                        label={c.day}
                      />
                    ))}
                  </box>
                )}
              </For>
            </box>
          </box>
        </box>
      </window>

      {/* 2. SISTEMA */}
      <window
        name={`typetest-mod-system-${connector}`}
        namespace="typetest-popover-system"
        cssClasses={["TransparentWindow"]}
        gdkmonitor={monitor}
        exclusivity={Astal.Exclusivity.IGNORE}
        layer={Astal.Layer.TOP}
        anchor={Astal.WindowAnchor.TOP | Astal.WindowAnchor.RIGHT}
        marginTop={44}
        marginRight={systemMarginRight}
        keymode={Astal.Keymode.ON_DEMAND}
        visible={activeModule(
          (m) => m?.id === "system" && m.connector === connector,
        )}
        $={(self: Astal.Window) => {
          windows.push(self)
          app.add_window(self)
        }}
      >
        <Gtk.EventControllerKey
          onKeyPressed={(_, keyval) => {
            if (keyval === Gdk.KEY_Escape) {
              closeAllModules()
              return true
            }
            return false
          }}
        />
        <box cssClasses={["popover-pad"]}>
          <Gtk.EventControllerMotion
            $={(ctrl: Gtk.EventControllerMotion) =>
              bindMotion(ctrl, (i) => onCardHover("system", i, connector))
            }
          />
          <box
            orientation={Gtk.Orientation.VERTICAL}
            cssClasses={["dropdown-card", "sys-card"]}
            spacing={12}
          >
            <label
              cssClasses={["cal-month"]}
              halign={Gtk.Align.START}
              label={tx("Sistema")}
            />
            <SysMetricRow
              title="CPU"
              value={state((s) => `${s.cpu}%`)}
              fraction={state((s) => Math.min(1, s.cpu / 100))}
              level={state((s) =>
                s.cpu >= 95 ? "crit" : s.cpu >= 80 ? "warn" : "",
              )}
            />
            <SysMetricRow
              title={tx("Temperatura")}
              value={state((s) => `${s.temp}°C`)}
              fraction={state((s) => Math.min(1, s.temp / 100))}
              level={state((s) =>
                s.temp >= 85 ? "crit" : s.temp >= 75 ? "warn" : "",
              )}
            />
            <SysMetricRow
              title={tx("Memoria")}
              value={state(
                (s) =>
                  `${s.mem_used_gb.toFixed(1)} / ${s.mem_total_gb.toFixed(0)} GB`,
              )}
              fraction={state((s) => Math.min(1, s.mem_pct / 100))}
              level={state((s) =>
                s.mem_pct >= 92 ? "crit" : s.mem_pct >= 80 ? "warn" : "",
              )}
            />
            <SysMetricRow
              title={tx("Disco")}
              value={state((s) => `${s.disk_pct}%`)}
              fraction={state((s) => Math.min(1, s.disk_pct / 100))}
              level={state((s) =>
                s.disk_pct >= 95 ? "crit" : s.disk_pct >= 85 ? "warn" : "",
              )}
            />
          </box>
        </box>
      </window>

      {/* 3. AUDIO, WI-FI Y BLUETOOTH */}
      <window
        name={`typetest-mod-io-${connector}`}
        namespace="typetest-popover-audio"
        cssClasses={["TransparentWindow"]}
        gdkmonitor={monitor}
        exclusivity={Astal.Exclusivity.IGNORE}
        layer={Astal.Layer.TOP}
        anchor={Astal.WindowAnchor.TOP | Astal.WindowAnchor.RIGHT}
        marginTop={44}
        marginRight={8}
        keymode={Astal.Keymode.ON_DEMAND}
        visible={activeModule(
          (m) => m?.id === "io" && m.connector === connector,
        )}
        $={(self: Astal.Window) => {
          windows.push(self)
          app.add_window(self)
        }}
      >
        <Gtk.EventControllerKey
          onKeyPressed={(_, keyval) => {
            if (keyval === Gdk.KEY_Escape) {
              if (wifiPassSsid.get() !== null) {
                setWifiPassSsid(null)
                setWifiError("")
                setPassInput("")
              } else {
                closeAllModules()
              }
            }
          }}
        />
        <box cssClasses={["popover-pad"]}>
          <Gtk.EventControllerMotion
            $={(ctrl: Gtk.EventControllerMotion) =>
              bindMotion(ctrl, (i) => onCardHover("io", i, connector))
            }
          />
          <box
            orientation={Gtk.Orientation.VERTICAL}
            cssClasses={["dropdown-card", "io-card"]}
            spacing={14}
          >
            {/* Volumen */}
            <box spacing={12}>
              <button
                cssClasses={["mute-btn"]}
                onClicked={() => toggleMuteLive()}
              >
                <image
                  file={`${ICONS_DIR}/vol.svg`}
                  cssClasses={["stat-icon"]}
                />
              </button>
              <Gtk.Scale
                cssClasses={volState((v) =>
                  v.muted ? ["vol-scale", "muted"] : ["vol-scale"],
                )}
                hexpand
                drawValue={false}
                $={(self: Gtk.Scale) => {
                  self.set_range(0, 100)
                  self.set_increments(5, 10)
                  self.set_value(volState.get().vol)
                  const unsub = volState.subscribe(() => {
                    const v = volState.get().vol
                    if (Math.abs(self.get_value() - v) >= 1) self.set_value(v)
                  })
                  self.connect("destroy", unsub)
                }}
                onChangeValue={(_, __, val) => {
                  setVolumeLive(val)
                  return false
                }}
              >
                <Gtk.EventControllerScroll
                  flags={Gtk.EventControllerScrollFlags.VERTICAL}
                  onScroll={(_, __, dy) => {
                    stepVolumeLive(dy < 0 ? 5 : -5)
                    return true
                  }}
                />
              </Gtk.Scale>
              <label
                cssClasses={["vol-readout"]}
                xalign={1}
                label={volState((v) => (v.muted ? "mute" : `${v.vol}%`))}
              />
            </box>

            <box cssClasses={["h-sep"]} />

            {/* WI-FI */}
            <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
              <centerbox>
                <button
                  $type="start"
                  cssClasses={["section-toggle"]}
                  onClicked={() => {
                    if (!wifiEnabled.get()) return
                    const next = !wifiExpanded.get()
                    setWifiExpanded(next)
                    if (next) {
                      refreshWifi(true)
                    }
                  }}
                >
                  <box spacing={8}>
                    <image
                      file={`${ICONS_DIR}/wifi.svg`}
                      cssClasses={wifiEnabled((on) =>
                        on ? ["stat-icon"] : ["stat-icon", "dim-icon"],
                      )}
                    />
                    <label
                      cssClasses={["section-title"]}
                      ellipsize={Pango.EllipsizeMode.END}
                      maxWidthChars={18}
                      label={wifiHeaderLabel}
                    />
                    <label
                      cssClasses={["nf", "chevron"]}
                      visible={wifiEnabled}
                      label={wifiExpanded((e) => (e ? "\uf078" : "\uf054"))}
                    />
                  </box>
                </button>

                <box $type="end" spacing={6}>
                  <button
                    cssClasses={["icon-mini-btn"]}
                    visible={wifiListVisible}
                    onClicked={() => refreshWifi(true)}
                  >
                    <label
                      cssClasses={["nf"]}
                      label={wifiScanning((s) => (s ? "\uf110" : "\uf021"))}
                    />
                  </button>
                  <button
                    cssClasses={wifiEnabled((on) =>
                      on ? ["power-tag", "on"] : ["power-tag"],
                    )}
                    onClicked={() => toggleWifiPower()}
                  >
                    <label label={wifiEnabled((on) => (on ? tx("ON") : tx("OFF")))} />
                  </button>
                </box>
              </centerbox>

              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={6}
                visible={wifiListVisible}
              >
                {/* Formulario de contraseña dedicado */}
                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["pass-card"]}
                  spacing={10}
                  visible={wifiPassSsid((s) => s !== null)}
                >
                  <centerbox>
                    <box $type="start" spacing={8}>
                      <label
                        cssClasses={["nf", "pass-lock"]}
                        label={"\uf023"}
                      />
                      <label
                        cssClasses={["pass-title"]}
                        ellipsize={Pango.EllipsizeMode.END}
                        maxWidthChars={20}
                        label={wifiPassSsid((s) =>
                          s === HIDDEN_SSID ? tx("Red oculta") : (s ?? ""),
                        )}
                      />
                    </box>
                    <button
                      $type="end"
                      cssClasses={["icon-mini-btn"]}
                      onClicked={() => {
                        setWifiPassSsid(null)
                        setWifiError("")
                        setPassInput("")
                        setWifiManualSsid("")
                      }}
                    >
                      <label cssClasses={["nf"]} label={"\uf00d"} />
                    </button>
                  </centerbox>

                  <box
                    cssClasses={["pass-input-wrap"]}
                    spacing={8}
                    visible={wifiPassSsid((s) => s === HIDDEN_SSID)}
                  >
                    <Gtk.Entry
                      cssClasses={["pass-entry"]}
                      hexpand
                      placeholderText={tx("Nombre de la red (SSID)")}
                      $={(self: Gtk.Entry) => {
                        self.connect("notify::text", () =>
                          setWifiManualSsid(self.text),
                        )
                        const u = wifiManualSsid.subscribe(() => {
                          if (self.text !== wifiManualSsid.get())
                            self.text = wifiManualSsid.get()
                        })
                        self.connect("destroy", () => u())
                      }}
                    />
                  </box>

                  <box cssClasses={["pass-input-wrap"]} spacing={8}>
                    <Gtk.Entry
                      cssClasses={["pass-entry"]}
                      hexpand
                      placeholderText={tx("Contraseña de red")}
                      $={(self: Gtk.Entry) => {
                        passEntryRefs.set(connector, self)
                        self.set_visibility(showPass.get())
                        self.connect("notify::text", () =>
                          setPassInput(self.text),
                        )
                        const u1 = passInput.subscribe(() => {
                          if (self.text !== passInput.get())
                            self.text = passInput.get()
                        })
                        const u2 = showPass.subscribe(() => {
                          self.set_visibility(showPass.get())
                        })
                        self.connect("destroy", () => {
                          u1()
                          u2()
                          if (passEntryRefs.get(connector) === self)
                            passEntryRefs.delete(connector)
                        })
                      }}
                      onActivate={() => {
                        const target = wifiPassSsid.get()
                        if (target) submitWifiPassword(target, passInput.get())
                      }}
                    />
                    <button
                      cssClasses={["eye-btn"]}
                      focusable={false}
                      onClicked={() => {
                        setShowPass(!showPass.get())
                        focusPassEntry()
                      }}
                    >
                      <label
                        cssClasses={["nf"]}
                        label={showPass((v) => (v ? "\uf070" : "\uf06e"))}
                      />
                    </button>
                  </box>

                  <label
                    cssClasses={["err-lbl"]}
                    xalign={0}
                    visible={wifiError((e) => e.length > 0)}
                    label={wifiError}
                  />

                  <button
                    cssClasses={["pass-submit"]}
                    onClicked={() => {
                      const target = wifiPassSsid.get()
                      if (target) submitWifiPassword(target, passInput.get())
                    }}
                  >
                    <label
                      label={wifiBusySsid((b) =>
                        b ? tx("Conectando...") : tx("Conectar"),
                      )}
                    />
                  </button>
                </box>

                {/* Lista de redes */}
                <Gtk.ScrolledWindow
                  cssClasses={["net-scroll"]}
                  hscrollbarPolicy={Gtk.PolicyType.NEVER}
                  propagateNaturalHeight
                  maxContentHeight={196}
                  visible={wifiPassSsid((s) => s === null)}
                >
                  <box orientation={Gtk.Orientation.VERTICAL} spacing={3}>
                    <For each={wifiNetworks}>
                      {(net) => (
                        <button
                          cssClasses={
                            net.inUse
                              ? ["device-row", "connected"]
                              : ["device-row"]
                          }
                          onClicked={() => handleWifiClick(net)}
                        >
                          <centerbox>
                            <box $type="start" spacing={10}>
                              <box
                                cssClasses={["status-dot"]}
                                valign={Gtk.Align.CENTER}
                              />
                              <label
                                cssClasses={["dev-name"]}
                                ellipsize={Pango.EllipsizeMode.END}
                                maxWidthChars={22}
                                label={net.hidden ? tx("Red oculta") : net.ssid}
                              />
                            </box>
                            <box $type="end" spacing={8}>
                              <label
                                cssClasses={["nf", "dev-lock"]}
                                label={
                                  net.security && net.security !== "--"
                                    ? "\uf023"
                                    : ""
                                }
                              />
                              <label
                                cssClasses={["dev-meta"]}
                                label={wifiBusySsid((b) =>
                                  b === net.ssid ? "..." : `${net.signal}%`,
                                )}
                              />
                            </box>
                          </centerbox>
                        </button>
                      )}
                    </For>
                  </box>
                </Gtk.ScrolledWindow>
              </box>
            </box>

            <box cssClasses={["h-sep"]} />

            {/* BLUETOOTH */}
            <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
              <centerbox>
                <button
                  $type="start"
                  cssClasses={["section-toggle"]}
                  onClicked={() => {
                    if (!btEnabled.get()) return
                    const next = !btExpanded.get()
                    setBtExpanded(next)
                    if (next) {
                      refreshBluetooth()
                      scanBluetooth()
                    }
                  }}
                >
                  <box spacing={8}>
                    <label
                      cssClasses={btEnabled((on) =>
                        on
                          ? ["nf", "bt-glyph"]
                          : ["nf", "bt-glyph", "dim-icon"],
                      )}
                      label={"\uf293"}
                    />
                    <label
                      cssClasses={["section-title"]}
                      ellipsize={Pango.EllipsizeMode.END}
                      maxWidthChars={18}
                      label={btHeaderLabel}
                    />
                    <label
                      cssClasses={["nf", "chevron"]}
                      visible={btEnabled}
                      label={btExpanded((e) => (e ? "\uf078" : "\uf054"))}
                    />
                  </box>
                </button>

                <box $type="end" spacing={6}>
                  <button
                    cssClasses={["icon-mini-btn"]}
                    visible={btListVisible}
                    onClicked={() => scanBluetooth()}
                  >
                    <label
                      cssClasses={["nf"]}
                      label={btScanning((s) => (s ? "\uf110" : "\uf021"))}
                    />
                  </button>
                  <button
                    cssClasses={btEnabled((on) =>
                      on ? ["power-tag", "on"] : ["power-tag"],
                    )}
                    onClicked={() => toggleBtPower()}
                  >
                    <label label={btEnabled((on) => (on ? tx("ON") : tx("OFF")))} />
                  </button>
                </box>
              </centerbox>

              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={3}
                visible={btListVisible}
              >
                <Gtk.ScrolledWindow
                  cssClasses={["net-scroll"]}
                  hscrollbarPolicy={Gtk.PolicyType.NEVER}
                  propagateNaturalHeight
                  maxContentHeight={176}
                >
                  <box orientation={Gtk.Orientation.VERTICAL} spacing={3}>
                    <For each={btDevices}>
                      {(dev) => (
                        <button
                          cssClasses={
                            dev.connected
                              ? ["device-row", "connected"]
                              : ["device-row"]
                          }
                          onClicked={() => toggleBtDevice(dev)}
                        >
                          <centerbox>
                            <box $type="start" spacing={10}>
                              <box
                                cssClasses={["status-dot"]}
                                valign={Gtk.Align.CENTER}
                              />
                              <label
                                cssClasses={["dev-name"]}
                                ellipsize={Pango.EllipsizeMode.END}
                                maxWidthChars={20}
                                label={dev.name}
                              />
                            </box>
                            <label
                              $type="end"
                              cssClasses={["dev-meta"]}
                              label={btBusyMac((b) =>
                                b === dev.mac
                                  ? "..."
                                  : dev.connected
                                    ? tx("conectado")
                                    : dev.paired
                                      ? tx("guardado")
                                      : "",
                              )}
                            />
                          </centerbox>
                        </button>
                      )}
                    </For>
                  </box>
                </Gtk.ScrolledWindow>
              </box>
            </box>
          </box>
        </box>
      </window>

      {/* ══ POPOVER MENÚ RÁPIDO (CLIC IZQUIERDO LOGO ARCH) ══ */}
      <window
        name={`typetest-popover-menu-${connector}`}
        namespace="typetest-popover-menu"
        cssClasses={["TransparentWindow"]}
        gdkmonitor={monitor}
        exclusivity={Astal.Exclusivity.IGNORE}
        layer={Astal.Layer.OVERLAY}
        anchor={Astal.WindowAnchor.TOP | Astal.WindowAnchor.LEFT}
        marginTop={44}
        marginLeft={8}
        keymode={Astal.Keymode.ON_DEMAND}
        visible={activeModule(
          (m) => m?.id === "menu" && m.connector === connector,
        )}
        $={(self: Astal.Window) => {
          windows.push(self)
          app.add_window(self)
        }}
      >
        <Gtk.EventControllerKey
          onKeyPressed={(_, keyval) => {
            if (keyval === Gdk.KEY_Escape) {
              closeAllModules()
              return true
            }
            return false
          }}
        />
        <box cssClasses={["popover-pad"]}>
          <Gtk.EventControllerMotion
            $={(ctrl: Gtk.EventControllerMotion) =>
              bindMotion(ctrl, (i) => onCardHover("menu", i, connector))
            }
          />
          <box
            orientation={Gtk.Orientation.VERTICAL}
            cssClasses={["dropdown-card", "menu-card"]}
            widthRequest={242}
            spacing={3}
          >
            <button
              cssClasses={["menu-item", "primary-item"]}
              onClicked={() => {
                closeAllModules()
                openTaskManager()
              }}
            >
              <centerbox>
                <box $type="start" spacing={9} valign={Gtk.Align.CENTER}>
                  <image
                    file={`${ICONS_DIR}/cpu.svg`}
                    pixelSize={14}
                    cssClasses={["stat-icon"]}
                  />
                  <label label={tx("Administrador de tareas")} />
                </box>
              </centerbox>
            </button>

            <button
              cssClasses={["menu-item"]}
              onClicked={() => {
                closeAllModules()
                execAsync(["rofi", "-show", "drun"]).catch(() => {})
              }}
            >
              <centerbox>
                <box $type="start" spacing={9} valign={Gtk.Align.CENTER}>
                  <image
                    file={`${ICONS_DIR}/desktop.svg`}
                    pixelSize={14}
                    cssClasses={["stat-icon"]}
                  />
                  <label label={tx("Aplicaciones")} />
                </box>
                <label $type="end" cssClasses={["menu-kbd"]} label="Super+D" />
              </centerbox>
            </button>

            <button
              cssClasses={["menu-item"]}
              onClicked={() => {
                closeAllModules()
                openSettingsModal()
              }}
            >
              <centerbox>
                <box $type="start" spacing={9} valign={Gtk.Align.CENTER}>
                  <image
                    file={`${ICONS_DIR}/settings.svg`}
                    pixelSize={14}
                    cssClasses={["stat-icon"]}
                  />
                  <label label={tx("Ajustes")} />
                </box>
                <label $type="end" cssClasses={["menu-kbd"]} label="Super+," />
              </centerbox>
            </button>

            <button
              cssClasses={["menu-item"]}
              onClicked={() => {
                closeAllModules()
                openFondosModal()
              }}
            >
              <centerbox>
                <box $type="start" spacing={9} valign={Gtk.Align.CENTER}>
                  <image
                    file={`${ICONS_DIR}/display.svg`}
                    pixelSize={14}
                    cssClasses={["stat-icon"]}
                  />
                  <label label={tx("Fondos de pantalla")} />
                </box>
                <label $type="end" cssClasses={["menu-kbd"]} label="C+A+W" />
              </centerbox>
            </button>

            <button
              cssClasses={["menu-item"]}
              onClicked={() => {
                closeAllModules()
                openWelcomeModal(
                  updateStatus.get().available ? "novedades" : "atajos",
                )
              }}
            >
              <centerbox>
                <box $type="start" spacing={9} valign={Gtk.Align.CENTER}>
                  <image
                    file={`${ICONS_DIR}/bar.svg`}
                    pixelSize={14}
                    cssClasses={["stat-icon"]}
                  />
                  <label label={tx("Ayuda y novedades")} />
                </box>
                <label
                  $type="end"
                  cssClasses={updateStatus((u) =>
                    u.available ? ["menu-kbd", "upd"] : ["menu-kbd"],
                  )}
                  label={updateStatus((u) =>
                    u.available ? tx("● nuevo") : "Super+H",
                  )}
                />
              </centerbox>
            </button>

            <button
              cssClasses={["menu-item"]}
              onClicked={() => {
                closeAllModules()
                openWelcomeModal("acerca")
              }}
            >
              <centerbox>
                <box $type="start" spacing={9} valign={Gtk.Align.CENTER}>
                  <image
                    file={`${ICONS_DIR}/mac.svg`}
                    pixelSize={14}
                    cssClasses={["stat-icon"]}
                  />
                  <label label={tx("Acerca de MacDots")} />
                </box>
                <label $type="end" cssClasses={["menu-kbd"]} label="MAC" />
              </centerbox>
            </button>

            <box cssClasses={["menu-sep"]} />

            <box spacing={4} homogeneous>
              <button
                cssClasses={["menu-item"]}
                onClicked={() => {
                  closeAllModules()
                  openLockScreen()
                }}
              >
                <label label={tx("Bloquear")} />
              </button>
              <button
                cssClasses={["menu-item"]}
                onClicked={() => {
                  closeAllModules()
                  openSettingsModal("sistema")
                }}
              >
                <label label={tx("Energía…")} />
              </button>
            </box>
          </box>
        </box>
      </window>
    </>
  )

  return windows
}
