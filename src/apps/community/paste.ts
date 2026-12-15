// Pegar archivos e imágenes del portapapeles en el chat (Ctrl+V, Mayús+Insertar o el
// «Pegar» del menú). Si lo copiado es solo texto, no se toca: lo pega el cuadro como siempre.
import GLib from "gi://GLib"
import Gio from "gi://Gio"
import { Gdk } from "ags/gtk4"
import { sendFile, status } from "../../services/community"

function stamp(): string {
  return GLib.DateTime.new_now_local().format("%Y%m%d-%H%M%S") ?? String(Date.now())
}

/** Devuelve true si había archivos o una imagen y se han mandado a enviar (el pegado normal se cancela). */
export function pasteAttachments(to: string): boolean {
  if (status.get() !== "conectado") return false
  const clip = Gdk.Display.get_default()?.get_clipboard()
  if (!clip) return false
  const formats = clip.get_formats()

  // Archivos copiados en el gestor de archivos (también Dolphin, Thunar…).
  if (formats.contain_gtype(Gdk.FileList.$gtype)) {
    clip.read_value_async(Gdk.FileList.$gtype, GLib.PRIORITY_DEFAULT, null, (_c, res) => {
      try {
        const list = clip.read_value_finish(res) as unknown as Gdk.FileList
        for (const f of list.get_files() as Gio.File[]) {
          const path = f.get_path()
          if (path) void sendFile(to, path)
        }
      } catch {
        // el portapapeles cambió mientras se leía
      }
    })
    return true
  }

  // Una imagen: captura de pantalla, «copiar imagen» del navegador…
  if (formats.contain_gtype(Gdk.Texture.$gtype)) {
    clip.read_texture_async(null, (_c, res) => {
      let path = ""
      try {
        const texture = clip.read_texture_finish(res)
        if (!texture) return
        const dir = `${GLib.get_user_cache_dir()}/macdots/pegado`
        GLib.mkdir_with_parents(dir, 0o700)
        path = `${dir}/imagen-${stamp()}.png`
        texture.save_to_png(path)
        void sendFile(to, path).finally(() => {
          if (GLib.file_test(path, GLib.FileTest.EXISTS)) GLib.unlink(path)
        })
      } catch {
        if (path && GLib.file_test(path, GLib.FileTest.EXISTS)) GLib.unlink(path)
      }
    })
    return true
  }
  return false
}
