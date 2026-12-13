#!/usr/bin/env python3
"""Fotogramas de la animación de arranque (tema Plymouth «macdots»).

Misma geometría y mismos tiempos que src/components/MacAscii3D.tsx, a 50 Hz
(la frecuencia de refresco de Plymouth). Sin dependencias: el PNG se escribe
a mano. Uso: scripts/gen_boot_theme.py  (reescribe extras/plymouth/macdots/).
"""
import math
import struct
import zlib
from pathlib import Path

W, H, CELL = 44, 16, 14
SPIN, SHIMMER = 46, 13  # 920 ms y 260 ms a 20 ms por fotograma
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


def sample(angle_y: float, tilt_x: float, shimmer: float) -> list[int]:
    out = [0] * (W * H)
    cos_y, sin_y = math.cos(angle_y), math.sin(angle_y)
    cos_x, sin_x = math.cos(tilt_x), math.sin(tilt_x)
    lx, ly, lz = -0.32, -0.42, 0.85
    half, cam, steps = 0.18, 5.2, 28

    for py in range(H):
        ny = (py + 0.5) / H * 2 - 1
        for px in range(W):
            nx = (px + 0.5) / W * 2 - 1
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
            out[py * W + px] = max(v, 24)
    return out


def png(path: Path, buf: list[int]) -> None:
    width, height = W * CELL, H * CELL
    rows = bytearray()
    for y in range(height):
        rows.append(0)  # sin filtro
        for x in range(width):
            v = buf[(y // CELL) * W + x // CELL]
            gap = x % CELL == CELL - 1 or y % CELL == CELL - 1
            rows += bytes((v, v, v, 255)) if v and not gap else b"\0\0\0\0"

    def chunk(tag: bytes, data: bytes) -> bytes:
        body = tag + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(bytes(rows), 9))
        + chunk(b"IEND", b"")
    )


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    frames = []
    for i in range(SPIN + 1):
        t = i / SPIN
        eased = 1 - (1 - t) ** 4
        frames.append(sample(eased * math.tau, math.sin(t * math.pi) * 0.16, 0))
    frames += [sample(0, 0, i / SHIMMER) for i in range(1, SHIMMER + 1)]
    for i, buf in enumerate(frames):
        png(OUT / f"f{i}.png", buf)
    print(f"{len(frames)} fotogramas en {OUT}")


if __name__ == "__main__":
    main()
