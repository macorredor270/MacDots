import Pango from "gi://Pango"
import { Astal, Gtk, Gdk } from "ags/gtk4"
import app from "ags/gtk4/app"
import { Accessor } from "ags"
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
  toggleModule,
} from "./state"
import { wifiEnabled } from "./network"
import { barHiddenForLock } from "./LockScreen"
import { mediaState, mediaPlayPause, mediaNext, mediaPrev } from "./media"

function BarMetric({
  icon,
  label,
  cssClasses,
}: {
  icon: string
  label: Accessor<string>
  cssClasses: Accessor<string[]>
}) {
  return (
    <box spacing={5} valign={Gtk.Align.CENTER}>
      <image
        file={`${ICONS_DIR}/${icon}`}
        valign={Gtk.Align.CENTER}
        cssClasses={["stat-icon"]}
      />
      <label cssClasses={cssClasses} label={label} />
    </box>
  )
}

export function Bar(monitor: Gdk.Monitor): Astal.Window {
  const connector = monitor.get_connector() ?? ""
  let barWin!: Astal.Window

  ;<window
    name={`typetest-bar-${connector}`}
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
    <box
      cssClasses={barHiddenForLock((hidden) =>
        hidden ? ["bar-wrap", "bar-hidden"] : ["bar-wrap"],
      )}
    >
      <centerbox cssClasses={["bar-island"]} hexpand>
        {/* 1. Izquierda: Arch + workspaces 1-5 + extras 6-10 + media */}
        <box $type="start" spacing={10} valign={Gtk.Align.CENTER}>
          <button
            cssClasses={["logo-btn"]}
            focusable={false}
            tooltipText="Aplicaciones"
            onClicked={() =>
              execAsync(["rofi", "-show", "drun"]).catch(() => {})
            }
          >
            <image
              file={`${PROJECT_DIR}/assets/arch.svg`}
              pixelSize={13}
              cssClasses={["arch-logo-icon"]}
            />
          </button>
          <box cssClasses={["ws-list"]} spacing={4} valign={Gtk.Align.CENTER}>
            <Gtk.EventControllerScroll
              flags={Gtk.EventControllerScrollFlags.VERTICAL}
              onScroll={(_, __, dy) => {
                execAsync([CORE_BIN, "ws", dy < 0 ? "r-1" : "r+1"]).catch(
                  () => {},
                )
                return true
              }}
            />
            {[1, 2, 3, 4, 5].map((ws) => (
              <button
                focusable={false}
                cssClasses={["ws-btn"]}
                tooltipText={`Escritorio ${ws}`}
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
            ))}
            <button
              focusable={false}
              cssClasses={state((s) =>
                s.active_ws >= 6 && s.active_ws <= 10
                  ? ["ws-extra-btn", "active"]
                  : ["ws-extra-btn"],
              )}
              tooltipText="Escritorios 6–10"
              onClicked={() => toggleModule("ws-extra", connector)}
            >
              <box
                spacing={4}
                valign={Gtk.Align.CENTER}
                halign={Gtk.Align.CENTER}
              >
                {[0, 1, 2].map((idx) => (
                  <image
                    file={`${ICONS_DIR}/ws-dot-gold.svg`}
                    pixelSize={4}
                    valign={Gtk.Align.CENTER}
                    cssClasses={state((s) => {
                      const active = s.active_ws
                      if (active < 6 || active > 10)
                        return ["ws-gold-dot", "idle"]
                      const litIdx = active <= 7 ? 0 : active === 8 ? 1 : 2
                      return idx === litIdx
                        ? ["ws-gold-dot"]
                        : ["ws-gold-dot", "dim"]
                    })}
                  />
                ))}
              </box>
            </button>
          </box>

          {/* Reproductor activo (Spotify, navegador, mpv, etc.) */}
          <box
            spacing={7}
            valign={Gtk.Align.CENTER}
            visible={mediaState((m) => m.hasPlayer)}
            cssClasses={activeModule((m) =>
              m?.id === "media" && m.connector === connector
                ? ["bar-pill", "media-pill", "active"]
                : ["bar-pill", "media-pill"],
            )}
          >
            <Gtk.EventControllerMotion
              $={(ctrl: Gtk.EventControllerMotion) => {
                bindMotion(ctrl, (i) => onBarHover("media", i, connector))
              }}
            />
            <Gtk.GestureClick button={1} onPressed={() => mediaPlayPause()} />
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
              pixelSize={13}
              valign={Gtk.Align.CENTER}
              cssClasses={mediaState((m) =>
                m.status === "Playing"
                  ? ["stat-icon", "media-icon-playing"]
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
              maxWidthChars={18}
              label={mediaState((m) =>
                m.artist ? `${m.title} — ${m.artist}` : m.title,
              )}
            />
          </box>
        </box>

        {/* 2. Centro: Hora y fecha */}
        <box
          $type="center"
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

        {/* 3. Derecha: Sistema + Audio/Red */}
        <box $type="end" spacing={12} valign={Gtk.Align.CENTER}>
          <box
            spacing={12}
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
            <BarMetric
              icon="cpu.svg"
              cssClasses={state((s) => [
                "stat-val",
                ...(s.cpu >= 95 ? ["crit"] : s.cpu >= 80 ? ["warn"] : []),
              ])}
              label={state((s) => `${s.cpu}%`)}
            />
            <BarMetric
              icon="temp.svg"
              cssClasses={state((s) => [
                "stat-val",
                ...(s.temp >= 85 ? ["crit"] : s.temp >= 75 ? ["warn"] : []),
              ])}
              label={state((s) => `${s.temp}°`)}
            />
            <BarMetric
              icon="mem.svg"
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
          </box>

          <box
            spacing={12}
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
            <Gtk.GestureClick button={2} onPressed={() => toggleMuteLive()} />
            <Gtk.EventControllerScroll
              flags={Gtk.EventControllerScrollFlags.VERTICAL}
              onScroll={(_, __, dy) => {
                stepVolumeLive(dy < 0 ? 5 : -5)
                return true
              }}
            />
            <box spacing={5} valign={Gtk.Align.CENTER}>
              <image
                file={`${ICONS_DIR}/vol.svg`}
                valign={Gtk.Align.CENTER}
                cssClasses={volState((v) =>
                  v.muted ? ["stat-icon", "dim-icon"] : ["stat-icon"],
                )}
              />
              <label
                cssClasses={volState((v) =>
                  v.muted ? ["stat-val", "vol", "muted"] : ["stat-val", "vol"],
                )}
                label={volState((v) => (v.muted ? "mute" : `${v.vol}%`))}
              />
            </box>
            <box spacing={4} valign={Gtk.Align.CENTER}>
              <image
                file={`${ICONS_DIR}/wifi.svg`}
                valign={Gtk.Align.CENTER}
                cssClasses={wifiEnabled((on) =>
                  on ? ["stat-icon"] : ["stat-icon", "dim-icon"],
                )}
              />
              <label
                cssClasses={["stat-val", "net"]}
                xalign={0}
                label={state((s) => s.net_text)}
              />
            </box>
          </box>
        </box>
      </centerbox>
    </box>
  </window>

  return barWin
}
