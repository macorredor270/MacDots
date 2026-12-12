import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "scripts"))

import _wallcommon  # noqa: E402
import scan_walls  # noqa: E402


class CachePathTests(unittest.TestCase):
    def test_ajustes_es_cache(self):
        p = _wallcommon.HOME / ".local/state/fondos/ajustes/1920x1080/x.png"
        self.assertTrue(_wallcommon.is_cache_path(p))

    def test_wallpapers_original_no_es_cache(self):
        p = _wallcommon.HOME / "Pictures/wallpapers/foto.jpg"
        self.assertFalse(_wallcommon.is_cache_path(p))

    def test_thumbs_es_cache(self):
        p = _wallcommon.HOME / ".cache/typetest-thumbs/x.jpg"
        self.assertTrue(_wallcommon.is_cache_path(p))


class SwaybgParseTests(unittest.TestCase):
    def test_extrae_imagen_propia(self):
        with tempfile.NamedTemporaryFile(suffix=".jpg", delete=False) as f:
            f.write(b"x")
            path = f.name
        lines = [f"m1ke /usr/bin/swaybg -i {path} -m fill"]
        self.assertEqual(_wallcommon.parse_swaybg_path(lines, "m1ke"), path)

    def test_ignora_otra_usuario(self):
        lines = ["root /usr/bin/swaybg -i /etc/w.jpg"]
        self.assertIsNone(_wallcommon.parse_swaybg_path(lines, "m1ke"))

    def test_ignora_menciones_no_ejecutable(self):
        lines = ["m1ke vim swaybg-notes.txt"]
        self.assertIsNone(_wallcommon.parse_swaybg_path(lines, "m1ke"))


class DirsConfigTests(unittest.TestCase):
    def test_add_remove_persiste(self):
        with tempfile.TemporaryDirectory() as tmp:
            orig = scan_walls.CONFIG_FILE
            scan_walls.CONFIG_FILE = Path(tmp) / "dirs.json"
            try:
                with tempfile.TemporaryDirectory() as walls:
                    dirs = scan_walls.add_dir(walls)
                    self.assertIn(walls, [d["path"] for d in dirs])
                    dirs = scan_walls.remove_dir(walls)
                    self.assertNotIn(walls, [d["path"] for d in dirs])
            finally:
                scan_walls.CONFIG_FILE = orig


class IterWallpaperPathsTests(unittest.TestCase):
    def test_deduplica_por_real_path_sin_thumbnails(self):
        with tempfile.TemporaryDirectory() as tmp:
            img = Path(tmp) / "wall.jpg"
            img.write_bytes(b"fake")
            link = Path(tmp) / "alias.jpg"
            link.symlink_to(img)
            results = list(scan_walls.iter_wallpaper_paths([{"path": tmp, "label": "tmp", "short": tmp}]))
            self.assertEqual(len(results), 1)
            self.assertEqual(results[0][1], str(img.resolve()))


if __name__ == "__main__":
    unittest.main()
