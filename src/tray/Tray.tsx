// Bandeja del sistema (AstalTray). Sin la biblioteca la isla no aparece.
import { Gtk } from "ags/gtk4"
import { For, createState } from "ags"

const [items, setItems] = createState<any[]>([])
let started = false

export async function initTray() {
  if (started) return
  started = true
  try {
    const lib = (await import("gi://AstalTray" as string)).default
    const tray = lib.get_default()
    const refresh = () =>
      setItems(Array.from((tray.get_items?.() ?? tray.items ?? []) as any[]))
    tray.connect("item-added", refresh)
    tray.connect("item-removed", refresh)
    refresh()
  } catch {
    // sin libastal-tray instalada
  }
}

function TrayItem({ item }: { item: any }) {
  return (
    <menubutton
      cssClasses={["tray-btn"]}
      tooltipText={item.tooltip_text || item.title || ""}
      $={(self: Gtk.MenuButton) => {
        const sync = () => {
          self.set_menu_model(item.menu_model ?? null)
          self.insert_action_group("dbusmenu", item.action_group ?? null)
        }
        sync()
        item.connect("notify::menu-model", sync)
        item.connect("notify::action-group", sync)
        self.connect("notify::active", () => {
          if (self.active) item.about_to_show()
        })
      }}
    >
      <Gtk.GestureClick button={2} onPressed={() => item.secondary_activate(0, 0)} />
      <image
        pixelSize={14}
        $={(img: Gtk.Image) => {
          const sync = () => {
            if (item.gicon) img.set_from_gicon(item.gicon)
          }
          sync()
          item.connect("notify::gicon", sync)
        }}
      />
    </menubutton>
  )
}

export function TrayIsland() {
  return (
    <box
      cssClasses={["bar-island"]}
      spacing={6}
      valign={Gtk.Align.CENTER}
      visible={items((i) => i.length > 0)}
    >
      <For each={items}>{(item: any) => <TrayItem item={item} />}</For>
    </box>
  )
}
