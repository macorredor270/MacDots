import { tx } from "../../i18n"
import Pango from "gi://Pango"
import { Astal, Gtk, Gdk } from "ags/gtk4"
import app from "ags/gtk4/app"
import { Accessor, For, createComputed } from "ags"
import { execAsync } from "ags/process"
import {
  CORE_BIN,
  ICONS_DIR,
  PROJECT_DIR,
  state,
  volState,
  stepVolumeLive,
  toggleMuteLive,
  clockState,
  activeModule,
  setIoBoxRef,
  removeIoBoxRef,
  onBarHover,
  bindMotion,
  openModule,
  toggleModule,
} from "../../services/state"
import { wifiEnabled } from "../../services/network"
import { barHiddenForLock } from "../lockscreen/LockScreen"
import { settingsVisible, toggleSettingsModal } from "../../apps/settings/Settings"
import { userSettings } from "../../services/settings"
import { pendingUpdates } from "../../services/desktop"
import { updateStatus } from "../../services/updater"
import {
  history,
  centerOpen,
  hoverCenter,
  unreadDirects,
  notifActive,
  toggleNotifications,
} from "../notifications/Notifications"
import { TrayIsland } from "../tray/Tray"
import {
  mediaState,
  mediaPlayPause,
  mediaNext,
  mediaPrev,
} from "../../services/media"

function BarMetric({
  icon,
  label,
  tooltip,
  cssClasses,
  visible,
}: {
  icon: string
  label: Accessor<string>
  tooltip: Accessor<string>
  cssClasses: Accessor<string[]>
  visible?: Accessor<boolean>
}) {
  return (
    <box
      spacing={4}
      valign={Gtk.Align.CENTER}
      visible={visible ?? true}
      tooltipText={tooltip}
    >
      <image
        file={`${ICONS_DIR}/${icon}`}
        pixelSize={14}
        valign={Gtk.Align.CENTER}
        cssClasses={["stat-icon"]}
      />
      <label cssClasses={cssClasses} xalign={0} label={label} />
    </box>
  )
}

export function Bar(monitor: Gdk.Monitor): Astal.Window {
  const connector = monitor.get_connector() ?? ""
  const visibleWorkspaces = state((s) => {
    const base = [1, 2, 3, 4, 5]
    const extras = Array.from(new Set([s.active_ws, ...s.occupied_ws]))
      .filter((ws) => ws >= 6 && ws <= 10)
      .sort((a, b) => a - b)
    return [...base, ...extras]
  })
  let barWin!: Astal.Window

  ;<window
    name={`typetest-bar-${connector}`}
    namespace="typetest-bar"
    cssClasses={["TransparentWindow"]}
    gdkmonitor={monitor}
    exclusivity={Astal.Exclusivity.EXCLUSIVE}
    layer={Astal.Layer.TOP}
    anchor={
      Astal.WindowAnchor.TOP |
      Astal.WindowAnchor.LEFT |
      Astal.WindowAnchor.RIGHT
    }
    $={(self: Astal.Window) => {
      barWin = self
      app.add_window(self)
      self.present()
    }}
  >
    <centerbox
      cssClasses={barHiddenForLock((hidden) =>
        hidden ? ["bar-wrap", "bar-hidden"] : ["bar-wrap"],
      )}
      hexpand
    >
      {/* 1. ISLA IZQUIERDA: Arch + Apple Page Control (1–5 + extras dinámicos) + Chip de música */}
      <box
        $type="start"
        cssClasses={["bar-island"]}
        spacing={8}
        valign={Gtk.Align.CENTER}
      >
        <button
          cssClasses={activeModule((m) =>
            m?.id === "menu" && m.connector === connector
              ? ["logo-btn", "active"]
              : ["logo-btn"],
          )}
          focusable={false}
          tooltipText={tx("Menú MacDots (clic derecho: Rofi)")}
          onClicked={() => toggleModule("menu", connector)}
        >
          {/* No abre al pasar por encima; solo lo cierra al alejarte. */}
          <Gtk.EventControllerMotion
            $={(ctrl: Gtk.EventControllerMotion) => {
              bindMotion(ctrl, (i) => {
                if (activeModule.get()?.id === "menu") onBarHover("menu", i, connector)
              })
            }}
          />
          <Gtk.GestureClick
            button={3}
            onPressed={() =>
              execAsync(["rofi", "-show", "drun"]).catch(() => {})
            }
          />
          <image
            file={`${ICONS_DIR}/mac.svg`}
            pixelSize={18}
            cssClasses={["arch-logo-icon"]}
          />
        </button>

        <box cssClasses={["ws-list"]} spacing={2} valign={Gtk.Align.CENTER}>
          <Gtk.EventControllerScroll
            flags={Gtk.EventControllerScrollFlags.VERTICAL}
            onScroll={(_, __, dy) => {
              execAsync([CORE_BIN, "ws", dy < 0 ? "r-1" : "r+1"]).catch(
                () => {},
              )
              return true
            }}
          />
          <Gtk.GestureClick
            button={3}
            onPressed={() => toggleModule("workspaces", connector)}
          />
          <For each={visibleWorkspaces}>
            {(ws) => (
              <button
                focusable={false}
                cssClasses={["ws-btn"]}
                tooltipText={state((s) => {
                  const count = s.ws_windows[String(ws)] ?? 0
                  const apps = s.ws_apps[String(ws)] ?? []
                  if (count === 0) return tx("Escritorio {0} · vacío", ws)
                  const suffix = apps.length > 0 ? ` (${apps.join(", ")})` : ""
                  return tx("Escritorio {0} · ventanas: {1}{2}", ws, count, suffix)
                })}
                onClicked={() =>
                  execAsync([CORE_BIN, "ws", String(ws)]).catch(() => {})
                }
              >
                <box
                  valign={Gtk.Align.CENTER}
                  halign={Gtk.Align.CENTER}
                  cssClasses={state((s) => {
                    const cls = ["ws-dot"]
                    if (s.active_ws === ws) cls.push("active")
                    else if (s.occupied_ws.includes(ws)) cls.push("occupied")
                    return cls
                  })}
                />
              </button>
            )}
          </For>
        </box>

        <Gtk.Revealer
          revealChild={createComputed(
            [mediaState, userSettings],
            (m, s) => m.hasPlayer && s.showMediaChip,
          )}
          transitionType={Gtk.RevealerTransitionType.SLIDE_RIGHT}
          transitionDuration={150}
        >
          <box spacing={8} valign={Gtk.Align.CENTER}>
            <box cssClasses={["bar-vsep"]} valign={Gtk.Align.CENTER} />
            <box
              spacing={6}
              widthRequest={176}
              valign={Gtk.Align.CENTER}
              cssClasses={activeModule((m) =>
                m?.id === "media" && m.connector === connector
                  ? ["bar-pill", "active"]
                  : ["bar-pill"],
              )}
            >
              <Gtk.EventControllerMotion
                $={(ctrl: Gtk.EventControllerMotion) => {
                  bindMotion(ctrl, (i) => onBarHover("media", i, connector))
                }}
              />
              <Gtk.GestureClick
                button={1}
                onPressed={() => openModule("media", connector)}
              />
              <Gtk.GestureClick button={2} onPressed={() => mediaPlayPause()} />
              <Gtk.EventControllerScroll
                flags={Gtk.EventControllerScrollFlags.VERTICAL}
                onScroll={(_, __, dy) => {
                  if (dy < 0) mediaPrev()
                  else mediaNext()
                  return true
                }}
              />
              {/* El icono de lo que suena (web o app); si no hay, la nota */}
              <image
                file={mediaState((m) => m.sourceIcon)}
                pixelSize={14}
                valign={Gtk.Align.CENTER}
                visible={mediaState((m) => !!m.sourceIcon)}
                cssClasses={mediaState((m) =>
                  m.status === "Playing" ? ["media-bar-src"] : ["media-bar-src", "paused"],
                )}
              />
              <image
                iconName={mediaState((m) => m.appIcon || "audio-x-generic")}
                pixelSize={14}
                valign={Gtk.Align.CENTER}
                visible={mediaState((m) => !m.sourceIcon && !!m.appIcon)}
                cssClasses={mediaState((m) =>
                  m.status === "Playing" ? ["media-bar-src"] : ["media-bar-src", "paused"],
                )}
              />
              <image
                file={`${ICONS_DIR}/music.svg`}
                pixelSize={14}
                valign={Gtk.Align.CENTER}
                visible={mediaState((m) => !m.sourceIcon && !m.appIcon)}
                cssClasses={mediaState((m) =>
                  m.status === "Playing"
                    ? ["stat-icon"]
                    : ["stat-icon", "dim-icon"],
                )}
              />
              <label
                xalign={0}
                cssClasses={mediaState((m) =>
                  m.status === "Playing"
                    ? ["media-bar-title"]
                    : ["media-bar-title", "paused"],
                )}
                ellipsize={Pango.EllipsizeMode.END}
                maxWidthChars={20}
                label={mediaState((m) =>
                  m.artist ? `${m.title} · ${m.artist}` : m.title,
                )}
              />
            </box>
          </box>
        </Gtk.Revealer>
      </box>

      {/* 2. ISLA CENTRAL: Hora y fecha */}
      <box
        $type="center"
        cssClasses={["bar-island", "bar-island-center"]}
        valign={Gtk.Align.CENTER}
      >
        <box
          valign={Gtk.Align.CENTER}
          cssClasses={activeModule((m) =>
            m?.id === "clock" && m.connector === connector
              ? ["bar-pill", "active"]
              : ["bar-pill"],
          )}
        >
          <Gtk.EventControllerMotion
            $={(ctrl: Gtk.EventControllerMotion) => {
              bindMotion(ctrl, (i) => onBarHover("clock", i, connector))
            }}
          />
          <Gtk.GestureClick
            button={1}
            onPressed={() => toggleModule("clock", connector)}
          />
          <label
            cssClasses={["clock-time"]}
            label={createComputed([clockState, userSettings], (c, s) => {
              if (s.clock24h) return c.time
              const [hh, mm] = c.time.split(":")
              const h = parseInt(hh ?? "0", 10)
              const h12 = h % 12 || 12
              return `${h12}:${mm ?? "00"} ${h >= 12 ? "PM" : "AM"}`
            })}
          />
          <label
            cssClasses={["clock-date"]}
            label={clockState((c) => c.date)}
          />
        </box>
      </box>

      {/* 3. ISLA DERECHA: Métricas + mini-isla independiente de Ajustes */}
      <box $type="end" spacing={8} valign={Gtk.Align.CENTER}>
        <TrayIsland />
        <box cssClasses={["bar-island"]} spacing={14} valign={Gtk.Align.CENTER}>
          <box
            spacing={14}
            valign={Gtk.Align.CENTER}
            cssClasses={activeModule((m) =>
              m?.id === "system" && m.connector === connector
                ? ["bar-pill", "active"]
                : ["bar-pill"],
            )}
          >
            <Gtk.EventControllerMotion
              $={(ctrl: Gtk.EventControllerMotion) => {
                bindMotion(ctrl, (i) => onBarHover("system", i, connector))
              }}
            />
            <Gtk.GestureClick
              button={1}
              onPressed={() => toggleModule("system", connector)}
            />
            <BarMetric
              icon="cpu.svg"
              visible={userSettings((s) => s.showCpu)}
              tooltip={state((s) => `CPU: ${s.cpu}%`)}
              cssClasses={state((s) => [
                "stat-val",
                ...(s.cpu >= 95 ? ["crit"] : s.cpu >= 80 ? ["warn"] : []),
              ])}
              label={state((s) => `${s.cpu}%`)}
            />
            <BarMetric
              icon="temp.svg"
              visible={userSettings((s) => s.showTemp)}
              tooltip={state((s) => tx("Temperatura CPU: {0}°C", s.temp))}
              cssClasses={state((s) => [
                "stat-val",
                ...(s.temp >= 85 ? ["crit"] : s.temp >= 75 ? ["warn"] : []),
              ])}
              label={state((s) => `${s.temp}°`)}
            />
            <BarMetric
              icon="mem.svg"
              visible={userSettings((s) => s.showMem)}
              tooltip={state(
                (s) =>
                  tx("Memoria: {0} / {1} GB ({2}%)", s.mem_used_gb.toFixed(1), s.mem_total_gb.toFixed(0), s.mem_pct),
              )}
              cssClasses={state((s) => [
                "stat-val",
                ...(s.mem_pct >= 92
                  ? ["crit"]
                  : s.mem_pct >= 80
                    ? ["warn"]
                    : []),
              ])}
              label={state((s) => `${s.mem_pct}%`)}
            />
            <box
              spacing={4}
              valign={Gtk.Align.CENTER}
              visible={state((s) => s.battery_pct !== null)}
              tooltipText={state((s) =>
                s.battery_pct === null
                  ? ""
                  : s.battery_charging
                    ? tx("Batería: {0}% (cargando)", s.battery_pct)
                    : tx("Batería: {0}%", s.battery_pct),
              )}
            >
              <image
                file={`${ICONS_DIR}/bat.svg`}
                pixelSize={14}
                valign={Gtk.Align.CENTER}
                cssClasses={["stat-icon"]}
              />
              <label
                xalign={0}
                cssClasses={state((s) => [
                  "stat-val",
                  ...(s.battery_pct !== null && !s.battery_charging
                    ? s.battery_pct <= 15
                      ? ["crit"]
                      : s.battery_pct <= 25
                        ? ["warn"]
                        : []
                    : []),
                ])}
                label={state((s) =>
                  s.battery_pct === null
                    ? ""
                    : s.battery_charging
                      ? `${s.battery_pct}%+`
                      : `${s.battery_pct}%`,
                )}
              />
            </box>
          </box>

          <box
            spacing={14}
            valign={Gtk.Align.CENTER}
            $={(box: Gtk.Box) => {
              setIoBoxRef(box, connector)
              box.connect("destroy", () => removeIoBoxRef(connector))
            }}
            cssClasses={activeModule((m) =>
              m?.id === "io" && m.connector === connector
                ? ["bar-pill", "active"]
                : ["bar-pill"],
            )}
          >
            <Gtk.EventControllerMotion
              $={(ctrl: Gtk.EventControllerMotion) => {
                bindMotion(ctrl, (i) => onBarHover("io", i, connector))
              }}
            />
            <Gtk.GestureClick
              button={1}
              onPressed={() => toggleModule("io", connector)}
            />
            <Gtk.GestureClick button={2} onPressed={() => toggleMuteLive()} />
            <Gtk.EventControllerScroll
              flags={Gtk.EventControllerScrollFlags.VERTICAL}
              onScroll={(_, __, dy) => {
                stepVolumeLive(dy < 0 ? 5 : -5)
                return true
              }}
            />
            <box
              spacing={4}
              valign={Gtk.Align.CENTER}
              tooltipText={volState((v) =>
                v.muted
                  ? tx("Audio silenciado (clic central: activar)")
                  : tx("Volumen: {0}%", v.vol),
              )}
            >
              <image
                file={`${ICONS_DIR}/vol.svg`}
                pixelSize={14}
                valign={Gtk.Align.CENTER}
                cssClasses={volState((v) =>
                  v.muted ? ["stat-icon", "dim-icon"] : ["stat-icon"],
                )}
              />
              <label
                xalign={0}
                cssClasses={volState((v) =>
                  v.muted ? ["stat-val", "vol", "muted"] : ["stat-val", "vol"],
                )}
                label={volState((v) => (v.muted ? "mute" : `${v.vol}%`))}
              />
            </box>
            <box
              spacing={4}
              valign={Gtk.Align.CENTER}
              visible={userSettings((s) => s.showNet)}
              tooltipText={state((s) => tx("Red: {0}", s.net_text))}
            >
              <image
                file={`${ICONS_DIR}/wifi.svg`}
                pixelSize={14}
                valign={Gtk.Align.CENTER}
                cssClasses={wifiEnabled((on) =>
                  on ? ["stat-icon"] : ["stat-icon", "dim-icon"],
                )}
              />
              <label
                xalign={0}
                cssClasses={["stat-val", "net"]}
                label={state((s) => s.net_text)}
              />
            </box>
          </box>
        </box>

        {/* Un solo botón: notificaciones y actualizaciones */}
        <button
          valign={Gtk.Align.CENTER}
          cssClasses={centerOpen((open) =>
            open
              ? ["bar-island", "bar-settings-island", "active"]
              : ["bar-island", "bar-settings-island"],
          )}
          $={(btn: Gtk.Button) => {
            const sync = () =>
              btn.set_visible(
                notifActive.get() ||
                  pendingUpdates.get() > 0 ||
                  updateStatus.get().available ||
                  unreadDirects.get() > 0,
              )
            unreadDirects.subscribe(sync)
            notifActive.subscribe(sync)
            pendingUpdates.subscribe(sync)
            updateStatus.subscribe(sync)
            sync()
          }}
          tooltipText={tx("Notificaciones (Super + N)")}
          onClicked={() => toggleNotifications()}
        >
          <Gtk.EventControllerMotion
            $={(ctrl: Gtk.EventControllerMotion) =>
              bindMotion(ctrl, hoverCenter)
            }
          />
          <box spacing={5} halign={Gtk.Align.CENTER}>
            <image
              file={`${ICONS_DIR}/bell.svg`}
              pixelSize={14}
              valign={Gtk.Align.CENTER}
              cssClasses={["stat-icon"]}
            />
            <label
              cssClasses={["stat-val", "notif-count"]}
              visible={history((h) => h.length > 0)}
              label={history((h) => `${h.length}`)}
            />
            <label
              cssClasses={["stat-val", "notif-count", "chat-online"]}
              visible={unreadDirects((n) => n > 0)}
              label={unreadDirects((n) => `✉${n}`)}
            />
            <label
              cssClasses={["stat-val", "notif-count"]}
              $={(label: Gtk.Label) => {
                const sync = () => {
                  const total =
                    pendingUpdates.get() + (updateStatus.get().available ? 1 : 0)
                  label.set_label(`↑${total}`)
                  label.set_visible(total > 0)
                }
                pendingUpdates.subscribe(sync)
                updateStatus.subscribe(sync)
                sync()
              }}
            />
          </box>
        </button>

        <button
          valign={Gtk.Align.CENTER}
          tooltipText={tx("Ajustes y energía (Super + ,)")}
          cssClasses={settingsVisible((open) =>
            open
              ? ["bar-island", "bar-settings-island", "active"]
              : ["bar-island", "bar-settings-island"],
          )}
          onClicked={() => toggleSettingsModal()}
        >
          <image
            file={`${ICONS_DIR}/settings.svg`}
            pixelSize={14}
            valign={Gtk.Align.CENTER}
            cssClasses={["stat-icon"]}
          />
        </button>
      </box>
    </centerbox>
  </window>

  return barWin
}
