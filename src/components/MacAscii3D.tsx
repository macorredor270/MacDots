import GLib from "gi://GLib"
import { Gtk } from "ags/gtk4"
import { Accessor } from "ags"

/**
 * Geometría analítica pura de las letras "MAC" — port exacto del instalador Rust
 * (crates/instalador/src/main.rs), sin aliasing de bitmap a ningún ángulo.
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

/**
 * Raycaster 3D del sólido extruido "MAC" con perspectiva real, normales de cara/canto
 * y sombreado metálico monocromo (Geist).
 */
function sampleMac3D(
  angleY: number,
  tiltX: number,
  shimmer: number,
  w: number,
  h: number,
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
  const steps = 20

  for (let py = 0; py < h; py++) {
    const ny = ((py + 0.5) / h) * 2 - 1
    const rowOff = py * w
    for (let px = 0; px < w; px++) {
      const nx = ((px + 0.5) / w) * 2 - 1

      const rdX = nx * 1.78
      const rdY = ny * 0.72
      const rdZ = -camZ
      const rlen = Math.sqrt(rdX * rdX + rdY * rdY + rdZ * rdZ)
      const rdx = rdX / rlen
      const rdy = rdY / rlen
      const rdz = rdZ / rlen

      // Inversa de rotación para origen (0, 0, camZ)
      const oy1 = camZ * sinX
      const oz1 = camZ * cosX
      const ox = -oz1 * sinY
      const oy = oy1
      const oz = oz1 * cosY

      // Inversa de rotación para dirección
      const dy1 = rdy * cosX + rdz * sinX
      const dz1 = -rdy * sinX + rdz * cosX
      const dx = rdx * cosY - dz1 * sinY
      const dy = dy1
      const dz = rdx * sinY + dz1 * cosY

      let tMin: number
      let tMax: number
      if (Math.abs(dz) > 1e-6) {
        const t1 = (-halfDepth - oz) / dz
        const t2 = (halfDepth - oz) / dz
        tMin = t1 < t2 ? t1 : t2
        tMax = t1 > t2 ? t1 : t2
      } else if (Math.abs(oz) <= halfDepth) {
        tMin = 0
        tMax = 10
      } else {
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
        hx = ox + dx * t
        hy = oy + dy * t
        hz = oz + dz * t
        if (inMac(hx, hy)) {
          isFace = s === 0 && Math.abs(Math.abs(hz) - halfDepth) < 0.035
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
        const eps = 0.028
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
  /** Señal booleana: la animación solo consume CPU cuando es true. */
  active: Accessor<boolean>
  /** Alto del lienzo en píxeles (ancho se adapta con hexpand). */
  height?: number
  /** Columnas de la rejilla ASCII (default 54). */
  cols?: number
  /** Filas de sub-píxeles (default 20). */
  rows?: number
  /** Mantener un balanceo 3D sutil tras el giro inicial (default true). */
  idleOrbit?: boolean
  /** Subtítulo monoespaciado opcional bajo el logo. */
  subtitle?: string
}

/**
 * Logo 3D ASCII interactivo de MacDots (raycast analítico + bloques crisp estilo terminal).
 * Clic sobre el lienzo dispara un giro 3D completo.
 */
export function MacAscii3D({
  active,
  height = 128,
  cols = 54,
  rows = 20,
  idleOrbit = true,
  subtitle,
}: MacAscii3DProps) {
  const buf = new Uint8Array(cols * rows)
  let areaRef: Gtk.DrawingArea | null = null
  let timerId: number | null = null
  let frame = 0
  let introSpin = true
  let introFrame = 0

  const stopTimer = () => {
    if (timerId !== null) {
      GLib.source_remove(timerId)
      timerId = null
    }
  }

  const startTimer = () => {
    if (timerId !== null) return
    introSpin = true
    introFrame = 0
    frame = 0
    timerId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 33, () => {
      if (!active.get()) {
        timerId = null
        return GLib.SOURCE_REMOVE
      }
      frame++
      if (introSpin) {
        introFrame++
        if (introFrame >= 46) {
          introSpin = false
          frame = 0
        }
      }
      areaRef?.queue_draw()
      return GLib.SOURCE_CONTINUE
    })
  }

  // Escuchar cambios de visibilidad para pausar completamente cuando no se ve
  const unsub = active.subscribe(() => {
    if (active.get()) startTimer()
    else stopTimer()
  })
  if (active.get()) startTimer()

  const triggerSpin = () => {
    introSpin = true
    introFrame = 0
    if (active.get() && timerId === null) startTimer()
  }

  const area = (
    <Gtk.DrawingArea
      heightRequest={height}
      hexpand
      cssClasses={["mac-ascii-canvas"]}
      $={(a: Gtk.DrawingArea) => {
        areaRef = a
        const click = new Gtk.GestureClick()
        click.connect("released", () => triggerSpin())
        a.add_controller(click)
        a.connect("destroy", () => {
          stopTimer()
          unsub()
        })

        a.set_draw_func((_w, cr, w, h) => {
          let angleY = 0
          let tiltX = 0.08
          let shimmer = 0

          if (introSpin) {
            const t = Math.min(1, introFrame / 45)
            // Ease-out cúbico para asentamiento limpio
            const eased = 1 - Math.pow(1 - t, 3)
            angleY = (1 - eased) * Math.PI * 2
            tiltX = 0.16 * Math.sin(t * Math.PI) + 0.05
            shimmer = t > 0.62 ? (t - 0.62) / 0.38 : 0
          } else if (idleOrbit) {
            angleY = Math.sin(frame * 0.028) * 0.24
            tiltX = 0.05 + Math.cos(frame * 0.02) * 0.05
            const cyc = frame % 160
            shimmer = cyc > 125 ? (cyc - 125) / 35 : 0
          }

          sampleMac3D(angleY, tiltX, shimmer, cols, rows, buf)

          // Rejilla sutil de fondo tipo terminal técnica
          cr.setSourceRGBA(1, 1, 1, 0.025)
          cr.setLineWidth(1)
          const gridStep = 14
          for (let gx = gridStep; gx < w; gx += gridStep) {
            cr.moveTo(gx + 0.5, 0)
            cr.lineTo(gx + 0.5, h)
          }
          for (let gy = gridStep; gy < h; gy += gridStep) {
            cr.moveTo(0, gy + 0.5)
            cr.lineTo(w, gy + 0.5)
          }
          cr.stroke()

          // Tamaño de cada celda-bloque centrado en el lienzo
          const subReserve = subtitle ? 22 : 6
          const availH = Math.max(24, h - subReserve - 10)
          const availW = Math.max(80, w - 24)
          const cellSize = Math.max(
            2,
            Math.floor(Math.min(availW / cols, availH / rows)),
          )
          const totalW = cellSize * cols
          const totalH = cellSize * rows
          const ox = Math.floor((w - totalW) / 2)
          const oy = Math.floor((h - subReserve - totalH) / 2) + 2
          const gap = cellSize >= 5 ? 1 : 0

          // Dibujar bloques ASCII/pixel-block TrueColor con estética half-block crisp
          for (let py = 0; py < rows; py++) {
            const rowOff = py * cols
            const yPos = oy + py * cellSize
            // Ligera modulación de scanline para textura auténtica de terminal
            const scan = py % 2 === 0 ? 1.0 : 0.94
            for (let px = 0; px < cols; px++) {
              const v = buf[rowOff + px]
              if (v === 0) continue
              const lum = (v / 255) * scan
              cr.setSourceRGBA(lum, lum, Math.min(1, lum * 1.02), 0.98)
              cr.rectangle(
                ox + px * cellSize,
                yPos,
                cellSize - gap,
                cellSize - gap,
              )
              cr.fill()
            }
          }

          if (subtitle) {
            cr.selectFontFace("JetBrainsMono Nerd Font", 0, 0)
            cr.setFontSize(11)
            const ext = cr.textExtents(subtitle)
            const tx = Math.floor((w - ext.width) / 2 - (ext.xBearing || 0))
            cr.setSourceRGBA(0.64, 0.64, 0.68, 0.92)
            cr.moveTo(tx, h - 8)
            cr.showText(subtitle)
          }
        })
      }}
    />
  )

  return area
}
