"""Writes cursor.apc: the 6 px bar with round tips that .zshrc shows as the cursor in kitty.

kitty only draws straight cursors, so the bar is an animated image one cell wide, transparent
around it. Two of them, sent once per terminal: gray, and red after a command that failed.
Usage: python cursor.py > cursor.apc
"""
import base64
import math
import sys
import zlib

WIDTH, HEIGHT, BAR = 18, 48, 12  # a cell of 9x24 at twice its size, and the bar inside
SMOOTH = 8
FADE = [round(math.cos(step * math.pi / 14) ** 2, 3) for step in range(1, 8)]
STILL, HIDDEN, STEP = 600, 260, 36  # milliseconds


def coverage(x, y):
    radius, inside = BAR / 2, 0
    for i in range(SMOOTH * SMOOTH):
        px, py = x + (i % SMOOTH + 0.5) / SMOOTH, y + (i // SMOOTH + 0.5) / SMOOTH
        inside += math.hypot(px - radius, py - min(max(py, radius), HEIGHT - radius)) <= radius
    return inside / SMOOTH**2


SHAPE = [coverage(x, y) for y in range(HEIGHT) for x in range(WIDTH)]


def send(keys, data=b""):
    sys.stdout.write(f"\x1b_G{keys},q=2;{base64.b64encode(data).decode()}\x1b\\")


def frame(color, alpha):
    return zlib.compress(b"".join(bytes((*color, round(255 * alpha * part))) for part in SHAPE), 9)


for number, color in ((7801, (0xA1, 0xA1, 0xA6)), (7802, (0xF0, 0x71, 0x6B))):
    size = f"i={number},f=32,o=z,s={WIDTH},v={HEIGHT}"
    send(f"a=T,U=1,c=1,r=1,{size}", frame(color, 1))
    for alpha in (*FADE, *reversed(FADE[:-1])):
        send(f"a=f,X=1,z={HIDDEN if alpha == FADE[-1] else STEP},{size}", frame(color, alpha))
    send(f"a=a,i={number},r=1,z={STILL}")
