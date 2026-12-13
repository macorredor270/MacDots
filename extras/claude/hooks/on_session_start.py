#!/usr/bin/env python3
"""SessionStart: short panel and minimal context for Claude. No personal data."""
import json
import os
import subprocess
import sys
from datetime import datetime
from pathlib import Path

try:
    data = json.load(sys.stdin)
except Exception:
    data = {}

cwd = Path(data.get("cwd") or os.getcwd())
try:
    branch = subprocess.run(
        ["git", "-C", str(cwd), "symbolic-ref", "--short", "HEAD"],
        capture_output=True,
        text=True,
        timeout=1,
    ).stdout.strip()
except (OSError, subprocess.SubprocessError):
    branch = ""

name = cwd.name or "~"
line = f"✦ Claude Code · {datetime.now():%a %d %b %H:%M} · {name}"
if branch:
    line += f" · ⎇ {branch}"

print(json.dumps({
    "systemMessage": line,
    "hookSpecificOutput": {
        "hookEventName": "SessionStart",
        "additionalContext": "The start panel was already shown; do not repeat it.",
    },
}))
