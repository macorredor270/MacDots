#!/usr/bin/env python3
"""Two-line status bar. It also stores plan usage for the start panel and the session selector."""
import json, os, re, shutil, subprocess, sys, time, unicodedata
from pathlib import Path

CL = Path(os.environ.get("CLAUDE_CONFIG_DIR") or Path.home() / ".claude")
ANSI = re.compile(r"\033\[[0-9;]*m")


def rgb(hexa):
    return ";".join(str(int(hexa[i:i + 2], 16)) for i in (0, 2, 4))


AZUL, CLARO, TEXTO, GRIS, TENUE = map(rgb, ("5c9ae6", "8ab8f2", "d0d4da", "8b929c", "3d4654"))
VERDE, AMBAR, ROJO, ROSA, FONDO = map(rgb, ("7ec699", "e5c07b", "e06c75", "c792ea", "253041"))

d = json.load(sys.stdin)


def get(*keys):
    o = d
    for k in keys:
        o = o.get(k) if isinstance(o, dict) else None
    return o


def c(color, t, bold=False):
    return f"\033[{'1;' if bold else ''}38;2;{color}m{t}\033[0m"


def pill(bg, color, t):
    """Rounded label (needs a Nerd Font, like the prompt)."""
    return f"{c(bg, chr(0xe0b6))}\033[1;38;2;{color};48;2;{bg}m{t}\033[0m{c(bg, chr(0xe0b4))}"


def width(t):
    return sum(0 if unicodedata.combining(x) or x in "️‍" else
               2 if unicodedata.east_asian_width(x) in "WF" else 1 for x in ANSI.sub("", t))


def level(p):
    return VERDE if p < 50 else (AMBAR if p < 80 else ROJO)


COLUMNS = int(os.environ.get("COLUMNS") or shutil.get_terminal_size((160, 24)).columns) - 4
COMPACT = COLUMNS < 105  # narrow window: shorter bars and less text, without losing blocks


def meter(label, p, n=10):
    n = 5 if COMPACT else n
    p = int(p or 0)
    filled = min(n, (p * n + 99) // 100)
    return f"{c(GRIS, label)} {c(level(p), '━' * filled)}{c(TENUE, '─' * (n - filled))} {c(level(p), f'{p:>3}%', True)}"


def left(ts):
    s = int(ts - time.time())
    dd, h, m = s // 86400, s % 86400 // 3600, s % 3600 // 60
    return f"{dd}d {h}h" if dd else (f"{h}h {m:02d}m" if h else f"{m}m")


def tok(n):
    return f"{n / 1e6:.1f}M" if n >= 1e6 else (f"{n // 1000}k" if n >= 1000 else str(n))


# Claude Code does not send plan usage until the first reply; until then use the last cache.
try:
    saved = json.loads((CL / "state/usage-cache.json").read_text()).get("rate_limits") or {}
except (OSError, ValueError):
    saved = {}
limits = {**saved, **(d.get("rate_limits") or {})}

# cache for the start panel and the session selector
if d.get("rate_limits"):
    try:
        st = CL / "state"
        st.mkdir(parents=True, exist_ok=True)
        tmp = st / f"usage-cache.{os.getpid()}.tmp"
        tmp.write_text(json.dumps({"ts": int(time.time()), "rate_limits": limits,
                                   "cost": get("cost", "total_cost_usd")}))
        tmp.replace(st / "usage-cache.json")
    except OSError:
        pass


def limit(label, key):
    w = limits.get(key)
    if not w:
        return f"{c(GRIS, label)} {c(TENUE, '─' * (5 if COMPACT else 8))} {c(GRIS, 'no data yet')}"
    if (w.get("resets_at") or 0) <= time.time():
        return f"{meter(label, 0, 8)} {c(GRIS, 'reset')}"
    reset = "" if COMPACT else " " + c(GRIS, "in " + left(w["resets_at"]))
    return meter(label, w.get("used_percentage"), 8) + reset


path = get("workspace", "project_dir") or get("workspace", "current_dir") or d.get("cwd") or os.getcwd()
project = "~" if path == str(Path.home()) else os.path.basename(path)
try:
    branch = subprocess.run(["git", "-C", path, "symbolic-ref", "--short", "HEAD"],
                            capture_output=True, text=True, timeout=0.5).stdout.strip()
except (OSError, subprocess.SubprocessError):
    branch = ""

model = get("model", "display_name") or "Claude"
if get("effort", "level"):
    model += f" · {get('effort', 'level')}"
context = meter("ctx", get("context_window", "used_percentage"))
if get("context_window", "context_window_size") and not COMPACT:
    context += c(GRIS, f" {tok(get('context_window', 'total_input_tokens') or 0)}"
                       f"/{tok(get('context_window', 'context_window_size'))}")

line1 = [pill(AZUL, rgb("0f1419"), f"✦ {model}"),
         pill(FONDO, ROSA, f"📁 {project}") + (c(GRIS, f"  ⎇ {branch}") if branch else ""),
         context]
session = [f"${get('cost', 'total_cost_usd') or 0:.2f}", f"{int((get('cost', 'total_duration_ms') or 0) // 60000)} min"]
if get("prompt_cache", "hit_ratio") is not None and not COMPACT:
    session.append(f"cache {int(get('prompt_cache', 'hit_ratio') * 100)}%")
summary = c(GRIS, " · ".join(session))
added, removed = get("cost", "total_lines_added") or 0, get("cost", "total_lines_removed") or 0
if (added or removed) and not COMPACT:
    summary += f"  {c(VERDE, f'+{added}')} {c(ROJO, f'−{removed}')}"
line2 = [limit("5h", "five_hour"), limit("7d", "seven_day"), summary]

# columns aligned across both lines; in narrow windows drop the last one instead of wrapping
separator = c(TENUE, "  │  ")
rows = [line1, line2]
while True:
    widths = [max(width(f[i]) for f in rows) for i in range(len(rows[0]))]
    if len(widths) == 1 or sum(widths) + 5 * (len(widths) - 1) <= COLUMNS:
        break
    rows = [f[:-1] for f in rows]
for row in rows:
    cells = [t + " " * (n - width(t)) for t, n in zip(row, widths)]
    print(separator.join(cells).rstrip())
