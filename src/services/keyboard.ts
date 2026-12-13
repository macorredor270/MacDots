// Distribuciones de teclado: la del sistema (misma lógica que hyprland.lua)
// y todas las que ofrece XKB.
import GLib from "gi://GLib"
import { execAsync } from "ags/process"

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

export interface Layout {
  id: string
  name: string
}

/** Todas las distribuciones de XKB, con el nombre en el idioma actual. */
export function allLayouts(): Layout[] {
  const lst = leer("/usr/share/X11/xkb/rules/evdev.lst")
  const bloque = /^! layout[^\n]*\n([\s\S]*?)(?=^!)/m.exec(lst)?.[1] ?? ""
  return bloque
    .split("\n")
    .map((l) => /^\s+(\S+)\s+(.+)$/.exec(l))
    .filter((m): m is RegExpExecArray => m !== null && m[1] !== "custom")
    .map((m) => ({ id: m[1], name: GLib.dgettext("xkeyboard-config", m[2]) }))
    .sort((a, b) => a.name.localeCompare(b.name))
}

/** La distribución elegida, sin el inglés que se añade a las no latinas. */
export function mainLayout(kbLayout: string): string {
  return kbLayout.split(",").find((l) => l !== "us") ?? "us"
}

// Una distribución no latina sola no deja escribir la contraseña ni órdenes:
// se le antepone la inglesa y se alterna con Alt + Shift.
export async function withLatin(id: string): Promise<string> {
  try {
    const mapa = await execAsync(["xkbcli", "compile-keymap", "--layout", id])
    const tecla = /key <AC01>[\s\S]*?(?:symbols\[\w+\]\s*=\s*)?\[\s*(\w+)/.exec(mapa)
    return tecla && !/^[a-z]$/i.test(tecla[1]) ? `us,${id}` : id
  } catch {
    return id
  }
}
