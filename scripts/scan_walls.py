#!/usr/bin/env python3
"""Escáner de fondos para el selector de TypeTest (Fondos.tsx).

Contrato:
- Sin argumentos: emite NDJSON por stdout:
    {"type":"meta","current":...,"current_real":...,"dirs":[{path,label,short}]}
    {"type":"item","path":...,"real_path":...,"thumb":...,"name":...,"root":...,"category":...}
    {"type":"done"}
  Se escanean TODAS las raíces configuradas (sin corte tras la primera).
- --add <ruta> / --remove <ruta>: modifica la configuración persistente en
  ~/.local/state/typetest-fondos/dirs.json e imprime el array JSON de dirs.
- --list: imprime el array JSON de dirs actuales.

Las carpetas se siembran (primera vez) desde las carpetas que `fondo` ya
tenía configuradas (~/.local/state/fondos/carpetas) y desde los directorios
habituales, nunca desde cachés ni copias ajustadas (ver _wallcommon).
"""
import hashlib
import json
import os
import random
import re
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from _wallcommon import HOME, get_current_wall, is_cache_path

CACHE_DIR = HOME / ".cache" / "typetest-thumbs"
CACHE_DIR.mkdir(parents=True, exist_ok=True)
CONFIG_DIR = HOME / ".local" / "state" / "typetest-fondos"
CONFIG_FILE = CONFIG_DIR / "dirs.json"
EXTS = {".jpg", ".jpeg", ".png", ".webp"}
THUMB_MAX_AGE_DAYS = 30

try:
    import gi

    gi.require_version("GdkPixbuf", "2.0")
    from gi.repository import GdkPixbuf

    HAS_PIXBUF = True
except Exception:
    HAS_PIXBUF = False


def emit(obj: dict):
    sys.stdout.write(json.dumps(obj, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def dir_obj(p: Path) -> dict:
    path = str(p)
    try:
        short = "~/" + str(p.relative_to(HOME))
    except ValueError:
        short = path
    return {"path": path, "label": p.name or path, "short": short}


def _seed_dirs(current_wall: str) -> list:
    dirs = []

    def add_dir(p: Path):
        if p.is_dir() and not is_cache_path(p) and p != HOME and str(p) not in dirs:
            dirs.append(str(p))

    # Carpetas que el binario `fondo` ya tenía configuradas por el usuario.
    carpetas_file = HOME / ".local" / "state" / "fondos" / "carpetas"
    try:
        if carpetas_file.is_file():
            for line in carpetas_file.read_text(errors="ignore").splitlines():
                line = line.strip()
                if line:
                    add_dir(Path(os.path.expanduser(line)))
    except Exception:
        pass

    if current_wall:
        add_dir(Path(current_wall).parent)

    for candidate in [
        HOME / "Pictures" / "wallpapers",
        HOME / "Wallpapers",
        HOME / "wallpapers",
        HOME / "Fondos",
        HOME / "fondos",
        HOME / "Imágenes" / "Wallpapers",
        HOME / "dotfiles" / "wallpapers",
        HOME / ".local" / "share" / "wallpapers",
    ]:
        add_dir(candidate)

    return [dir_obj(Path(d)) for d in dirs]


def load_dirs(current_wall: str = "") -> list:
    if CONFIG_FILE.is_file():
        try:
            raw = json.loads(CONFIG_FILE.read_text(errors="ignore") or "[]")
            paths = [str(p) for p in raw]
            return [dir_obj(Path(p)) for p in paths if Path(p).is_dir()]
        except Exception:
            pass
    dirs = _seed_dirs(current_wall)
    save_dirs(dirs)
    return dirs


def save_dirs(dirs: list) -> list:
    CONFIG_DIR.mkdir(parents=True, exist_ok=True)
    CONFIG_FILE.write_text(
        json.dumps([d["path"] for d in dirs], ensure_ascii=False, indent=2)
    )
    return dirs


def add_dir(path_str: str, current_wall: str = "") -> list:
    dirs = load_dirs(current_wall)
    p = Path(os.path.expanduser(path_str))
    try:
        p = p.resolve()
    except Exception:
        pass
    if p.is_dir() and not is_cache_path(p) and all(d["path"] != str(p) for d in dirs):
        dirs.append(dir_obj(p))
    return save_dirs(dirs)


def remove_dir(path_str: str, current_wall: str = "") -> list:
    dirs = [d for d in load_dirs(current_wall) if d["path"] != path_str]
    return save_dirs(dirs)


def want_subdirs() -> bool:
    """Respeta ~/.local/state/fondos/subcarpetas ('si'/'no') del binario fondo."""
    pref = HOME / ".local" / "state" / "fondos" / "subcarpetas"
    try:
        if pref.is_file():
            return pref.read_text(errors="ignore").strip().lower() in ("si", "sí", "yes", "1", "true")
    except Exception:
        pass
    return True


def clean_old_thumbs():
    cutoff = time.time() - THUMB_MAX_AGE_DAYS * 86400
    try:
        for f in CACHE_DIR.glob("*.jpg"):
            try:
                if f.stat().st_mtime < cutoff:
                    f.unlink(missing_ok=True)
            except OSError:
                continue
    except Exception:
        pass


def clean_display_name(stem: str) -> str:
    if re.fullmatch(r"[0-9a-fA-F]{12,}", stem):
        return ""
    # Los generadores y galerías añaden identificadores que no dicen nada.
    m = re.match(r"(Gemini)_Generated_Image_(\w{4})", stem)
    if m:
        return f"{m[1]} {m[2]}"
    stem = re.sub(r"[-_ ]*(wallhaven)[-_ ]+(\w+)", r" \1 \2", stem)
    stem = re.sub(r"[-_ ]*\d{3,4}x\d{3,4}(\(\d+\))?$", "", stem)
    return re.sub(r"[-_ ]+", " ", stem).strip()


def content_key(path: Path) -> tuple[int, str]:
    """Tamaño y huella del principio: basta para descartar copias idénticas."""
    with path.open("rb") as fh:
        return path.stat().st_size, hashlib.sha1(fh.read(65536)).hexdigest()


def make_thumb(src: Path) -> str:
    try:
        st = src.stat()
    except OSError:
        return ""

    # t4: las de antes podían haber salido en gris (PNG con transparencia).
    key = hashlib.sha1(f"t4:{src}:{st.st_mtime_ns}".encode()).hexdigest()[:16]
    dst = CACHE_DIR / f"{key}.jpg"
    if dst.is_file() and dst.stat().st_size > 0:
        return str(dst)

    if HAS_PIXBUF:
        try:
            pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(str(src), 320, 180, True)
            if pb is not None and pb.get_has_alpha():
                # El JPEG de GdkPixbuf sale en gris si la imagen trae canal alfa:
                # se aplana antes sobre un fondo opaco.
                w, h = pb.get_width(), pb.get_height()
                plano = GdkPixbuf.Pixbuf.new(GdkPixbuf.Colorspace.RGB, False, 8, w, h)
                plano.fill(0x101010FF)
                pb.composite(plano, 0, 0, w, h, 0, 0, 1, 1, GdkPixbuf.InterpType.BILINEAR, 255)
                pb = plano
            if pb is not None:
                pb.savev(str(dst), "jpeg", ["quality"], ["82"])
                if dst.is_file():
                    return str(dst)
        except Exception:
            pass

    try:
        from PIL import Image

        with Image.open(src) as im:
            im = im.convert("RGB")
            im.thumbnail((320, 180))
            im.save(dst, "JPEG", quality=82)
        return str(dst)
    except Exception:
        pass

    for cmd in [
        ["magick", str(src), "-thumbnail", "320x180^", "-gravity", "center", "-extent", "320x180", "-quality", "82", str(dst)],
        ["ffmpeg", "-y", "-loglevel", "error", "-i", str(src), "-vf", "scale=320:180:force_original_aspect_ratio=increase,crop=320:180", "-frames:v", "1", str(dst)],
    ]:
        try:
            subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            if dst.is_file():
                return str(dst)
        except Exception:
            continue

    return ""


def iter_wallpaper_paths(dirs: list):
    """Genera (path, real_path, root) deduplicados por real_path para todas las raíces."""
    subdirs_ok = want_subdirs()
    seen_real = set()
    seen_content = set()

    for d in dirs:
        root = Path(d["path"])
        if not root.is_dir():
            continue
        for dirpath, dirnames, filenames in os.walk(root):
            dirnames[:] = [x for x in dirnames if not x.startswith(".")]
            if not subdirs_ok and Path(dirpath) != root:
                dirnames[:] = []
                continue
            for fn in sorted(filenames):
                p = Path(dirpath) / fn
                if is_cache_path(p) or p.suffix.lower() not in EXTS or p.stem.lower().startswith("avatar"):
                    continue
                real = os.path.realpath(p)
                if real in seen_real:
                    continue
                seen_real.add(real)
                try:
                    key = content_key(p)
                except OSError:
                    continue
                if key in seen_content:
                    continue
                seen_content.add(key)
                yield p, real, root


def main():
    argv = sys.argv[1:]

    if argv and argv[0] in ("--add", "--remove") and len(argv) == 2:
        current = get_current_wall()
        if argv[0] == "--add":
            dirs = add_dir(argv[1], current)
        else:
            dirs = remove_dir(argv[1], current)
        print(json.dumps(dirs, ensure_ascii=False))
        return

    if argv and argv[0] == "--list":
        print(json.dumps(load_dirs(get_current_wall()), ensure_ascii=False))
        return

    if argv and argv[0] == "--random":
        dirs = load_dirs(get_current_wall())
        candidates = [(str(p), real) for p, real, _ in iter_wallpaper_paths(dirs)]
        if not candidates:
            print("{}")
            return
        path, real = random.choice(candidates)
        print(json.dumps({"path": path, "real_path": real}, ensure_ascii=False))
        return

    clean_old_thumbs()

    current = get_current_wall()
    current_real = os.path.realpath(current) if current else ""
    dirs = load_dirs(current)
    emit(
        {
            "type": "meta",
            "current": current,
            "current_real": current_real,
            "dirs": dirs,
        }
    )

    for p, real, root in iter_wallpaper_paths(dirs):
        thumb = make_thumb(p)
        if not thumb:
            continue
        try:
            rel = p.parent.relative_to(root)
            cat = rel.parts[0] if rel.parts else root.name
        except ValueError:
            cat = root.name
        emit(
            {
                "type": "item",
                "path": str(p),
                "real_path": real,
                "thumb": thumb,
                "name": clean_display_name(p.stem),
                "root": str(root),
                "category": cat,
            }
        )

    emit({"type": "done"})


if __name__ == "__main__":
    main()
