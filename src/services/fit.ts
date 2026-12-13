// Tamaño de las ventanas grandes: el de diseño, o lo que quepa en la pantalla.
import { Gdk } from "ags/gtk4"
import { createState } from "ags"

export function fit(monitor: Gdk.Monitor, width: number, height: number) {
  // Se deja sitio a la barra por arriba y un margen a los lados.
  const measure = () => {
    const g = monitor.get_geometry()
    return { width: Math.min(width, g.width - 40), height: Math.min(height, g.height - 64) }
  }
  const [size, setSize] = createState(measure())
  monitor.connect("notify::geometry", () => setSize(measure()))
  return { width: size((s) => s.width), height: size((s) => s.height) }
}
