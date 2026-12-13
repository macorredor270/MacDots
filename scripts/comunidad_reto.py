"""Prueba de cálculo del registro en la comunidad: un número cuyo resumen empiece por ceros."""

import hashlib
import sys

reto, bits = sys.argv[1], int(sys.argv[2])
if not 0 < bits <= 26:  # un servidor no puede tener al equipo calculando sin fin
    sys.exit("dificultad no admitida")
n = 0
while int.from_bytes(hashlib.sha256(f"{reto}:{n}".encode()).digest(), "big") >> (256 - bits):
    n += 1
print(n)
