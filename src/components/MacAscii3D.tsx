import GLib from "gi://GLib"
import { Gtk } from "ags/gtk4"
import { Accessor } from "ags"

/**
 * Geometría analítica pura de las letras "MAC" — idéntica 1:1 en
 * web/src/components/BootIntro.tsx, crates/instalador/src/main.rs y aquí.
 */
function inMac(x: number, y: number): boolean {
  if (Math.abs(y) > 0.52) return false

  // M : x ∈ [-1.50, -0.58]
  if (x >= -1.5 && x <= -0.58) {
    const lx = x + 1.04
    const alx = Math.abs(lx)
    if (alx >= 0.28 && alx <= 0.46) return true
    const vy = -0.52 + Math.max(0, 0.42 - alx) * 1.95
    if (Math.abs(y - vy) <= 0.13 && alx <= 0.38 && y <= 0.22) return true
    return false
  }

  // A : x ∈ [-0.38, 0.38]
  if (x >= -0.38 && x <= 0.38) {
    const lx = Math.abs(x)
    const t = (y + 0.52) / 1.04
    const outer = 0.09 + t * 0.3
    const inner = Math.max(0, outer - 0.16)
    if (lx <= outer && (lx >= inner || t < 0.16)) return true
    if (y >= 0.04 && y <= 0.2 && lx <= outer - 0.04) return true
    return false
  }

  // C : x ∈ [0.58, 1.48]
  if (x >= 0.58 && x <= 1.48) {
    const cx = x - 1.05
    const r = Math.sqrt(cx * cx * 1.15 + y * y)
    if (r >= 0.34 && r <= 0.52 && !(cx > 0.12 && Math.abs(y) < 0.23)) {
      return true
    }
  }

  return false
}

const W = 44
const H = 16

/**
 * Raycaster 3D unificado (1:1 con BootIntro.tsx y crates/instalador/src/main.rs).
 */
function sampleMac3D(
  angleY: number,
  tiltX: number,
  shimmer: number,
  out: Uint8Array,
): void {
  out.fill(0)
  const cosY = Math.cos(angleY)
  const sinY = Math.sin(angleY)
  const cosX = Math.cos(tiltX)
  const sinX = Math.sin(tiltX)

  const lx = -0.32
  const ly = -0.42
  const lz = 0.85
  const halfDepth = 0.18
  const camZ = 5.2
  const steps = 28

  for (let py = 0; py < H; py++) {
    const ny = ((py + 0.5) / H) * 2 - 1
    const rowOff = py * W
    for (let px = 0; px < W; px++) {
      const nx = ((px + 0.5) / W) * 2 - 1

      const rdX = nx * 1.78
      const rdY = ny * 0.72
      const rdZ = -camZ
      const rlen = Math.sqrt(rdX * rdX + rdY * rdY + rdZ * rdZ)
      const rdx = rdX / rlen
      const rdy = rdY / rlen
      const rdz = rdZ / rlen

      // Inversa X (-tiltX) luego Y (-angleY) para origen (0, 0, camZ)
      const oy1 = camZ * sinX
      const oz1 = camZ * cosX
      const ox2 = -oz1 * sinY
      const oz2 = oz1 * cosY

      const dy1 = rdy * cosX + rdz * sinX
      const dz1 = -rdy * sinX + rdz * cosX
      const dx2 = rdx * cosY - dz1 * sinY
      const dz2 = rdx * sinY + dz1 * cosY

      let tMin = 0
      let tMax = 10
      if (Math.abs(dz2) > 1e-6) {
        const t1 = (-halfDepth - oz2) / dz2
        const t2 = (halfDepth - oz2) / dz2
        tMin = t1 < t2 ? t1 : t2
        tMax = t1 > t2 ? t1 : t2
      } else if (Math.abs(oz2) > halfDepth) {
        continue
      }
      if (tMax < 0) continue
      const tStart = tMin > 0 ? tMin : 0
      const dt = (tMax - tStart) / steps

      let hit = false
      let hx = 0
      let hy = 0
      let hz = 0
      let isFace = false

      for (let s = 0; s <= steps; s++) {
        const t = tStart + dt * s
        hx = ox2 + dx2 * t
        hy = oy1 + dy1 * t
        hz = oz2 + dz2 * t
        if (inMac(hx, hy)) {
          isFace = s === 0 && Math.abs(Math.abs(hz) - halfDepth) < 0.03
          hit = true
          break
        }
      }
      if (!hit) continue

      let nlx = 0
      let nly = 0
      let nlz = 1
      if (isFace) {
        nlz = hz >= 0 ? 1 : -1
      } else {
        const eps = 0.025
        const gx = (inMac(hx - eps, hy) ? 1 : 0) - (inMac(hx + eps, hy) ? 1 : 0)
        const gy = (inMac(hx, hy - eps) ? 1 : 0) - (inMac(hx, hy + eps) ? 1 : 0)
        const gl = Math.sqrt(gx * gx + gy * gy)
        if (gl > 1e-4) {
          nlx = gx / gl
          nly = gy / gl
          nlz = 0
        }
      }

      const nx1 = nlx * cosY + nlz * sinY
      const nz1 = -nlx * sinY + nlz * cosY
      const ny2 = nly * cosX - nz1 * sinX
      const nz2 = nly * sinX + nz1 * cosX

      const diff = Math.max(0, nx1 * lx + ny2 * ly + nz2 * lz)
      const spec = Math.pow(diff, 5) * 0.35
      let sweep = 0
      if (shimmer > 0) {
        const dBand = Math.abs(hx + hy * 0.5 - (shimmer * 4.2 - 2.1))
        sweep = (1 - Math.min(1, dBand * 2.2)) * 0.25
      }

      const base = isFace
        ? 0.38 + diff * 0.54 + spec + sweep
        : 0.16 + diff * 0.38 + spec * 0.5
      const clamped = base < 0.14 ? 0.14 : base > 1 ? 1 : base
      const v = Math.round(clamped * 242)
      out[rowOff + px] = v > 24 ? v : 24
    }
  }
}

export interface MacAscii3DProps {
  /** Señal booleana: la animación solo corre cuando el modal está visible. */
  active: Accessor<boolean>
  /** Alto del lienzo en píxeles. */
  height?: number
  /** Subtítulo monoespaciado opcional bajo el logo. */
  subtitle?: string
  /** Girar 360° sin parar: milisegundos por vuelta (p. ej. 6000). */
  loop?: number
}

/**
 * Logo 3D moderno de MacDots unificado 1:1 con web/BootIntro.tsx y el instalador Rust:
 * rejilla limpia 44×16, giro 360° con ease-out cúbico (1100 ms), barrido metálico (260 ms)
 * y reposo estático nítido (0 % CPU al finalizar). Clic para repetir la animación.
 */
export function MacAscii3D({
  active,
  height = 132,
  subtitle,
  loop = 0,
}: MacAscii3DProps) {
  const buf = new Uint8Array(W * H)
  let areaRef: Gtk.DrawingArea | null = null
  let tickId: number | null = null
  let startMs = 0
  let settled = false

  const SPIN_MS = 1100
  const SHIMMER_MS = 260
  const TOTAL_MS = SPIN_MS + SHIMMER_MS

  const stopTick = () => {
    if (tickId !== null && areaRef) {
      areaRef.remove_tick_callback(tickId)
      tickId = null
    }
  }

  const startAnimation = () => {
    stopTick()
    settled = false
    startMs = GLib.get_monotonic_time() / 1000
    if (!areaRef) return
    areaRef.queue_draw()
    // add_tick_callback sincroniza cada frame al VSync / Hz nativo del monitor (75/120/144/240 Hz)
    tickId = areaRef.add_tick_callback((widget) => {
      if (!active.get()) {
        tickId = null
        return GLib.SOURCE_REMOVE
      }
      const elapsed = GLib.get_monotonic_time() / 1000 - startMs
      widget.queue_draw()
      if (!loop && elapsed >= TOTAL_MS) {
        settled = true
        tickId = null
        widget.queue_draw()
        return GLib.SOURCE_REMOVE
      }
      return GLib.SOURCE_CONTINUE
    })
  }

  const unsub = active.subscribe(() => {
    if (active.get()) startAnimation()
    else stopTick()
  })

  return (
    <Gtk.DrawingArea
      heightRequest={height}
      hexpand
      cssClasses={["mac-ascii-canvas"]}
      $={(a: Gtk.DrawingArea) => {
        areaRef = a
        if (active.get()) startAnimation()
        const click = new Gtk.GestureClick()
        click.connect("released", () => {
          if (active.get()) startAnimation()
        })
        a.add_controller(click)
        a.connect("destroy", () => {
          stopTick()
          unsub()
        })

        a.set_draw_func((_w, cr, w, h) => {
          const elapsed = settled
            ? TOTAL_MS
            : Math.max(0, GLib.get_monotonic_time() / 1000 - startMs)

          if (loop) {
            // Vuelta continua: primera vuelta con arranque suave y luego a velocidad fija.
            const turn = (elapsed % loop) / loop
            const angle = turn * Math.PI * 2
            const tilt = Math.sin(turn * Math.PI * 2) * 0.12
            sampleMac3D(angle, tilt, 0, buf)
          } else if (elapsed <= SPIN_MS) {
            const t = Math.min(1, elapsed / SPIN_MS)
            const eased = 1 - Math.pow(1 - t, 3) // arranca ya, sin saltos
            const angle = eased * Math.PI * 2
            const tilt = Math.sin(t * Math.PI) * 0.16
            sampleMac3D(angle, tilt, 0, buf)
          } else if (elapsed < TOTAL_MS) {
            const s = (elapsed - SPIN_MS) / SHIMMER_MS
            sampleMac3D(0, 0, s, buf)
          } else {
            sampleMac3D(0, 0, 0, buf)
          }

          const subReserve = subtitle ? 22 : 6
          const availH = Math.max(24, h - subReserve - 10)
          const availW = Math.max(80, w - 24)
          const cell = Math.max(3, Math.floor(Math.min(availW / W, availH / H)))
          const totalW = cell * W
          const totalH = cell * H
          const ox = Math.floor((w - totalW) / 2)
          const oy = Math.floor((h - subReserve - totalH) / 2) + 2
          const drawSize = cell - 1

          for (let py = 0; py < H; py++) {
            const rowOff = py * W
            const yPos = oy + py * cell
            for (let px = 0; px < W; px++) {
              const v = buf[rowOff + px]
              if (v === 0) continue
              const lum = v / 255
              cr.setSourceRGBA(lum, lum, lum, 1)
              cr.rectangle(ox + px * cell, yPos, drawSize, drawSize)
              cr.fill()
            }
          }

          if (subtitle) {
            cr.selectFontFace("JetBrainsMono Nerd Font", 0, 0)
            cr.setFontSize(11)
            const ext = cr.textExtents(subtitle)
            const tx = Math.floor((w - ext.width) / 2 - (ext.xBearing || 0))
            cr.setSourceRGBA(0.62, 0.62, 0.66, 0.9)
            cr.moveTo(tx, h - 7)
            cr.showText(subtitle)
          }
        })
      }}
    />
  )
}
