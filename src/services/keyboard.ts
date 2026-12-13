// Distribución de teclado del sistema (misma lógica que hyprland.lua).
import GLib from "gi://GLib"

function leer(ruta: string): string {
  try {
    const [ok, bytes] = GLib.file_get_contents(ruta)
    return ok ? new TextDecoder().decode(bytes) : ""
  } catch {
    return ""
  }
}

const ALIAS: Record<string, string> = {
  la: "latam",
  uk: "gb",
  cf: "ca",
  sg: "ch",
  sv: "se",
  dvorak: "us",
  colemak: "us",
}

export function systemLayout(): string {
  const vconsole = leer("/etc/vconsole.conf")
  const xorg = leer("/etc/X11/xorg.conf.d/00-keyboard.conf")
  const xkb =
    /^XKBLAYOUT="?([\w,-]+)/m.exec(vconsole)?.[1] ??
    /"XkbLayout"\s+"([\w,-]+)"/.exec(xorg)?.[1]
  if (xkb) return xkb
  const mapa = /^KEYMAP="?([a-z]+)/m.exec(vconsole)?.[1] ?? "us"
  return ALIAS[mapa] ?? mapa
}
