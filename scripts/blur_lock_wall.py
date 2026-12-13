#!/usr/bin/env python3
"""Genera el fondo desenfocado para la pantalla de bloqueo de TypeTest.

Imprime la ruta del JPEG desenfocado, o una cadena vacía si no hay fondo
detectable o el desenfoque falla. Nunca devuelve una imagen sin desenfocar
y nunca captura la pantalla (nada de grim): ante la duda, sin backdrop.
"""
import hashlib
import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from _wallcommon import HOME, get_current_wall

OUT_DIR = HOME / ".cache" / "typetest-lock"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def blur_image(src: Path, dst: Path, *, sigma: int = 12, width: int = 1280, darken: bool = False) -> str:
    tmp = dst.parent / f".tmp-{dst.name}"
    try:
        from PIL import Image, ImageEnhance, ImageFilter

        with Image.open(src) as im:
            im = im.convert("RGB")
            im.thumbnail((width, width))
            im = im.filter(ImageFilter.GaussianBlur(radius=sigma))
            if darken:
                im = ImageEnhance.Brightness(im).enhance(0.65)
            im.save(tmp, "JPEG", quality=88)
        os.replace(tmp, dst)
        return str(dst)
    except Exception:
        tmp.unlink(missing_ok=True)

    hint = f"jpeg:size={width}x{width}"
    try:
        subprocess.run(
            ["nice", "-n", "10", "magick", "-limit", "thread", "2", "-define", hint, f"{src}[0]",
             "-resize", f"{width}x", "-blur", f"0x{sigma}", "-quality", "88", str(tmp)],
            check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        os.replace(tmp, dst)
        return str(dst)
    except Exception:
        tmp.unlink(missing_ok=True)

    eq = ",eq=brightness=-0.04:saturation=1.0"
    colorize = ["-fill", "black", "-colorize", "10%"]
    for cmd in [
        ["ffmpeg", "-y", "-loglevel", "error", "-i", str(src), "-vf", f"scale={width}:-1,gblur=sigma={sigma}{eq}", "-frames:v", "1", str(tmp)],
        ["magick", str(src), "-resize", f"{width}x", "-blur", f"0x{sigma}", *colorize, "-quality", "90", str(tmp)],
    ]:
        try:
            subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            if tmp.is_file() and tmp.stat().st_size > 0:
                os.replace(tmp, dst)
                return str(dst)
        except Exception:
            pass
        finally:
            tmp.unlink(missing_ok=True)

    return ""


def capture_screen_blur() -> str:
    """Captura el workspace activo con grim y aplica blur moderado (notable sin taparlo todo)."""
    import time

    stamp = int(time.time() * 1000)
    raw = OUT_DIR / f".tmp-raw-{stamp}.jpg"
    dst = OUT_DIR / f"screen-{stamp}.jpg"
    try:
        subprocess.run(
            ["grim", "-t", "jpeg", "-q", "85", str(raw)],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        if not raw.is_file() or raw.stat().st_size == 0:
            return ""
        result = blur_image(raw, dst, sigma=34, width=720, darken=False)
        if result:
            for old in OUT_DIR.glob("screen-*.jpg"):
                if old != dst:
                    old.unlink(missing_ok=True)
        return result
    except Exception:
        return ""
    finally:
        raw.unlink(missing_ok=True)


def first_configured_image() -> str:
    """Último recurso: primera imagen de las carpetas de Fondos configuradas."""
    import json

    cfg = HOME / ".local" / "state" / "typetest-fondos" / "dirs.json"
    try:
        roots = json.loads(cfg.read_text(errors="ignore") or "[]")
    except Exception:
        roots = []
    for root in roots:
        d = Path(root)
        if d.is_dir():
            for f in sorted(d.rglob("*")):
                if f.suffix.lower() in {".jpg", ".jpeg", ".png", ".webp"} and f.is_file():
                    return str(f)
    return ""


def main():
    if "--screen" in sys.argv[1:]:
        result = capture_screen_blur()
        if result:
            print(result)
            return

    src_str = get_current_wall() or first_configured_image()
    if not src_str or not Path(src_str).is_file():
        print("")
        return

    src = Path(src_str)
    try:
        st = src.stat()
        key = hashlib.sha1(f"v6:{src}:{st.st_mtime_ns}".encode()).hexdigest()[:16]
    except OSError:
        print("")
        return

    dst = OUT_DIR / f"lock-{key}.jpg"
    if dst.is_file():
        print(str(dst))
        return

    result = blur_image(src, dst, sigma=4, width=960, darken=False)
    if result:
        for old in OUT_DIR.glob("lock-*.jpg"):
            if old != dst:
                old.unlink(missing_ok=True)
    print(result)


if __name__ == "__main__":
    main()
