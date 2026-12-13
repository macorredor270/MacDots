// Convierte la salida del actualizador en pasos. Sin GTK: se puede probar aparte.

export type StepState = "run" | "ok" | "warn" | "err"

export interface Step {
  id: number
  title: string
  state: StepState
  done: number // comprobaciones correctas
  notes: { text: string; bad: boolean }[]
}

export interface Progress {
  steps: Step[]
  activity: string
  totals: { ok: number; warn: number; fail: number } | null
  blank: boolean // la línea anterior estaba vacía: un título de fase la lleva delante
}

// Fases que suele recorrer el instalador, para la barra de progreso.
const EXPECTED = 16

export function start(title: string): Progress {
  return { steps: [{ id: 0, title, state: "run", done: 0, notes: [] }], activity: "", totals: null, blank: false }
}

const closed = (s: Step): Step => (s.state === "run" ? { ...s, state: "ok" } : s)

export function finish(p: Progress, failed: boolean): Progress {
  const steps = p.steps.map(closed)
  if (failed && steps.length) steps[steps.length - 1] = { ...steps[steps.length - 1], state: "err" }
  return { ...p, steps, activity: "" }
}

export function fraction(p: Progress, running: boolean): number {
  return running ? Math.min(0.95, p.steps.length / EXPECTED) : 1
}

export function feed(p: Progress, raw: string): Progress {
  const line = raw.trim()
  if (!line) return { ...p, blank: true }
  const next: Progress = { ...p, blank: false }

  const totals = line.match(/^(\d+) ok - (\d+) avisos - (\d+) fallos/)
  if (totals) return { ...next, totals: { ok: +totals[1], warn: +totals[2], fail: +totals[3] } }
  if (/^(> )?(MAC - |Resumen:|Registro:)/.test(line)) return { ...next, activity: "" }

  const title = line.match(/^(?:>|◆)\s+(.+)$/)
  if (title && p.blank) {
    const steps = p.steps.map(closed)
    steps.push({ id: steps.length, title: title[1], state: "run", done: 0, notes: [] })
    return { ...next, steps, activity: "" }
  }

  const steps = [...p.steps]
  const step = steps.length ? { ...steps[steps.length - 1] } : null
  const mark = line.match(/^(OK|AVISO|FALLO|✓|⚠|✗)\s+(.+)$/)
  const text = (mark ? mark[2] : line).replace(/^(?:>|◆|-|·|│|\$|\[sim\])\s*/, "")
  if (step && mark) {
    if (mark[1] === "OK" || mark[1] === "✓") step.done++
    else {
      const bad = mark[1] === "FALLO" || mark[1] === "✗"
      step.state = bad || step.state === "err" ? "err" : "warn"
      step.notes = [...step.notes, { text, bad }]
    }
    steps[steps.length - 1] = step
  }
  return { ...next, steps, activity: text }
}
