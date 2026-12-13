---
name: arch-admin
description: Administer Arch Linux: pacman, systemd, journalctl, disk cleanup, drivers, and diagnosis.
---
# Arch Linux

## Commands
- Packages: `sudo pacman -Syu`, `pacman -Qi/-Ql/-Qo`, orphans `pacman -Qdtq`, AUR with the installed helper.
- Before removing: `pacman -Rns --print PACKAGE` and review the list.
- Services: `systemctl status|enable --now|restart`, `journalctl -u SVC -b -n 80 --no-pager`, `journalctl -p err -b`.
- Disk: `du -xh --max-depth=1 ~ | sort -hr | head`, `sudo paccache -rk1`, `sudo journalctl --vacuum-size=200M`.
- Hardware: `lspci -k`, `nvidia-smi`, `sensors`, `dmesg -T | tail`.
- Mirrors: use `reflector` or your distribution's tool.

## Rules
- Diagnose before changing: read the real error.
- Standard paths: `~/.config`, `~/.cache`, `~/.local`.
- User services: `~/.config/systemd/user` + `systemctl --user enable`.
- Before touching `/etc`: `sudo cp -a file file.bak-$(date +%F)`.
- Disks, partitions, and boot: explain the risk and ask for approval.
- Record each relevant change and how to roll it back.
