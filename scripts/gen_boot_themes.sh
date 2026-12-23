#!/bin/sh
# Builds the images of the rEFInd, Syslinux and UKI themes with the look of the GRUB one.
# Needs ImageMagick, rsvg-convert, Papirus, Inter and JetBrainsMono Nerd Font.
set -eu
repo=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
out=$repo/extras/refind/macdots
inter=$(fc-match -f '%{file}' 'Inter Variable')
mono=$(fc-match -f '%{file}' 'JetBrainsMono Nerd Font')
papirus=${PAPIRUS:-/usr/share/icons/Papirus/64x64}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
rm -rf "$out"
mkdir -p "$out/icons"

# Background of GRUB with the title where GRUB draws it.
magick "$repo/extras/grub/macdots/background.png" -font "$inter" -pointsize 54 -fill '#ededed' \
  -annotate +154+165 MacDots -strip "PNG24:$out/background.png"

# Selected: the white card of GRUB.
for par in big:144:28 small:64:14; do
  name=${par%%:*} rest=${par#*:}
  side=${rest%:*} radius=${rest#*:}
  magick -size "${side}x$side" xc:none -fill '#ededed' \
    -draw "roundrectangle 0,0 $((side - 1)),$((side - 1)) $radius,$radius" "PNG32:$out/selection_$name.png"
done

card() { # name side logo.png
  magick -size "$2x$2" xc:none -fill '#1c1c22' -stroke '#ffffff24' -strokewidth 1 \
    -draw "roundrectangle 4,4 $(($2 - 5)),$(($2 - 5)) $(($2 / 5)),$(($2 / 5))" \
    "$3" -gravity center -composite "PNG32:$out/icons/$1.png"
}
logo() { # name file.svg
  rsvg-convert -a -w 80 -h 80 "$2" -o "$tmp/l.png"
  card "$1" 128 "$tmp/l.png"
}
glyph() { # name side size character colour
  magick -background none -fill "$5" -font "$mono" -pointsize 100 label:"$4" -trim +repage \
    -resize "$3x$3" "PNG32:$tmp/l.png"
  card "$1" "$2" "$tmp/l.png"
}
for par in arch:archlinux artix:artix ubuntu:ubuntu kubuntu:xubuntu xubuntu:xubuntu debian:debian \
  devuan:devuan fedora:fedora redhat:rhel opensuse:opensuse manjaro:manjaro endeavouros:endeavouros \
  linuxmint:linux-mint void:void freebsd:freebsd win:windows win8:windows; do
  logo "os_${par%%:*}" "$papirus/apps/distributor-logo-${par#*:}.svg"
done
logo os_cachyos /usr/share/icons/cachyos.svg
logo os_gentoo "$papirus/apps/icon_gentoo_small.svg"
glyph os_mac 128 68 "$(printf '\357\205\271')" '#ffffff'
glyph os_linux 128 68 "$(printf '\357\205\274')" '#ffffff'
glyph os_unknown 128 60 "$(printf '\357\202\240')" '#a0a0a0'

# Buttons of the second row.
glyph func_shutdown 48 24 "$(printf '\357\200\221')" '#ededed'
glyph func_reset 48 24 "$(printf '\357\200\241')" '#ededed'
glyph func_firmware 48 24 "$(printf '\357\213\233')" '#ededed'
glyph func_about 48 24 "$(printf '\357\201\232')" '#ededed'
glyph func_exit 48 24 "$(printf '\357\202\213')" '#ededed'
glyph func_hidden 48 24 "$(printf '\357\201\260')" '#ededed'
glyph func_bootorder 48 24 "$(printf '\357\203\234')" '#ededed'
glyph tool_shell 48 24 "$(printf '\357\204\240')" '#ededed'
glyph tool_memtest 48 24 "$(printf '\357\213\233')" '#a0a0a0'
glyph tool_part 48 24 "$(printf '\357\202\240')" '#a0a0a0'

# Badges: only USB drives carry one.
glyph vol_external 48 24 "$(printf '\357\212\207')" '#ededed'
for n in internal optical net efi; do
  magick -size 48x48 xc:none "PNG32:$out/icons/vol_$n.png"
done

# Font: the 95 printable ASCII characters and one for the rest, in equal cells.
# rEFInd inverts it over dark backgrounds, so it is drawn dark to show light.
i=32
while [ "$i" -le 127 ]; do
  c=$(printf "\\$(printf '%03o' "$i")")
  [ "$i" -eq 127 ] && c='?'
  case $c in '\') c='\\' ;; '%') c='%%' ;; '@') c='\@' ;; esac
  [ "$i" -eq 32 ] && c=' '
  magick -size 11x22 xc:none -font "$mono" -pointsize 18 -fill '#2b2b2b' -gravity center \
    -annotate 0 "$c" "PNG32:$tmp/c$i.png"
  i=$((i + 1))
done
# shellcheck disable=SC2046
magick $(seq -f "$tmp/c%g.png" 32 127) +append "PNG32:$out/font.png"

# Syslinux draws its menu over a 640x480 picture; the M stays on the right.
mkdir -p "$repo/extras/syslinux" "$repo/extras/uki"
magick "$repo/extras/grub/macdots/background.png" -resize x480 -gravity east -crop 640x480+0+0 +repage \
  -strip -depth 8 "PNG24:$repo/extras/syslinux/macdots.png"
# A unified kernel image shows a BMP centred on black: the last frame of the boot animation.
magick "$repo/extras/plymouth/macdots/f83.png" -background black -flatten -strip "BMP3:$repo/extras/uki/macdots.bmp"
