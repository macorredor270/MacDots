#!/usr/bin/env python3
"""Automatic router. UserPromptSubmit: suggest a skill. PreToolUse(Agent): limit spending."""
import json
import os
import re
import sys
import time
from pathlib import Path

MAX_AGENTS = 3
CASES = [
    (r"github|gitlab|git\b", "skill `ssh-ops` if you must publish or deploy"),
    (r"ssh|vps|server|docker|container|deploy", "skill `ssh-ops`"),
    (r"pacman|systemd|journalctl|hyprland|waybar|driver|disk|partition|grub|kernel|wifi|bluetooth", "skill `arch-admin`"),
    (r"unity|hdrp|terrain|mesh|shader", "skill `unity`"),
    (r"ghidra|reversing|decompil|disassembl", "skill `reverse-ghidra`"),
    (r"web|website|landing|frontend|html|css|astro|next\.?js|tailwind", "skill `web`"),
    (r"icon|logo|image|font|texture|sprite|3d model|sound|asset|resource", "skill `assets`"),
    (r"script|app|api|bot|cli|program|automat", "skill `coding`"),
    (r"error|bug|crash|fail|broken|not working", "skill `systematic-debugging`"),
]


def cases(text):
    t = text.lower()
    return [note for pattern, note in CASES if re.search(rf"(?<![\w/.-])(?:{pattern})(?![\w-])", t)][:2]


def main(data, state):
    """Return (exit code, stdout, stderr)."""
    sid = re.sub(r"[^\w-]", "", str(data.get("session_id") or "default"))
    marker = state / f"router-{sid}"
    if data.get("hook_event_name") == "UserPromptSubmit":
        marker.unlink(missing_ok=True)
        for old in state.glob("router-*"):
            if time.time() - old.stat().st_mtime > 7 * 86400:
                old.unlink(missing_ok=True)
        found = cases(data.get("prompt", ""))
        return 0, f"Router: {' · '.join(found)}." if found else "", ""
    if data.get("tool_name") in ("Agent", "Task"):
        if re.search(r"opus|fable", str(data.get("tool_input", {}).get("model", "")), re.I):
            return 2, "", "router.py: expensive model blocked in subagents. Remove `model`."
        if data.get("agent_id"):
            return 2, "", "router.py: a subagent cannot launch other subagents."
        n = int(marker.read_text()) if marker.exists() else 0
        if n >= MAX_AGENTS:
            return 2, "", f"router.py: already {MAX_AGENTS} agents in this message. Do it yourself."
        marker.write_text(str(n + 1))
    return 0, "", ""


if __name__ == "__main__":
    try:
        folder = Path(os.environ.get("CLAUDE_CONFIG_DIR") or Path.home() / ".claude") / "state"
        folder.mkdir(parents=True, exist_ok=True)
        code, output, error = main(json.load(sys.stdin), folder)
    except Exception:
        sys.exit(0)
    if output:
        print(output)
    if error:
        print(error, file=sys.stderr)
    sys.exit(code)
