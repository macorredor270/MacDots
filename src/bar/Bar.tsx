import Pango from "gi://Pango"
import { Astal, Gtk, Gdk } from "ags/gtk4"
import app from "ags/gtk4/app"
import { Accessor, For } from "ags"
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
} from "../services/state"
import { wifiEnabled } from "../services/network"
import { barHiddenForLock } from "../lockscreen/LockScreen"
import { settingsVisible, toggleSettingsModal } from "../settings/Settings"
import {
  mediaState,
  mediaPlayPause,
  mediaNext,
  mediaPrev,
} from "../services/media"

function BarMetric({
  icon,
  label,
  tooltip,
  cssClasses,
}: {
  icon: string
  label: Accessor<string>
  tooltip: Accessor<string>
  cssClasses: Accessor<string[]>
}) {
  return (
    <box spacing={4} valign={Gtk.Align.CENTER} tooltipText={tooltip}>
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
          cssClasses={["logo-btn"]}
          focusable={false}
          tooltipText="Aplicaciones"
          onClicked={() => execAsync(["rofi", "-show", "drun"]).catch(() => {})}
        >
          <image
            file={`${PROJECT_DIR}/assets/arch.svg`}
            pixelSize={16}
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
                  if (count === 0) return `Escritorio ${ws} · vacío`
                  const winWord = count === 1 ? "ventana" : "ventanas"
                  const suffix = apps.length > 0 ? ` (${apps.join(", ")})` : ""
                  return `Escritorio ${ws} · ${count} ${winWord}${suffix}`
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
          revealChild={mediaState((m) => m.hasPlayer)}
          transitionType={Gtk.RevealerTransitionType.SLIDE_RIGHT}
          transitionDuration={180}
        >
          <box spacing={8} valign={Gtk.Align.CENTER}>
            <box cssClasses={["bar-vsep"]} valign={Gtk.Align.CENTER} />
            <box
              spacing={6}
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
              <image
                file={`${ICONS_DIR}/music.svg`}
                pixelSize={14}
                valign={Gtk.Align.CENTER}
                cssClasses={mediaState((m) =>
                  m.status === "Playing"
                    ? ["stat-icon"]
                    : ["stat-icon", "dim-icon"],
                )}
              />
              <label
                cssClasses={mediaState((m) =>
                  m.status === "Playing"
                    ? ["media-bar-title"]
                    : ["media-bar-title", "paused"],
                )}
                ellipsize={Pango.EllipsizeMode.END}
                maxWidthChars={16}
                label={mediaState((m) => m.title)}
              />
              <label
                cssClasses={["media-bar-artist"]}
                visible={mediaState((m) => m.artist.length > 0)}
                ellipsize={Pango.EllipsizeMode.END}
                maxWidthChars={14}
                label={mediaState((m) => m.artist)}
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
            label={clockState((c) => c.time)}
          />
          <label
            cssClasses={["clock-date"]}
            label={clockState((c) => c.date)}
          />
        </box>
      </box>

      {/* 3. ISLA DERECHA: Métricas + mini-isla independiente de Ajustes */}
      <box $type="end" spacing={8} valign={Gtk.Align.CENTER}>
        <box
          cssClasses={["bar-island"]}
          spacing={14}
          valign={Gtk.Align.CENTER}
        >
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
            tooltip={state((s) => `CPU: ${s.cpu}%`)}
            cssClasses={state((s) => [
              "stat-val",
              ...(s.cpu >= 95 ? ["crit"] : s.cpu >= 80 ? ["warn"] : []),
            ])}
            label={state((s) => `${s.cpu}%`)}
          />
          <BarMetric
            icon="temp.svg"
            tooltip={state((s) => `Temperatura CPU: ${s.temp}°C`)}
            cssClasses={state((s) => [
              "stat-val",
              ...(s.temp >= 85 ? ["crit"] : s.temp >= 75 ? ["warn"] : []),
            ])}
            label={state((s) => `${s.temp}°`)}
          />
          <BarMetric
            icon="mem.svg"
            tooltip={state(
              (s) =>
                `Memoria: ${s.mem_used_gb.toFixed(1)} / ${s.mem_total_gb.toFixed(0)} GB (${s.mem_pct}%)`,
            )}
            cssClasses={state((s) => [
              "stat-val",
              ...(s.mem_pct >= 92 ? ["crit"] : s.mem_pct >= 80 ? ["warn"] : []),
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
                  ? `Batería: ${s.battery_pct}% (cargando)`
                  : `Batería: ${s.battery_pct}%`,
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
                ? "Audio silenciado (clic central: activar)"
                : `Volumen: ${v.vol}%`,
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
            tooltipText={state((s) => `Red: ${s.net_text}`)}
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

        <button
          valign={Gtk.Align.CENTER}
          tooltipText="Ajustes y energía (Super + ,)"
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
