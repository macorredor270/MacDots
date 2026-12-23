"""Kitty kitten: pastes clipboard text; a clipboard image is saved and its path pasted."""

import os
import subprocess
import time
from kitty.clipboard import get_clipboard_string
from kittens.tui.handler import result_handler


def main(args: list[str]) -> None:
    pass


def _save_clipboard_image() -> str | None:
    folder = os.path.expanduser("~/.cache/pasted-images")
    try:
        types = subprocess.check_output(["wl-paste", "--list-types"], stderr=subprocess.DEVNULL, timeout=1)
        if b"image/png" not in types.split():
            return None
        data = subprocess.check_output(["wl-paste", "--type", "image/png"], stderr=subprocess.DEVNULL, timeout=3)
        os.makedirs(folder, mode=0o700, exist_ok=True)
        path = os.path.join(folder, time.strftime("%Y%m%d-%H%M%S.png"))
        with open(path, "wb") as f:
            f.write(data)
        return path
    except (OSError, subprocess.SubprocessError):
        return None


@result_handler(no_ui=True)
def handle_result(args: list[str], answer: str, target_window_id: int, boss) -> None:
    w = boss.window_id_map.get(target_window_id)
    if w is None:
        return
    if w.send_paste_event():
        return
    text = get_clipboard_string()
    if text:
        w.paste_with_actions(text)
        return
    path = _save_clipboard_image()
    if path:
        w.paste_with_actions(path)
