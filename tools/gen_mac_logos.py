#!/usr/bin/env python3
"""Generador de la colección completa de logos 3D «M» de MacDots para Fastfetch.

Genera 52 variantes en half-blocks TrueColor (▀/▄) con cara frontal iluminada
y extrusión 3D en profundidad acorde a cada color/degradado.
"""

from __future__ import annotations

import colorsys
import math
import os
import sys
from pathlib import Path
from typing import Callable

W = 24
H = 26  # 13 filas de terminal exactas (compacta para splits estrechos)

# Polígonos vectoriales EXACTOS de la «M» isométrica oficial del portfolio
# (BrandMark · portfolio/apps/web/src/app/icon.svg)
ISO_M_POLYS: list[list[tuple[float, float]]] = [
    # Cinta isométrica principal (techo + pata derecha)
    [
        (-422.4, 340.1),
        (-423.4, 339.3),
        (-433.6, 346.2),
        (-438.6, 328.7),
        (-456.8, 316.0),
        (-472.7, 326.7),
        (-454.6, 339.4),
        (-447.0, 365.5),
        (-439.4, 350.1),
        (-421.3, 362.8),
        (-421.3, 406.0),
        (-405.3, 395.3),
        (-405.3, 352.0),
    ],
    # Cuña izquierda de espacio negativo
    [
        (-459.6, 379.2),
        (-453.2, 374.9),
        (-459.6, 353.2),
    ],
    # Cuña central de espacio negativo
    [
        (-444.0, 390.0),
        (-434.4, 383.6),
        (-434.4, 370.8),
    ],
]

_ALL_X = [p[0] for poly in ISO_M_POLYS for p in poly]
_ALL_Y = [p[1] for poly in ISO_M_POLYS for p in poly]
_MIN_X, _MAX_X = min(_ALL_X), max(_ALL_X)
_MIN_Y, _MAX_Y = min(_ALL_Y), max(_ALL_Y)
_SPAN_X = _MAX_X - _MIN_X
_SPAN_Y = _MAX_Y - _MIN_Y
_SCALE = max(_SPAN_X, _SPAN_Y)
_PAD_X = (_SCALE - _SPAN_X) * 0.5
_PAD_Y = (_SCALE - _SPAN_Y) * 0.5

# Normalizar preservando proporción exacta 1:1 dentro de [0, 1] x [0, 1]
NORM_POLYS: list[list[tuple[float, float]]] = [
    [((x - _MIN_X + _PAD_X) / _SCALE, (y - _MIN_Y + _PAD_Y) / _SCALE) for x, y in poly]
    for poly in ISO_M_POLYS
]

RGB = tuple[int, int, int]


def clamp8(v: float) -> int:
    return int(max(0, min(255, round(v))))


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def lerp_rgb(c1: RGB, c2: RGB, t: float) -> RGB:
    t = max(0.0, min(1.0, t))
    return (
        clamp8(lerp(c1[0], c2[0], t)),
        clamp8(lerp(c1[1], c2[1], t)),
        clamp8(lerp(c1[2], c2[2], t)),
    )


def multi_stop(stops: list[RGB], t: float) -> RGB:
    t = max(0.0, min(1.0, t))
    if len(stops) == 1:
        return stops[0]
    pos = t * (len(stops) - 1)
    idx = min(len(stops) - 2, int(pos))
    frac = pos - idx
    return lerp_rgb(stops[idx], stops[idx + 1], frac)


def hsv_rgb(h: float, s: float, v: float) -> RGB:
    r, g, b = colorsys.hsv_to_rgb(h % 1.0, max(0.0, min(1.0, s)), max(0.0, min(1.0, v)))
    return (clamp8(r * 255), clamp8(g * 255), clamp8(b * 255))


def shade_front(base: RGB, fx: float, fy: float, wedge: bool = False) -> RGB:
    """Iluminación limpia para la M isométrica (cuñas inferiores ligeramente más suaves)."""
    light = (0.86 if wedge else 1.02) - 0.16 * fy - 0.05 * fx
    r = base[0] * light
    g = base[1] * light
    b = base[2] * light
    if not wedge and fy < 0.16:
        r = lerp(r, 255.0, 0.12)
        g = lerp(g, 255.0, 0.12)
        b = lerp(b, 255.0, 0.12)
    return (clamp8(r), clamp8(g), clamp8(b))


def point_in_poly(x: float, y: float, poly: list[tuple[float, float]]) -> bool:
    inside = False
    n = len(poly)
    j = n - 1
    for i in range(n):
        xi, yi = poly[i]
        xj, yj = poly[j]
        if ((yi > y) != (yj > y)) and (
            x < (xj - xi) * (y - yi) / (yj - yi + 1e-12) + xi
        ):
            inside = not inside
        j = i
    return inside


def hit_iso_m(x: float, y: float) -> int:
    """Devuelve 1 si toca la cinta principal, 2 si toca las cuñas, 0 si es fondo."""
    if x < 0.0 or x > 1.0 or y < 0.0 or y > 1.0:
        return 0
    if point_in_poly(x, y, NORM_POLYS[0]):
        return 1
    if point_in_poly(x, y, NORM_POLYS[1]) or point_in_poly(x, y, NORM_POLYS[2]):
        return 2
    return 0


# Precalcular máscara geométrica exacta con supersampling 4x4 (proporción 1:1)
MASK: list[list[tuple[str, float, float, float] | None]] = [
    [None for _ in range(W)] for _ in range(H)
]

_DRAW = 24.0
_OX = (W - _DRAW) * 0.5
_OY = (H - _DRAW) * 0.5

for _py in range(H):
    for _px in range(W):
        main_hits = 0
        wedge_hits = 0
        for sy in range(4):
            for sx in range(4):
                fx = (_px + (sx + 0.5) / 4.0 - _OX) / _DRAW
                fy = (_py + (sy + 0.5) / 4.0 - _OY) / _DRAW
                h = hit_iso_m(fx, fy)
                if h == 1:
                    main_hits += 1
                elif h == 2:
                    wedge_hits += 1
        fx_c = max(0.0, min(1.0, (_px + 0.5 - _OX) / _DRAW))
        fy_c = max(0.0, min(1.0, (_py + 0.5 - _OY) / _DRAW))
        total = main_hits + wedge_hits
        if total >= 6:
            kind = "M" if main_hits >= wedge_hits else "W"
            MASK[_py][_px] = (kind, fx_c, fy_c, 0.0)


ColorFn = Callable[[float, float], RGB]


def solid(rgb: RGB) -> ColorFn:
    return lambda fx, fy: rgb


def grad_v(stops: list[RGB]) -> ColorFn:
    return lambda fx, fy: multi_stop(stops, fy)


def grad_h(stops: list[RGB]) -> ColorFn:
    return lambda fx, fy: multi_stop(stops, fx)


def grad_diag(stops: list[RGB], rev: bool = False) -> ColorFn:
    if rev:
        return lambda fx, fy: multi_stop(stops, 1.0 - (fx * 0.55 + fy * 0.45))
    return lambda fx, fy: multi_stop(stops, fx * 0.55 + fy * 0.45)


def grad_radial(stops: list[RGB]) -> ColorFn:
    def fn(fx: float, fy: float) -> RGB:
        d = math.sqrt((fx - 0.5) ** 2 + (fy - 0.45) ** 2) * 1.45
        return multi_stop(stops, d)
    return fn


def rainbow(axis: str = "h", sat: float = 0.88, val: float = 0.98, shift: float = 0.0, rev: bool = False) -> ColorFn:
    def fn(fx: float, fy: float) -> RGB:
        if axis == "h":
            t = fx
        elif axis == "v":
            t = fy
        elif axis == "diag":
            t = fx * 0.55 + fy * 0.45
        else:
            t = math.atan2(fy - 0.5, fx - 0.5) / (2.0 * math.pi) + 0.5
        if rev:
            t = 1.0 - t
        return hsv_rgb(shift + t * 0.88, sat, val)
    return fn


PALETTES: list[tuple[str, ColorFn]] = [
    # ── A. Monocromo y Metales ────────────────────────────────────────────────
    ("01-titanium", solid((236, 238, 245))),
    ("02-obsidian", solid((130, 134, 146))),
    ("03-silver-chrome", grad_v([(252, 253, 255), (170, 176, 188), (232, 236, 244), (120, 126, 138)])),
    ("04-gold", grad_diag([(255, 236, 170), (235, 186, 76), (190, 132, 36)])),
    ("05-rose-gold", grad_diag([(255, 214, 206), (232, 152, 148), (186, 102, 110)])),
    ("06-copper", grad_v([(255, 186, 138), (218, 120, 68), (156, 74, 42)])),
    ("07-ice", grad_v([(235, 250, 255), (168, 224, 252), (110, 178, 228)])),

    # ── B. Arcoíris — Colores Puros (espectro completo de 16 tonos) ───────────
    ("08-crimson", solid((236, 56, 74))),
    ("09-scarlet", solid((248, 72, 48))),
    ("10-coral", solid((252, 114, 96))),
    ("11-tangerine", solid((252, 142, 44))),
    ("12-amber", solid((250, 184, 42))),
    ("13-sunflower", solid((252, 224, 64))),
    ("14-chartreuse", solid((194, 240, 56))),
    ("15-lime", solid((116, 236, 78))),
    ("16-emerald", solid((42, 214, 136))),
    ("17-mint", solid((94, 242, 200))),
    ("18-teal", solid((36, 198, 204))),
    ("19-cyan", solid((48, 218, 252))),
    ("20-sky", solid((84, 178, 255))),
    ("21-sapphire", solid((64, 126, 252))),
    ("22-indigo", solid((106, 92, 252))),
    ("23-violet", solid((162, 88, 252))),
    ("24-magenta", solid((232, 68, 226))),
    ("25-hotpink", solid((252, 72, 156))),

    # ── C. Arcoíris — Espectros y Degradados Prismáticos ──────────────────────
    ("26-rainbow-horizontal", rainbow("h", 0.85, 0.98)),
    ("27-rainbow-vertical", rainbow("v", 0.85, 0.98)),
    ("28-rainbow-diagonal", rainbow("diag", 0.86, 0.98)),
    ("29-rainbow-reverse", rainbow("diag", 0.86, 0.98, rev=True)),
    ("30-rainbow-radial", rainbow("radial", 0.86, 0.98)),
    ("31-rainbow-pastel", rainbow("diag", 0.45, 0.99)),
    ("32-rainbow-neon", rainbow("h", 0.98, 1.0)),
    ("33-prismatic-glass", grad_diag([(238, 246, 255), (144, 228, 255), (192, 158, 255), (255, 168, 216), (255, 236, 188)])),
    ("34-holographic-chrome", grad_h([(180, 248, 255), (242, 244, 252), (222, 172, 255), (255, 194, 226), (176, 255, 228)])),

    # ── D. Degradados de Diseño y Temáticas ───────────────────────────────────
    ("35-sunset", grad_v([(255, 204, 88), (255, 114, 72), (228, 56, 134), (118, 48, 178)])),
    ("36-sunrise", grad_v([(255, 242, 184), (255, 178, 108), (250, 108, 136)])),
    ("37-vaporwave", grad_diag([(64, 238, 255), (168, 132, 255), (255, 92, 192)])),
    ("38-synthwave", grad_v([(255, 72, 176), (168, 62, 248), (58, 128, 255)])),
    ("39-cyberpunk", grad_diag([(255, 232, 56), (255, 52, 152), (44, 226, 255)])),
    ("40-aurora", grad_diag([(78, 250, 172), (44, 212, 226), (104, 116, 252), (184, 92, 248)])),
    ("41-ocean", grad_v([(112, 242, 255), (44, 156, 248), (32, 72, 196)])),
    ("42-abyssal", grad_diag([(206, 236, 255), (72, 132, 245), (36, 52, 138)])),
    ("43-fire", grad_v([(255, 246, 176), (255, 182, 52), (248, 86, 38), (192, 28, 42)])),
    ("44-lava", grad_diag([(255, 156, 48), (232, 54, 48), (146, 24, 52)])),
    ("45-forest", grad_v([(166, 244, 116), (54, 198, 114), (24, 122, 86)])),
    ("46-toxic", grad_diag([(208, 255, 56), (56, 242, 128), (38, 218, 224)])),
    ("47-berry", grad_v([(255, 118, 188), (214, 52, 146), (112, 42, 176)])),
    ("48-cotton-candy", grad_diag([(148, 224, 255), (218, 178, 255), (255, 166, 214)])),
    ("49-nord", grad_v([(216, 236, 248), (136, 192, 208), (94, 129, 172)])),
    ("50-tokyo-night", grad_diag([(125, 207, 255), (122, 162, 247), (187, 154, 247)])),
    ("51-dracula", grad_diag([(255, 121, 198), (189, 147, 249), (139, 233, 253)])),
    ("52-catppuccin", grad_diag([(250, 179, 135), (245, 194, 231), (203, 166, 247), (137, 180, 250)])),
    ("53-matrix", grad_v([(214, 255, 224), (58, 242, 112), (24, 152, 68)])),
    ("54-blood-moon", grad_v([(255, 110, 102), (216, 36, 56), (118, 18, 38)])),
    ("55-eclipse", grad_radial([(255, 232, 196), (246, 132, 54), (118, 62, 72)])),
    ("56-bioluminescent", grad_diag([(68, 255, 236), (48, 148, 255), (138, 76, 255)])),
    ("57-peach-gold", grad_diag([(255, 228, 168), (255, 152, 118), (236, 98, 128)])),
    ("58-mint-sky", grad_h([(102, 252, 206), (82, 214, 252), (122, 152, 255)])),
    ("59-royal-violet", grad_v([(238, 196, 255), (176, 96, 252), (88, 52, 196)])),
    ("60-watermelon", grad_v([(255, 96, 128), (252, 156, 164), (86, 228, 146)])),
]


def render_grid(color_fn: ColorFn) -> list[list[RGB | None]]:
    grid: list[list[RGB | None]] = [[None for _ in range(W)] for _ in range(H)]
    for py in range(H):
        for px in range(W):
            cell = MASK[py][px]
            if cell is None:
                continue
            kind, fx, fy, depth_t = cell
            base = color_fn(fx, fy)
            grid[py][px] = shade_front(base, fx, fy, wedge=(kind == "W"))
    return grid


def grid_to_ansi(grid: list[list[RGB | None]]) -> str:
    lines: list[str] = []
    for row in range(0, H, 2):
        out: list[str] = []
        for col in range(W):
            top = grid[row][col]
            bot = grid[row + 1][col]
            if top is None and bot is None:
                out.append("\x1b[0m ")
            elif top is not None and bot is None:
                r, g, b = top
                out.append(f"\x1b[0m\x1b[38;2;{r};{g};{b}m▀")
            elif top is None and bot is not None:
                r, g, b = bot
                out.append(f"\x1b[0m\x1b[38;2;{r};{g};{b}m▄")
            else:
                r1, g1, b1 = top
                r2, g2, b2 = bot
                out.append(f"\x1b[38;2;{r1};{g1};{b1};48;2;{r2};{g2};{b2}m▀")
        lines.append("".join(out) + "\x1b[0m")
    while lines and ("▀" not in lines[0] and "▄" not in lines[0]):
        lines.pop(0)
    while lines and ("▀" not in lines[-1] and "▄" not in lines[-1]):
        lines.pop()
    return "\n".join(lines) + "\n"


def main() -> None:
    repo = Path(__file__).resolve().parent.parent
    out_dir = repo / "config" / "fastfetch" / "logos"
    out_dir.mkdir(parents=True, exist_ok=True)

    grids: list[tuple[str, list[list[RGB | None]]]] = []
    for name, fn in PALETTES:
        g = render_grid(fn)
        ansi = grid_to_ansi(g)
        (out_dir / f"{name}.txt").write_text(ansi, encoding="utf-8")
        grids.append((name, g))

    # También actualizar logo.txt por defecto con 01-titanium si se pide --reset-default
    if "--reset-default" in sys.argv:
        (repo / "config" / "fastfetch" / "logo.txt").write_text(
            (out_dir / "01-titanium.txt").read_text(encoding="utf-8"),
            encoding="utf-8",
        )

    # Generar hoja de contacto PPM opcional si se pasa --sheet <ruta.ppm>
    if "--sheet" in sys.argv:
        sheet_path = Path(sys.argv[sys.argv.index("--sheet") + 1])
        cols = 10
        rows = math.ceil(len(grids) / cols)
        scale = 4
        cell_w = W * scale + 12
        cell_h = H * scale + 12
        pad = 16
        iw = cols * cell_w + pad * 2
        ih = rows * cell_h + pad * 2
        bg = bytes([10, 10, 13])
        buf = bytearray(bg * (iw * ih))
        for idx, (_name, g) in enumerate(grids):
            r_idx = idx // cols
            c_idx = idx % cols
            ox = pad + c_idx * cell_w + 6
            oy = pad + r_idx * cell_h + 6
            for py in range(H):
                for px in range(W):
                    c = g[py][px]
                    if c is None:
                        continue
                    cb = bytes(c)
                    for dy in range(scale):
                        y = oy + py * scale + dy
                        off = (y * iw + ox + px * scale) * 3
                        buf[off : off + scale * 3] = cb * scale
        sheet_path.write_bytes(f"P6\n{iw} {ih}\n255\n".encode() + buf)

    print(f"Generados {len(grids)} logos 3D en {out_dir}")


if __name__ == "__main__":
    main()
