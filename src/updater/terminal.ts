// Terminal de verdad para la actualización: se puede escribir, desplazarse y
// contestar a sudo. La salida va además a un archivo, de donde salen los pasos.
// Si el equipo aún no tiene vte4, el actualizador sigue como antes.
import GLib from "gi://GLib"
import Gdk from "gi://Gdk?version=4.0"
import { Gtk } from "ags/gtk4"
import { execAsync } from "ags/process"

let Vte: any = null
import("gi://Vte?version=3.91" as string)
  .then((m: any) => (Vte = m.default))
  .catch(() => {})

export const hasTerminal = () => !!Vte

// $1 proyecto, $2 registro, $3 código de salida. Al acabar queda una shell limpia.
const SCRIPT = `
{ env DOTFILES_REPO="$1" NO_COLOR=1 MACDOTS_NONINTERACTIVE=1 MACDOTS_GUI=1 \\
    GIT_TERMINAL_PROMPT=0 GIT_SSH_COMMAND='ssh -o BatchMode=yes' \\
    sh "$1/actualizar.sh" </dev/null 2>&1; echo $? >"$3"; } | tee "$2"
cd "$1" && exec "\${SHELL:-/bin/sh}" -i
`

// Lo que sudo (u otro) escribe cuando espera una contraseña.
const PROMPT = /(\[sudo[^\]]*\]|password|contraseña|passphrase)[^\n]*[:：]\s*$/i

const color = (value: string) => {
  const rgba = new Gdk.RGBA()
  rgba.parse(value)
  return rgba
}

export function createTerminal(onPrompt: () => void) {
  const term = new Vte.Terminal({
    hexpand: true,
    vexpand: true,
    scrollback_lines: 5000,
    scroll_on_output: false,
    scroll_on_keystroke: true,
  })
  term.set_colors(color("#d4d4d8"), color("rgba(0,0,0,0)"), null)
  term.set_clear_background(false)

  // Copiar y pegar como en cualquier terminal.
  const keys = new Gtk.EventControllerKey()
  keys.set_propagation_phase(Gtk.PropagationPhase.CAPTURE)
  keys.connect("key-pressed", (_c, key, _code, state) => {
    const both = Gdk.ModifierType.CONTROL_MASK | Gdk.ModifierType.SHIFT_MASK
    if ((state & both) !== both) return false
    if (key === Gdk.KEY_C) term.copy_clipboard_format(Vte.Format.TEXT)
    else if (key === Gdk.KEY_V) term.paste_clipboard()
    else return false
    return true
  })
  term.add_controller(keys)

  let waiting = false
  term.connect("contents-changed", () => {
    const shown: string = term.get_text_format(Vte.Format.TEXT) ?? ""
    const last = shown.trimEnd().split("\n").pop() ?? ""
    const asks = PROMPT.test(last)
    if (asks && !waiting) onPrompt()
    waiting = asks
  })
  return term
}

let shellPid = 0

export function runInTerminal(term: any, project: string, onLine: (line: string) => void, onExit: (code: number) => void) {
  // La shell que quedó de la vez anterior.
  if (shellPid > 0) void execAsync(["kill", "-HUP", "--", `-${shellPid}`]).catch(() => {})
  shellPid = 0
  term.reset(true, true)

  const dir = `${GLib.get_user_runtime_dir()}/macdots`
  GLib.mkdir_with_parents(dir, 0o700)
  const log = `${dir}/actualizar.log`
  const status = `${dir}/actualizar.estado`
  GLib.unlink(status)
  GLib.file_set_contents(log, "")

  term.spawn_async(
    Vte.PtyFlags.DEFAULT,
    project,
    ["/bin/sh", "-c", SCRIPT, "macdots", project, log, status],
    null,
    GLib.SpawnFlags.DEFAULT,
    null,
    -1,
    null,
    (_t: unknown, pid: number) => (shellPid = pid),
  )

  let seen = 0
  const decoder = new TextDecoder()
  // Solo líneas completas: cortar a mitad de una podría partir una letra.
  const emit = (bytes: Uint8Array, end: number) => {
    if (end <= seen) return
    decoder.decode(bytes.slice(seen, end)).replace(/\n$/, "").split("\n").forEach(onLine)
    seen = end
  }
  GLib.timeout_add(GLib.PRIORITY_DEFAULT, 150, () => {
    // El estado se mira antes de leer: así no se pierde el final del registro.
    const done = GLib.file_test(status, GLib.FileTest.EXISTS)
    let bytes: Uint8Array = new Uint8Array()
    try {
      bytes = GLib.file_get_contents(log)[1] ?? bytes
    } catch {}
    emit(bytes, bytes.lastIndexOf(10) + 1)
    let code = ""
    if (done) {
      try {
        code = decoder.decode(GLib.file_get_contents(status)[1] ?? new Uint8Array()).trim()
      } catch {}
    }
    if (!code) return GLib.SOURCE_CONTINUE
    emit(bytes, bytes.length)
    onExit(Number(code))
    return GLib.SOURCE_REMOVE
  })
}
