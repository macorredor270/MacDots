"""Kitty kitten: pastes clipboard text, or the latest screenshot path if clipboard holds an image."""

import glob
import os
import subprocess
from kitty.clipboard import get_clipboard_string
from kittens.tui.handler import result_handler


def main(args: list[str]) -> None:
    pass


def _clipboard_has_image() -> bool:
    try:
        out = subprocess.check_output(
            ["wl-paste", "--list-types"],
            stderr=subprocess.DEVNULL,
            timeout=1,
        )
        return any(line.startswith(b"image/") for line in out.splitlines())
    except Exception:
        return False


def _latest_screenshot() -> str | None:
    pattern = os.path.expanduser("~/Pictures/Screenshots/*.png")
    files = glob.glob(pattern)
    if not files:
        return None
    return max(files, key=os.path.getmtime)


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
    if _clipboard_has_image():
        path = _latest_screenshot()
        if path:
            w.paste_with_actions(path)
