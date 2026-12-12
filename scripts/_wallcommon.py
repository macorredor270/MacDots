#!/usr/bin/env python3
"""Detección común del fondo actual para scan_walls.py y blur_lock_wall.py.

Una sola implementación para que ambos scripts vean lo mismo: la imagen
original que está puesta, nunca las copias redimensionadas que genera el
binario `fondo` en ~/.local/state/fondos/ajustes/.
"""
import os
import pwd
import re
import shlex
import subprocess
from pathlib import Path

HOME = Path.home()


def is_cache_path(p) -> bool:
    """True si la ruta es una caché/ajuste, no un fondo original del usuario."""
    s = str(p)
    cache_roots = (
        str(HOME / ".local" / "state" / "fondo"),
        str(HOME / ".cache" / "typetest-thumbs"),
        str(HOME / ".cache" / "typetest-lock"),
    )
    # El binario `fondo` guarda copias ajustadas por resolución aquí.
    if s.startswith(str(HOME / ".local" / "state" / "fondos")):
        return True
    return any(s == root or s.startswith(root + "/") for root in cache_roots)


def _usable_file(p: Path) -> bool:
    return p.is_file() and not is_cache_path(p)


def parse_swaybg_path(lines, username: str):
    """Extrae la imagen de un proceso swaybg propio de una salida `ps -eo user,args`.

    Devuelve la ruta (str) o None. Ignora procesos de otros usuarios y
    líneas donde 'swaybg' no sea el ejecutable.
    """
    for line in lines:
        parts = line.split(None, 1)
        if len(parts) != 2 or parts[0] != username:
            continue
        try:
            tokens = shlex.split(parts[1])
        except ValueError:
            continue
        if not tokens or Path(tokens[0]).name != "swaybg":
            continue
        for i, tok in enumerate(tokens):
            if tok in ("-i", "--image") and i + 1 < len(tokens):
                candidate = Path(os.path.expanduser(tokens[i + 1]))
                if _usable_file(candidate):
                    return str(candidate)
                if tok.startswith("--image="):
                    pass
            if tok.startswith("--image="):
                candidate = Path(os.path.expanduser(tok.split("=", 1)[1]))
                if _usable_file(candidate):
                    return str(candidate)
    return None


def get_current_wall() -> str:
    """Ruta del fondo original actualmente puesto, o '' si no se puede saber."""
    # 1. awww / swww: "currently displaying: image: /ruta"
    for bin_name in ("awww", "swww"):
        try:
            out = subprocess.check_output(
                [bin_name, "query"], stderr=subprocess.DEVNULL, text=True
            )
            m = re.search(r"image:\s*(.+)", out)
            if m:
                p = Path(m.group(1).strip())
                if _usable_file(p):
                    return str(p)
        except Exception:
            pass

    # 2. swaybg en ejecución ( solo procesos del usuario actual )
    try:
        username = pwd.getpwuid(os.getuid()).pw_name
        ps = subprocess.check_output(
            ["ps", "-eo", "user,args"], stderr=subprocess.DEVNULL, text=True
        )
        found = parse_swaybg_path(ps.splitlines(), username)
        if found:
            return found
    except Exception:
        pass

    # 3. Cachés que TypeTest/fondo dejan con la ruta ORIGINAL elegida.
    for cf in (
        HOME / ".cache" / "fondo_current",
        HOME / ".cache" / "current_wallpaper",
        HOME / ".local" / "state" / "typetest" / "fondo_current",
    ):
        try:
            if cf.is_file():
                val = cf.read_text(errors="ignore").strip()
                if val:
                    p = Path(os.path.expanduser(val))
                    if _usable_file(p):
                        return str(p)
        except Exception:
            continue

    return ""
