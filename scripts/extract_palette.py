#!/usr/bin/env python3
"""Perceptual wallpaper color extractor & system theme generator for TypeTest."""

from __future__ import annotations

import colorsys
import json
import math
import os
import subprocess
import sys
import tempfile
from pathlib import Path

CACHE_DIR = Path.home() / ".cache"
THEME_JSON = CACHE_DIR / "typetest_theme.json"
THEME_CSS = CACHE_DIR / "typetest_theme.css"
KITTY_THEME = CACHE_DIR / "kitty_theme.conf"
BASH_THEME = CACHE_DIR / "bash_theme.sh"
ACCENT_FILE = CACHE_DIR / "typetest_accent"  # lo lee hyprland.lua al recargar

SAMPLE_SIZE = 120
MIN_CONTRAST = 4.5
DARK_FG, LIGHT_FG = "#0a0a0a", "#ededed"


def rel_luminance(r: float, g: float, b: float) -> float:
    def lin(c: float) -> float:
        return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4

    return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)


def contrast_ratio(l1: float, l2: float) -> float:
    hi, lo = max(l1, l2), min(l1, l2)
    return (hi + 0.05) / (lo + 0.05)


def rgb_to_hex(r: float, g: float, b: float) -> str:
    return "#{:02x}{:02x}{:02x}".format(
        max(0, min(255, round(r * 255))),
        max(0, min(255, round(g * 255))),
        max(0, min(255, round(b * 255))),
    )


def ensure_contrast(
    rgb: tuple[float, float, float], bg: tuple[float, float, float]
) -> tuple[float, float, float]:
    """Aclara el color (conservando el tono) hasta MIN_CONTRAST sobre bg."""
    h, l, s = colorsys.rgb_to_hls(*rgb)
    bg_lum = rel_luminance(*bg)
    # Se mide el color ya redondeado a 8 bits, que es el que se escribe.
    while True:
        out = tuple(round(c * 255) / 255 for c in colorsys.hls_to_rgb(h, l, s))
        if contrast_ratio(rel_luminance(*out), bg_lum) >= MIN_CONTRAST or l >= 1.0:
            return out
        l = min(1.0, l + 0.01)


def write_atomic(path: Path, text: str) -> None:
    fd, tmp = tempfile.mkstemp(dir=path.parent, prefix=f".{path.name}.")
    with os.fdopen(fd, "w") as fh:
        fh.write(text)
    os.replace(tmp, path)


def run_quiet(cmd: list[str]) -> None:
    """Aplica en vivo; si la herramienta falta o falla, se avisa sin abortar."""
    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, timeout=5)
    except (OSError, subprocess.TimeoutExpired) as exc:
        print(f"{cmd[0]}: {exc}", file=sys.stderr)
        return
    if proc.returncode != 0 and cmd[0] != "pkill":
        print(f"{cmd[0]}: {proc.stdout}{proc.stderr}".strip(), file=sys.stderr)


def sample_rgb_pixels(image_path: str) -> list[tuple[float, float, float]]:
    proc = subprocess.run(
        [
            "magick",
            # ruta absoluta (sin prefijos de coder) y solo el primer fotograma
            f"{os.path.abspath(image_path)}[0]",
            "-resize",
            f"{SAMPLE_SIZE}x{SAMPLE_SIZE}!",
            "-depth",
            "8",
            "rgb:-",
        ],
        capture_output=True,
        check=True,
        timeout=30,
    )
    data = proc.stdout
    pixels: list[tuple[float, float, float]] = []
    for i in range(0, len(data) - 2, 3):
        pixels.append((data[i] / 255.0, data[i + 1] / 255.0, data[i + 2] / 255.0))
    return pixels


def extract_palette(image_path: str) -> dict:
    pixels = sample_rgb_pixels(image_path)
    if not pixels:
        raise RuntimeError("No pixels sampled from image")

    # 24 hue buckets (15 deg each)
    buckets: list[dict] = [
        {"weight": 0.0, "r": 0.0, "g": 0.0, "b": 0.0, "count": 0} for _ in range(24)
    ]
    dark_r, dark_g, dark_b, dark_count = 0.0, 0.0, 0.0, 0
    total_sat = 0.0

    for r, g, b in pixels:
        h, l, s = colorsys.rgb_to_hls(r, g, b)
        total_sat += s

        if l < 0.25:
            dark_r += r
            dark_g += g
            dark_b += b
            dark_count += 1

        # Skip near-black, near-white, and very desaturated pixels for accent
        if l < 0.08 or l > 0.93 or s < 0.12:
            continue

        # Perceptual score: favor vividness and mid-high lightness
        score = (s ** 1.6) * (1.0 - abs(l - 0.55) * 1.1)
        if score <= 0:
            continue

        idx = int(h * 24) % 24
        buckets[idx]["weight"] += score
        buckets[idx]["r"] += r * score
        buckets[idx]["g"] += g * score
        buckets[idx]["b"] += b * score
        buckets[idx]["count"] += 1

    avg_sat = total_sat / len(pixels)
    ranked = sorted(buckets, key=lambda x: x["weight"], reverse=True)

    # Monochrome / achromatic fallback (e.g., brushed titanium, carbon topo)
    if ranked[0]["weight"] < 15.0 or avg_sat < 0.06:
        accent_rgb = (0.78, 0.82, 0.88)  # Crisp silver-slate
        secondary_rgb = (0.55, 0.60, 0.68)
        is_mono = True
    else:
        top = ranked[0]
        accent_rgb = (
            top["r"] / top["weight"],
            top["g"] / top["weight"],
            top["b"] / top["weight"],
        )
        h, l, s = colorsys.rgb_to_hls(*accent_rgb)

        # Pick a secondary color from a distinct hue bucket if available
        sec = next(
            (b for b in ranked[1:] if b["weight"] > ranked[0]["weight"] * 0.25),
            None,
        )
        if sec:
            secondary_rgb = (
                sec["r"] / sec["weight"],
                sec["g"] / sec["weight"],
                sec["b"] / sec["weight"],
            )
        else:
            secondary_rgb = colorsys.hls_to_rgb((h + 0.08) % 1.0, max(0.45, l * 0.85), s * 0.8)
        is_mono = False

    # Subtle dark glass tint from wallpaper's dark tones
    if dark_count > 0:
        dr, dg, db = dark_r / dark_count, dark_g / dark_count, dark_b / dark_count
        # Clamp very dark so Liquid Glass stays readable
        tint_r = max(12, min(28, round(dr * 255 * 0.55 + 10)))
        tint_g = max(12, min(28, round(dg * 255 * 0.55 + 10)))
        tint_b = max(16, min(34, round(db * 255 * 0.55 + 12)))
    else:
        tint_r, tint_g, tint_b = 16, 16, 20

    # Contraste garantizado contra la superficie de cristal resultante
    accent_rgb = ensure_contrast(accent_rgb, (tint_r / 255, tint_g / 255, tint_b / 255))
    accent_hex = rgb_to_hex(*accent_rgb)
    secondary_hex = rgb_to_hex(*secondary_rgb)
    accent_lum = rel_luminance(*accent_rgb)
    accent_fg = max(
        (DARK_FG, LIGHT_FG),
        key=lambda fg: contrast_ratio(
            accent_lum, rel_luminance(*(int(fg[i : i + 2], 16) / 255 for i in (1, 3, 5)))
        ),
    )

    ar, ag, ab = (round(c * 255) for c in accent_rgb)
    return {
        "source": str(image_path),
        "monochrome": is_mono,
        "accent": accent_hex,
        "accent_rgb": [ar, ag, ab],
        "accent_fg": accent_fg,
        "accent_soft": f"rgba({ar}, {ag}, {ab}, 0.16)",
        "accent_border": f"rgba({ar}, {ag}, {ab}, 0.38)",
        "secondary": secondary_hex,
        "glass_tint_rgb": [tint_r, tint_g, tint_b],
        "glass_bar": f"rgba({tint_r}, {tint_g}, {tint_b}, 0.92)",
        "glass_popover": f"rgba({tint_r}, {tint_g}, {tint_b}, 0.97)",
    }


def apply_palette(palette: dict) -> None:
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    write_atomic(THEME_JSON, json.dumps(palette, indent=2) + "\n")

    ar, ag, ab = palette["accent_rgb"]
    accent = palette["accent"]

    # Con fondo monocromo la shell conserva su blanco Geist; con color, el
    # acento sustituye a los tokens de acción y foco que ya usa style.css.
    colour = ""
    if not palette["monochrome"]:
        colour = f"""
  --action-bg: {accent};
  --action-fg: {palette['accent_fg']};
  --border-focus: {palette['accent_border']};"""

    # El cristal tintado no debe pisar el modo de opacidad alta.
    css = f"""/* Auto-generated by extract_palette.py */
:root {{
  --accent: {accent};
  --secondary: {palette['secondary']};{colour}
}}

:root:not(.reduced-transparency) {{
  --glass-bar: {palette['glass_bar']};
  --glass-popover: {palette['glass_popover']};
}}
"""
    write_atomic(THEME_CSS, css)

    # Borde de Hyprland: config Lua, así que `eval` (no `keyword`)
    border = "ededed" if palette["monochrome"] else f"{ar:02x}{ag:02x}{ab:02x}"
    write_atomic(ACCENT_FILE, border + "\n")
    run_quiet(
        [
            "hyprctl",
            "eval",
            "hl.config({ general = { col = { active_border = "
            f'"rgb({border})"' " } } })",
        ]
    )

    # Kitty live theme
    tr, tg, tb = palette["glass_tint_rgb"]
    bg_hex = f"#{tr:02x}{tg:02x}{tb:02x}"
    kitty_conf = (
        f"# Auto-generated by extract_palette.py\n"
        f"background {bg_hex}\n"
        f"cursor {palette['accent']}\n"
        f"cursor_text_color {palette['accent_fg']}\n"
        f"selection_background {palette['accent']}\n"
        f"selection_foreground {palette['accent_fg']}\n"
        f"active_tab_background {palette['accent']}\n"
        f"active_tab_foreground {palette['accent_fg']}\n"
        f"url_color {palette['accent']}\n"
        f"color4 {palette['accent']}\n"
        f"color12 {palette['accent']}\n"
    )
    write_atomic(KITTY_THEME, kitty_conf)
    run_quiet(["pkill", "-USR1", "-x", "kitty"])

    # Bash live theme (TrueColor ANSI)
    ar, ag, ab = palette["accent_rgb"]
    bash_conf = (
        f"# Auto-generated by extract_palette.py\n"
        f"export TYPETEST_ACCENT='{palette['accent']}'\n"
        f"PS1='\\[\\e[38;2;{ar};{ag};{ab}m\\]\\u@\\h\\[\\e[0m\\] \\[\\e[1m\\]\\W\\[\\e[0m\\] \\[\\e[38;2;{ar};{ag};{ab}m\\]❯\\[\\e[0m\\] '\n"
    )
    write_atomic(BASH_THEME, bash_conf)


def main() -> int:
    if len(sys.argv) < 2:
        print("Usage: extract_palette.py <image_path> [--apply]", file=sys.stderr)
        return 1

    image_path = sys.argv[1]
    if not os.path.isfile(image_path):
        print(f"File not found: {image_path}", file=sys.stderr)
        return 1

    palette = extract_palette(image_path)
    if "--apply" in sys.argv:
        apply_palette(palette)
    print(json.dumps(palette, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
