#!/usr/bin/env python3
"""Fotogramas de la animación de arranque (tema Plymouth «macdots»).

Misma geometría que src/components/MacAscii3D.tsx, con más calma para el
arranque: 60 fps, entrada y frenada suaves y 9 muestras por celda para que los
bordes se deslicen en vez de saltar. Sin dependencias: el PNG se escribe a mano.
Uso: scripts/gen_boot_theme.py  (reescribe extras/plymouth/macdots/).
"""
import math
import struct
import zlib
from pathlib import Path

W, H, CELL = 44, 16, 12
SPIN, SHIMMER = 84, 24  # 1,4 s de giro y 0,4 s de destello a 60 fps
FADE_IN, ASENTAR = 18, 14
NITIDO = ((0.5, 0.5),)
SUAVE = tuple(((i + 0.5) / 3, (j + 0.5) / 3) for i in range(3) for j in range(3))
OUT = Path(__file__).resolve().parent.parent / "extras" / "plymouth" / "macdots"


def in_mac(x: float, y: float) -> bool:
    if abs(y) > 0.52:
        return False
    if -1.5 <= x <= -0.58:  # M
        alx = abs(x + 1.04)
        if 0.28 <= alx <= 0.46:
            return True
        vy = -0.52 + max(0.0, 0.42 - alx) * 1.95
        return abs(y - vy) <= 0.13 and alx <= 0.38 and y <= 0.22
    if -0.38 <= x <= 0.38:  # A
        lx = abs(x)
        t = (y + 0.52) / 1.04
        outer = 0.09 + t * 0.3
        inner = max(0.0, outer - 0.16)
        if lx <= outer and (lx >= inner or t < 0.16):
            return True
        return 0.04 <= y <= 0.2 and lx <= outer - 0.04
    if 0.58 <= x <= 1.48:  # C
        cx = x - 1.05
        r = math.sqrt(cx * cx * 1.15 + y * y)
        return 0.34 <= r <= 0.52 and not (cx > 0.12 and abs(y) < 0.23)
    return False


def sample(
    angle_y: float, tilt_x: float, shimmer: float, puntos=NITIDO
) -> list[tuple[int, float]]:
    """(brillo, cobertura) de cada celda."""
    suma = [0] * (W * H)
    dentro = [0] * (W * H)
    cos_y, sin_y = math.cos(angle_y), math.sin(angle_y)
    cos_x, sin_x = math.cos(tilt_x), math.sin(tilt_x)
    lx, ly, lz = -0.32, -0.42, 0.85
    half, cam, steps = 0.18, 5.2, 28

    for py, px, (ox_, oy_) in ((y, x, p) for y in range(H) for x in range(W) for p in puntos):
            ny = (py + oy_) / H * 2 - 1
            nx = (px + ox_) / W * 2 - 1
            rx, ry, rz = nx * 1.78, ny * 0.72, -cam
            n = math.sqrt(rx * rx + ry * ry + rz * rz)
            rx, ry, rz = rx / n, ry / n, rz / n

            oy = cam * sin_x
            oz1 = cam * cos_x
            ox = -oz1 * sin_y
            oz = oz1 * cos_y
            dy = ry * cos_x + rz * sin_x
            dz1 = -ry * sin_x + rz * cos_x
            dx = rx * cos_y - dz1 * sin_y
            dz = rx * sin_y + dz1 * cos_y

            t_min, t_max = 0.0, 10.0
            if abs(dz) > 1e-6:
                t1, t2 = (-half - oz) / dz, (half - oz) / dz
                t_min, t_max = min(t1, t2), max(t1, t2)
            elif abs(oz) > half:
                continue
            if t_max < 0:
                continue
            start = max(t_min, 0.0)
            dt = (t_max - start) / steps

            hit = None
            for s in range(steps + 1):
                t = start + dt * s
                hx, hy, hz = ox + dx * t, oy + dy * t, oz + dz * t
                if in_mac(hx, hy):
                    face = s == 0 and abs(abs(hz) - half) < 0.03
                    hit = (hx, hy, hz, face)
                    break
            if hit is None:
                continue
            hx, hy, hz, face = hit

            nlx, nly, nlz = 0.0, 0.0, 1.0
            if face:
                nlz = 1.0 if hz >= 0 else -1.0
            else:
                e = 0.025
                gx = in_mac(hx - e, hy) - in_mac(hx + e, hy)
                gy = in_mac(hx, hy - e) - in_mac(hx, hy + e)
                gl = math.sqrt(gx * gx + gy * gy)
                if gl > 1e-4:
                    nlx, nly, nlz = gx / gl, gy / gl, 0.0

            nx1 = nlx * cos_y + nlz * sin_y
            nz1 = -nlx * sin_y + nlz * cos_y
            ny2 = nly * cos_x - nz1 * sin_x
            nz2 = nly * sin_x + nz1 * cos_x
            diff = max(0.0, nx1 * lx + ny2 * ly + nz2 * lz)
            spec = diff**5 * 0.35
            sweep = 0.0
            if shimmer > 0:
                band = abs(hx + hy * 0.5 - (shimmer * 4.2 - 2.1))
                sweep = (1 - min(1.0, band * 2.2)) * 0.25
            base = (
                0.38 + diff * 0.54 + spec + sweep
                if face
                else 0.16 + diff * 0.38 + spec * 0.5
            )
            v = int(min(1.0, max(0.14, base)) * 242 + 0.5)
            suma[py * W + px] += max(v, 24)
            dentro[py * W + px] += 1
    return [
        (round(t / n), n / len(puntos)) if n else (0, 0.0) for t, n in zip(suma, dentro)
    ]


def png(path: Path, celdas: list[tuple[int, float]]) -> None:
    width, height = W * CELL, H * CELL
    rows = bytearray()
    for y in range(height):
        rows.append(0)  # sin filtro
        for x in range(width):
            v, a = celdas[(y // CELL) * W + x // CELL]
            gap = x % CELL == CELL - 1 or y % CELL == CELL - 1
            alfa = 0 if gap else round(a * 255)
            rows += bytes((v, v, v, alfa)) if alfa else b"\0\0\0\0"

    def chunk(tag: bytes, data: bytes) -> bytes:
        body = tag + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(bytes(rows), 9))
        + chunk(b"IEND", b"")
    )


def suavizar(t: float) -> float:
    """Arranca y frena sin tirones (derivadas nulas en los extremos)."""
    return t * t * t * (t * (t * 6 - 15) + 10)


def mezclar(a, b, k: float):
    return [
        (round(va + (vb - va) * k) if aa and ab else (va if aa else vb), aa + (ab - aa) * k)
        for (va, aa), (vb, ab) in zip(a, b)
    ]


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for viejo in OUT.glob("f*.png"):
        viejo.unlink()
    quieto = sample(0, 0, 0)
    frames = []
    for i in range(SPIN):
        t = i / (SPIN - 1)
        e = suavizar(t)
        buf = sample(e * math.tau, math.sin(e * math.pi) * 0.16, 0, SUAVE)
        resto = SPIN - 1 - i
        if resto < ASENTAR:  # los últimos pasan de suave a nítido
            buf = mezclar(buf, quieto, suavizar(1 - resto / ASENTAR))
        if i < FADE_IN:
            k = suavizar((i + 1) / FADE_IN)
            buf = [(v, a * k) for v, a in buf]
        frames.append(buf)
    frames += [sample(0, 0, suavizar(i / SHIMMER)) for i in range(1, SHIMMER + 1)]
    for i, buf in enumerate(frames):
        png(OUT / f"f{i}.png", buf)
    print(f"{len(frames)} fotogramas en {OUT}")


if __name__ == "__main__":
    main()
