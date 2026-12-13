import GLib from "gi://GLib"
import Gtk from "gi://Gtk?version=4.0"
import Gdk from "gi://Gdk?version=4.0"
import { execAsync } from "ags/process"
import { PROJECT_DIR } from "./state"

let themeProvider: Gtk.CssProvider | null = null

export function reloadDynamicTheme() {
  const display = Gdk.Display.get_default()
  if (!display) return

  const cssPath = `${GLib.get_home_dir()}/.cache/typetest_theme.css`
  if (!GLib.file_test(cssPath, GLib.FileTest.EXISTS)) return

  if (!themeProvider) {
    themeProvider = new Gtk.CssProvider()
    Gtk.StyleContext.add_provider_for_display(
      display,
      themeProvider,
      Gtk.STYLE_PROVIDER_PRIORITY_USER,
    )
  }

  try {
    themeProvider.load_from_path(cssPath)
  } catch (e) {
    console.error("[typetest] reloadDynamicTheme:", String(e))
  }
}

// Las generaciones se encadenan y solo corre la del último fondo pedido:
// así un fondo anterior más lento nunca pisa al actual.
let themeQueue: Promise<void> = Promise.resolve()
let latestImage = ""

export function applyThemeFromWallpaper(imagePath: string): Promise<void> {
  latestImage = imagePath
  themeQueue = themeQueue.then(async () => {
    if (imagePath !== latestImage) return
    try {
      await execAsync([
        "python3",
        `${PROJECT_DIR}/scripts/extract_palette.py`,
        imagePath,
        "--apply",
      ])
      reloadDynamicTheme()
    } catch (e) {
      console.error("[typetest] tema dinámico:", String(e))
    }
  })
  return themeQueue
}

/** Al arrancar: el fondo puede haber cambiado sin la shell en marcha. */
export function syncThemeWithWallpaper() {
  reloadDynamicTheme()
  const cache = `${GLib.get_home_dir()}/.cache/fondo_current`
  if (!GLib.file_test(cache, GLib.FileTest.EXISTS)) return
  const [ok, bytes] = GLib.file_get_contents(cache)
  const path = ok ? new TextDecoder().decode(bytes).trim() : ""
  if (path && GLib.file_test(path, GLib.FileTest.IS_REGULAR)) {
    void applyThemeFromWallpaper(path)
  }
}
