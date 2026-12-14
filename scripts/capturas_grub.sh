#!/usr/bin/env sh
# Captura el menú de arranque real: GRUB con el tema, dentro de una máquina
# virtual de usar y tirar (qemu + OVMF + grub-mkstandalone).
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
tema=$repo/extras/grub/macdots
salida=$repo/docs/assets/galeria
d=$(mktemp -d /tmp/grubvm.XXXXXX)
trap 'rm -rf "$d"' EXIT
mkdir -p "$d/disk/EFI/BOOT" "$salida"
{
  echo 'insmod all_video; insmod gfxterm; insmod gfxmenu; insmod png'
  echo 'set gfxmode=1920x1080; set gfxpayload=keep'
  for f in "$tema"/*.pf2; do echo "loadfont (memdisk)/t/$(basename "$f")"; done
  echo 'terminal_output gfxterm; set theme=(memdisk)/t/theme.txt; export theme; set timeout=90'
  for e in "CachyOS Linux:cachyos" "CachyOS · instantáneas:snapshots" "Windows 11:windows" "Debian:debian" "USB:usb"; do
    echo "menuentry \"${e%:*}\" --class ${e#*:} { true }"
  done
} >"$d/grub.cfg"
set -- "boot/grub/grub.cfg=$d/grub.cfg"
for f in $(cd "$tema" && find . -type f -not -path './intro/*' | sed 's|^\./||'); do set -- "$@" "t/$f=$tema/$f"; done
grub-mkstandalone -O x86_64-efi -o "$d/disk/EFI/BOOT/BOOTX64.EFI" "$@"
cp /usr/share/edk2/x64/OVMF_VARS.4m.fd "$d/vars.fd"
python3 - "$d" <<'PY'
import json, socket, subprocess, sys, time
d = sys.argv[1]
q = subprocess.Popen(["qemu-system-x86_64", "-machine", "q35", "-m", "512", "-display", "none", "-vga", "none",
    "-device", "VGA,edid=on,xres=1920,yres=1080", "-nic", "none",
    "-drive", "if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd",
    "-drive", f"if=pflash,format=raw,file={d}/vars.fd", "-drive", f"file=fat:rw:{d}/disk,format=raw",
    "-qmp", f"unix:{d}/qmp,server,nowait"])
time.sleep(2)
s = socket.socket(socket.AF_UNIX)
s.connect(f"{d}/qmp")
f = s.makefile("rw")

def orden(nombre, **args):
    f.write(json.dumps({"execute": nombre, "arguments": args}) + "\n")
    f.flush()
    while True:
        r = json.loads(f.readline())
        if "return" in r or "error" in r:
            return r

f.readline()
orden("qmp_capabilities")
time.sleep(18)
for _ in range(2):
    orden("send-key", keys=[{"type": "qcode", "data": "down"}])
    time.sleep(0.5)
time.sleep(3)
orden("screendump", filename=f"{d}/grub.ppm")
orden("quit")
q.wait(10)
PY
magick "$d/grub.ppm" -resize 1600x -quality 86 "$salida/grub.jpg"
echo "$salida/grub.jpg"
