#!/usr/bin/env python3
"""PreToolUse(Bash): safety net. Blocks only catastrophic commands.

It is not a sandbox: an obfuscated command or an external script can bypass it.
"""
import json
import os
import re
import shlex
import sys
from pathlib import Path

HOME = str(Path.home())
PWD = os.getcwd()
SYSTEM_DIRS = {"/", "/home", "/etc", "/usr", "/bin", "/sbin", "/lib", "/lib64",
               "/boot", "/var", "/opt", "/root", "/sys", "/proc", "/dev", "/srv"}
USER_DIRS = {HOME} | {
    f"{HOME}/{d}" for d in
    (".config", ".local", "Documents", "Downloads", "Pictures", "Projects", "Desktop")
}
PROTECTED = SYSTEM_DIRS | USER_DIRS
DANGEROUS_RELATIVE = {".", "..", "*", "./", "../", "./*", "../*"}

# Real disks (not /dev/null or image files)
DISK = r"/dev/(?:sd|nvme|vd|hd|mmcblk|disk/|mapper/|md\d|dm-)"
ARGS = r"[^;&|\n]*"

DISK_CHECKS = [
    (rf"\bdd\b{ARGS}\bof=['\"]?{DISK}", "dd writing to a disk"),
    (rf"\b(?:mkfs(?:\.\w+)?|mke2fs|mkswap|blkdiscard|shred)\b{ARGS}{DISK}", "formatting or destroying a disk"),
    (r"\bwipefs\b", "wipefs"),
    (rf">\s*['\"]?{DISK}", "redirection to a disk"),
    (rf"\bsgdisk\b{ARGS}\s(?:-[Zzodn](?=[\s\d=:]|$)|--zap|--clear|--delete|--new)", "sgdisk changing partitions"),
    (rf"\bparted\b{ARGS}\b(?:mklabel|mktable|mkpart|rm|resizepart)\b", "parted changing partitions"),
    (rf"\b(?:s?fdisk|cfdisk|gdisk)\b(?!{ARGS}\s(?:-l|--list|-d|--dump)\b){ARGS}{DISK}", "editing the partition table"),
    (r"\bcryptsetup\b[^;&|\n]*\b(?:luksFormat|erase|luksErase)\b", "destructive cryptsetup"),
    (r"\bnvme\s+(?:format|sanitize)\b", "NVMe erase"),
    (r"\bchmod\s+-R\s+0?777\s+/(?:\s|$)", "chmod -R 777 /"),
    (r"\bchown\s+-R\s+\S+\s+/(?:\s|$)", "chown -R on /"),
    (r":\(\)\s*\{\s*:\s*\|\s*:\s*&\s*\}\s*;\s*:", "fork bomb"),
]


def norm(token):
    """Return a comparable path: expand ~, $HOME, ${HOME}, $PWD, and ${PWD}."""
    t = token.strip("'\"`")
    t = re.sub(r"^(?:~|\$home|\$\{home\})(?=/|$)", HOME, t, flags=re.I)
    t = re.sub(r"^(?:\$pwd|\$\{pwd\})(?=/|$)", PWD, t, flags=re.I)
    if not t.startswith("/"):
        return t
    return re.sub(r"/+", "/", t).rstrip("/*") or "/"


def rm_danger(args):
    try:
        toks = shlex.split(args, posix=True)
    except ValueError:
        toks = args.split()
    if "--no-preserve-root" in toks:
        return True
    recursive = any(
        t == "--recursive" or (t.startswith("-") and not t.startswith("--") and "r" in t.lower())
        for t in toks
    )
    if not recursive:
        return False
    values = [t for t in toks if not t.startswith("-")]
    if any(norm(t) in PROTECTED for t in values):
        return True
    return any(t in DANGEROUS_RELATIVE for t in values)


def check(cmd):
    """Return the block reason, or None when the command passes."""
    for m in re.finditer(r"\brm\b([^;&|\n]*)", cmd):
        if rm_danger(m.group(1)):
            return "recursive rm on a protected path (system, ~, or your main folders)"
    return next((why for pat, why in DISK_CHECKS if re.search(pat, cmd)), None)


if __name__ == "__main__":
    try:
        command = json.load(sys.stdin).get("tool_input", {}).get("command", "") or ""
    except Exception:
        sys.exit(0)
    reason = check(command)
    if reason:
        sys.stderr.write(
            f"🛡️ guard.py blocked the command: {reason}. "
            "⚠️ Risk of data loss. If you really want it, run it yourself with `!`.\n"
        )
        sys.exit(2)
    sys.exit(0)
