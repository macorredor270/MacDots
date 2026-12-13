// Traducción de la interfaz. La clave es el texto en español; i18n/ui.jsonl
// tiene una fila por texto, con las columnas en el orden de LANGS.
import GLib from "gi://GLib"
import { execAsync } from "ags/process"

export const LANGS = [
  ["es", "Español"],
  ["en", "English"],
  ["pt", "Português"],
  ["fr", "Français"],
  ["de", "Deutsch"],
  ["it", "Italiano"],
  ["ru", "Русский"],
  ["pl", "Polski"],
  ["tr", "Türkçe"],
  ["zh", "中文"],
  ["ja", "日本語"],
  ["ko", "한국어"],
] as const

export type Lang = (typeof LANGS)[number][0]

// No se importa state.ts: arrancaría shell-core antes de tiempo.
const DIR = GLib.getenv("MACDOTS_DIR") || SRC
export const LANG_FILE = `${GLib.get_user_config_dir()}/macdots/idioma`

// gettext (nombres de teclados, diálogos de GTK) y Pango (glifos CJK)
const LOCALES: Record<Lang, string> = {
  es: "es", en: "en", pt: "pt_BR:pt", fr: "fr", de: "de", it: "it",
  ru: "ru", pl: "pl", tr: "tr", zh: "zh_CN", ja: "ja", ko: "ko",
}

function read(path: string): string {
  try {
    const [, data] = GLib.file_get_contents(path)
    return new TextDecoder().decode(data)
  } catch {
    return ""
  }
}

const isLang = (s: string): s is Lang => LANGS.some(([id]) => id === s)

// Lo elegido en Ajustes; si no, el idioma del sistema.
function detect(): Lang {
  const chosen = read(LANG_FILE).trim()
  if (isLang(chosen)) return chosen
  const system = (
    GLib.getenv("LC_ALL") ||
    GLib.getenv("LC_MESSAGES") ||
    GLib.getenv("LANG") ||
    ""
  ).slice(0, 2)
  return isLang(system) ? system : "en"
}

export const lang: Lang = detect()
GLib.setenv("LANGUAGE", LOCALES[lang], true)
GLib.setenv("PANGO_LANGUAGE", LOCALES[lang].split(":")[0].replace("_", "-"), true)

const table = new Map<string, string>()
if (lang !== "es") {
  const column = LANGS.findIndex(([id]) => id === lang)
  for (const line of read(`${DIR}/i18n/ui.jsonl`).split("\n")) {
    if (!line.startsWith("[")) continue
    try {
      const row = JSON.parse(line) as string[]
      if (row[column]) table.set(row[0], row[column])
    } catch {
      console.error(`[typetest] i18n: línea ilegible: ${line}`)
    }
  }
}

/** Texto en el idioma actual. `{0}`, `{1}`… se sustituyen por `args`. */
export function tx(es: string, ...args: unknown[]): string {
  // "mar|martes": lo que sigue a la barra distingue textos iguales; no se ve.
  const text = table.get(es) ?? es.split("|")[0]
  if (args.length === 0) return text
  return text.replace(/\{(\d)\}/g, (_, i) => String(args[Number(i)] ?? ""))
}

/** Guarda el idioma y reinicia la shell: los textos se crean al arrancar. */
export function setLang(id: Lang) {
  if (id === lang) return
  GLib.mkdir_with_parents(`${GLib.get_user_config_dir()}/macdots`, 0o755)
  GLib.file_set_contents(LANG_FILE, `${id}\n`)
  restartShell()
}

export function restartShell() {
  const log = `${GLib.get_home_dir()}/.local/state/typetest/shell.log`
  execAsync([
    "setsid", "-f", "sh", "-c",
    'exec >>"$2" 2>&1; ags quit -i typetest; sleep 1; exec "$1/scripts/macdots-shell"',
    "sh", DIR, log,
  ]).catch((e) => console.error(`[typetest] reinicio: ${e}`))
}
