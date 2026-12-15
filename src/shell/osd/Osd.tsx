import { tx } from "../../i18n"
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { ICONS_DIR } from "../../services/state"
import { osdState } from "../../services/settings"

export function Osd(monitor: Gdk.Monitor): Astal.Window {
  return (
    <window
      name="typetest-osd"
      namespace="typetest-osd"
      cssClasses={["TransparentWindow"]}
      gdkmonitor={monitor}
      exclusivity={Astal.Exclusivity.IGNORE}
      layer={Astal.Layer.OVERLAY}
      anchor={Astal.WindowAnchor.BOTTOM}
      marginBottom={52}
      visible={osdState((o) => o.visible)}
      $={(self: Astal.Window) => {
        app.add_window(self)
      }}
    >
      <box cssClasses={["osd-pill"]} spacing={10} valign={Gtk.Align.CENTER}>
        <image
          file={osdState((o) =>
            o.kind === "brightness"
              ? `${ICONS_DIR}/temp.svg`
              : `${ICONS_DIR}/vol.svg`,
          )}
          pixelSize={15}
          valign={Gtk.Align.CENTER}
          cssClasses={osdState((o) =>
            o.muted ? ["stat-icon", "dim-icon"] : ["stat-icon"],
          )}
        />
        <Gtk.ProgressBar
          cssClasses={osdState((o) =>
            o.muted ? ["osd-bar", "muted"] : ["osd-bar"],
          )}
          valign={Gtk.Align.CENTER}
          hexpand
          fraction={osdState((o) => (o.muted ? 0 : o.value / 100))}
        />
        <label
          cssClasses={["osd-val"]}
          xalign={1}
          label={osdState((o) =>
            o.muted
              ? "mute"
              : o.kind === "mic"
                ? tx("mic {0}%", o.value)
                : `${o.value}%`,
          )}
        />
      </box>
    </window>
  ) as Astal.Window
}
