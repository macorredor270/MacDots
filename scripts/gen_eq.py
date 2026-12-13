#!/usr/bin/env python3
"""Genera los perfiles del MAC EQ. El preamplificador de cada uno sale del pico
real de su curva (biquads RBJ, como los de PipeWire), para que nunca sature."""
import cmath, math, re
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent / "extras/pipewire"
FS = 48000
# banda: (nodo, tipo, frecuencia, Q)
BANDAS = [("sub", "peak", 60, 1.1), ("bass", "low", 95, 0.707), ("mud", "peak", 250, 1.1),
          ("mid", "peak", 1000, 0.9), ("presence", "peak", 3200, 1.2), ("air", "high", 10000, 0.707)]
PERFILES = {  # ganancias en dB, en el orden de BANDAS
    "plano": (0, 0, 0, 0, 0, 0),
    "graves": (4.0, 3.0, -2.0, 0, 0.5, 1.0),
    "voz": (-3.0, -2.0, -1.5, 2.5, 3.0, 0.5),
    "juego": (-2.0, -1.5, -1.0, 1.0, 3.5, 2.5),
}

def biquad(tipo, f0, q, g):
    a = 10 ** (g / 40)
    w = 2 * math.pi * f0 / FS
    c, alpha = math.cos(w), math.sin(w) / (2 * q)
    if tipo == "peak":
        return (1 + alpha * a, -2 * c, 1 - alpha * a), (1 + alpha / a, -2 * c, 1 - alpha / a)
    s = 1 if tipo == "low" else -1
    r = 2 * math.sqrt(a) * alpha
    b = (a * ((a + 1) - s * (a - 1) * c + r), s * 2 * a * ((a - 1) - s * (a + 1) * c),
         a * ((a + 1) - s * (a - 1) * c - r))
    d = ((a + 1) + s * (a - 1) * c + r, -s * 2 * ((a - 1) + s * (a + 1) * c),
         (a + 1) + s * (a - 1) * c - r)
    return b, d

def pico_db(ganancias):
    filtros = [biquad(t, f, q, g) for (_, t, f, q), g in zip(BANDAS, ganancias)]
    pico = 0.0
    for i in range(600):
        f = 20 * (1000 ** (i / 599))
        z = cmath.exp(-2j * math.pi * f / FS)
        h = 1
        for b, a in filtros:
            h *= (b[0] + b[1] * z + b[2] * z * z) / (a[0] + a[1] * z + a[2] * z * z)
        pico = max(pico, 20 * math.log10(abs(h)))
    return pico

def main():
    base = (RAIZ / "mac-eq.conf").read_text()
    cuerpo = base[base.index("context.modules"):]
    for nombre, ganancias in PERFILES.items():
        pico = pico_db(ganancias)
        texto = cuerpo
        for (nodo, *_), g in zip(BANDAS, ganancias):
            texto, n = re.subn(rf'(name = {nodo}\s+label = \w+\s+control = \{{[^}}]*"Gain" = )-?[\d.]+',
                               rf"\g<1>{g}", texto)
            assert n == 1, (nombre, nodo)
        mult = 1.0 if pico < 0.05 else 10 ** (-(pico + 0.3) / 20)
        texto, n = re.subn(r'("Mult" = )[\d.]+', rf"\g<1>{mult:.3f}", texto)
        assert n == 1
        cab = (f"# MAC EQ · perfil «{nombre}». Generado por scripts/gen_eq.py: no editar a mano.\n"
               f"# Pico de la curva {pico:+.1f} dB, preamplificador {20 * math.log10(mult):+.1f} dB.\n")
        (RAIZ / "perfiles" / f"{nombre}.conf").write_text(cab + texto)
        print(f"{nombre:8} pico {pico:+5.1f} dB  preamp {mult:.3f}")
    actual = tuple(float(re.search(rf'name = {n}\s.*?"Gain" = (-?[\d.]+)', base).group(1)) for n, *_ in BANDAS)
    print(f"{'musical':8} pico {pico_db(actual):+5.1f} dB  preamp actual 0.616 ({20*math.log10(.616):+.1f} dB)")

if __name__ == "__main__":
    main()
