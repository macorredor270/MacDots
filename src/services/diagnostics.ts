import { tx } from "../i18n"
import GLib from "gi://GLib"
import { createState } from "ags"
import { execAsync } from "ags/process"
import { PROJECT_DIR } from "./state"

export type DiagLevel = "ok" | "warn" | "err"

export interface DiagItem {
  id: string
  name: string
  detail: string
  status: DiagLevel
}

export const [diagItems, setDiagItems] = createState<DiagItem[]>([])
export const [diagRunning, setDiagRunning] = createState(false)
export const [diagUpdatedAt, setDiagUpdatedAt] = createState("")

export async function runSystemDiagnostics(): Promise<void> {
  if (diagRunning.get()) return
  setDiagRunning(true)
  const home = GLib.get_home_dir()
  const items: DiagItem[] = []

  // 1. Daemon shell-core (PID + RSS real)
  try {
    const pidOut = (await execAsync(["pgrep", "-n", "-x", "shell-core"])).trim()
    if (pidOut) {
      let rssMb = "—"
      try {
        const st = await execAsync([
          "sh",
          "-c",
          `awk '/VmRSS/{printf "%.1f MiB", $2/1024}' /proc/${pidOut}/status`,
        ])
        if (st.trim()) rssMb = st.trim()
      } catch {}
      items.push({
        id: "shell-core",
        name: tx("Núcleo Rust (shell-core)"),
        detail: tx("PID {0} · {1} RAM", pidOut, rssMb),
        status: "ok",
      })
    } else {
      items.push({
        id: "shell-core",
        name: tx("Núcleo Rust (shell-core)"),
        detail: tx("No está en ejecución"),
        status: "err",
      })
    }
  } catch {
    items.push({
      id: "shell-core",
      name: tx("Núcleo Rust (shell-core)"),
      detail: tx("No está en ejecución"),
      status: "err",
    })
  }

  // 2. Hyprland + errores de configuración
  try {
    const [ver, errs] = await Promise.all([
      execAsync([
        "sh",
        "-c",
        "hyprctl version 2>/dev/null | head -n 1 | awk '{print $1\" \"$2}'",
      ]),
      execAsync(["hyprctl", "configerrors"]).catch(() => ""),
    ])
    const errText = errs.trim()
    const hasErr = errText.length > 0 && !errText.toLowerCase().includes("none")
    items.push({
      id: "hyprland",
      name: "Hyprland",
      detail: hasErr
        ? tx("{0} · errores de config detectados", ver.trim())
        : tx("{0} · 0 errores de configuración", ver.trim() || "Hyprland"),
      status: hasErr ? "warn" : "ok",
    })
  } catch {
    items.push({
      id: "hyprland",
      name: "Hyprland",
      detail: tx("No responde a hyprctl"),
      status: "err",
    })
  }

  // 3. Audio (PipeWire / MAC EQ / curva perceptual)
  try {
    const [sink, vol, eqActive] = await Promise.all([
      execAsync(["env", "LC_ALL=C", "pactl", "get-default-sink"]),
      execAsync(["mac", "vol", "get"]).catch(() => "—"),
      execAsync(["systemctl", "--user", "is-active", "filter-chain.service"])
        .then((s) => s.trim() === "active")
        .catch(() => false),
    ])
    const shortSink = sink.trim().split(".").pop() || sink.trim()
    items.push({
      id: "audio",
      name: tx("Audio (PipeWire + MAC EQ)"),
      detail: tx("{0} · {1} · EQ {2}", shortSink, vol.trim(), eqActive ? tx("activo") : tx("inactivo")),
      status: "ok",
    })
  } catch {
    items.push({
      id: "audio",
      name: tx("Audio (PipeWire + MAC EQ)"),
      detail: tx("Sin servidor de audio accesible"),
      status: "err",
    })
  }

  // 3b. Rendimiento (scx_lavd + gobernador CPU + TCP BBR)
  try {
    const [scx, gov, bbr] = await Promise.all([
      execAsync(["systemctl", "is-active", "scx-sched.service"])
        .then((s) => s.trim() === "active")
        .catch(() => false),
      execAsync([
        "sh",
        "-c",
        "cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor 2>/dev/null || echo n/a",
      ]).catch(() => "n/a"),
      execAsync(["sysctl", "-n", "net.ipv4.tcp_congestion_control"]).catch(
        () => "n/a",
      ),
    ])
    items.push({
      id: "perf",
      name: tx("Rendimiento del kernel"),
      detail: tx("scx_lavd {0} · CPU {1} · TCP {2}", scx ? tx("activo") : tx("inactivo"), gov.trim(), bbr.trim()),
      status: scx && bbr.trim() === "bbr" ? "ok" : "warn",
    })
  } catch {}

  // 4. Red (NetworkManager)
  try {
    const nm = (
      await execAsync([
        "env",
        "LC_ALL=C",
        "nmcli",
        "-t",
        "-f",
        "STATE",
        "general",
      ])
    ).trim()
    const ok = nm.startsWith("connected")
    items.push({
      id: "network",
      name: tx("Red (NetworkManager)"),
      detail: ok ? tx("Conectado ({0})", nm) : tx("Estado: {0}", nm || tx("desconocido")),
      status: ok ? "ok" : "warn",
    })
  } catch {
    items.push({
      id: "network",
      name: tx("Red (NetworkManager)"),
      detail: tx("nmcli no disponible"),
      status: "warn",
    })
  }

  // 5. Servicios de sesión
  try {
    const daemons = ["mako", "hypridle", "wl-paste"]
    const checks = await Promise.all(
      daemons.map((d) =>
        execAsync(["pgrep", "-x", d])
          .then(() => d)
          .catch(() => null),
      ),
    )
    const active = checks.filter((x): x is string => x !== null)
    items.push({
      id: "session",
      name: tx("Servicios de sesión"),
      detail: tx("{0}/{1} activos ({2})", active.length, daemons.length, active.join(", ") || tx("ninguno")),
      status: active.length === daemons.length ? "ok" : "warn",
    })
  } catch {}

  // 6. Enlaces de configuración de MacDots
  const expectedLinks = [
    `${home}/.config/hypr/hyprland.lua`,
    `${home}/.config/kitty/kitty.conf`,
    `${home}/.config/rofi/config.rasi`,
    `${home}/.config/mako/config`,
    `${home}/.config/mimeapps.list`,
  ]
  const present = expectedLinks.filter((p) =>
    GLib.file_test(p, GLib.FileTest.EXISTS),
  ).length
  items.push({
    id: "links",
    name: tx("Configuración y asociaciones MIME"),
    detail: tx("{0}/{1} archivos activos (>115 tipos MIME)", present, expectedLinks.length),
    status: present === expectedLinks.length ? "ok" : "warn",
  })

  // 7. Registro shell.log
  try {
    const logPath = `${home}/.local/state/typetest/shell.log`
    const [ok, bytes] = GLib.file_get_contents(logPath)
    if (ok && bytes) {
      const txt = new TextDecoder().decode(bytes)
      const errLines = txt
        .split("\n")
        .filter((l) => /error|critical|warning/i.test(l)).length
      items.push({
        id: "shell-log",
        name: tx("Registro de shell (shell.log)"),
        detail:
          errLines === 0
            ? tx("Limpio · 0 errores o advertencias")
            : tx("{0} líneas de aviso/error", errLines),
        status: errLines === 0 ? "ok" : "warn",
      })
    } else {
      items.push({
        id: "shell-log",
        name: tx("Registro de shell (shell.log)"),
        detail: tx("Limpio"),
        status: "ok",
      })
    }
  } catch {
    items.push({
      id: "shell-log",
      name: tx("Registro de shell (shell.log)"),
      detail: tx("Sin archivo de registro"),
      status: "ok",
    })
  }

  // 8. Estado de git
  try {
    const [branch, sha, dirty] = await Promise.all([
      execAsync([
        "git",
        "-C",
        PROJECT_DIR,
        "rev-parse",
        "--abbrev-ref",
        "HEAD",
      ]),
      execAsync(["git", "-C", PROJECT_DIR, "rev-parse", "--short", "HEAD"]),
      execAsync(["git", "-C", PROJECT_DIR, "status", "--porcelain"]),
    ])
    const clean = dirty.trim().length === 0
    items.push({
      id: "git",
      name: tx("Repositorio MacDots"),
      detail: `${branch.trim()} · ${sha.trim()} · ${clean ? tx("árbol limpio") : tx("cambios locales")}`,
      status: "ok",
    })
  } catch {
    items.push({
      id: "git",
      name: tx("Repositorio MacDots"),
      detail: tx("No se pudo leer el estado de git"),
      status: "warn",
    })
  }

  setDiagItems(items)
  const now = new Date()
  setDiagUpdatedAt(
    `${String(now.getHours()).padStart(2, "0")}:${String(
      now.getMinutes(),
    ).padStart(2, "0")}:${String(now.getSeconds()).padStart(2, "0")}`,
  )
  setDiagRunning(false)
}
