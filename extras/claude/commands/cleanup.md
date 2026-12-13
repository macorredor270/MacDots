---
description: Clean safe caches (pacman, yay, journal, thumbnails) and report the space freed
allowed-tools: Bash(*)
disable-model-invocation: true
---
Measure `df -h /` before. Clean only regenerable caches with non-interactive sudo: `sudo paccache -rk1` (if missing, `sudo pacman -Sc --noconfirm`), the yay cache (`${XDG_CACHE_HOME:-$HOME/.cache}/yay`), `sudo journalctl --vacuum-size=200M`, and `${XDG_CACHE_HOME:-$HOME/.cache}/thumbnails`. Do not touch data in `$HOME` or projects. Measure `df -h /` afterwards and answer in 4 lines: before, after, freed, and what was cleaned.
