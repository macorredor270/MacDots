#!/usr/bin/env python3
"""notify.py start|stop — mark the turn start and notify at the desktop after 45 s. No stdout."""
import json, os, re, subprocess, sys, time
from pathlib import Path

CL = Path(os.environ.get("CLAUDE_CONFIG_DIR") or Path.home() / ".claude")
mode = sys.argv[1] if len(sys.argv) > 1 else ""

try:
    data = json.load(sys.stdin)
except Exception:
    data = {}

# One marker per session: two open sessions must not overwrite timings.
sid = re.sub(r"[^\w-]", "", str(data.get("session_id") or "default"))
st = CL / "state"
st.mkdir(parents=True, exist_ok=True)
ts = st / f"prompt-ts-{sid}"

if mode == "start":
    ts.write_text(str(time.time()))
elif mode == "stop":
    try:
        dur = time.time() - float(ts.read_text())
    except (OSError, ValueError):
        dur = 0
    ts.unlink(missing_ok=True)
    if dur > 45:
        proj = os.path.basename(data.get("cwd") or os.getcwd()) or "~"
        cmds = [["notify-send", "-a", "Claude Code", "-i", "dialog-information",
                 "✅ Claude finished", f"{proj} · {int(dur // 60)}m{int(dur % 60):02d}s"]]
        snd = "/usr/share/sounds/freedesktop/stereo/complete.oga"
        if os.path.exists(snd):
            cmds.append(["paplay", snd])
        for cmd in cmds:
            try:
                subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            except OSError:
                pass
