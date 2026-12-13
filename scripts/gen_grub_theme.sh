#!/bin/sh
# Genera imágenes, logos, fotogramas y fuentes del tema de GRUB «macdots»
# (extras/grub/macdots). theme.txt y 99_macdots se editan a mano.
# Necesita ImageMagick, rsvg-convert, grub-mkfont, python3, Inter, JetBrainsMono
# Nerd Font, Noto Sans CJK y los iconos Papirus.
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
out=$repo/extras/grub/macdots
inter=${INTER:-$(fc-match -f '%{file}' 'Inter Variable')}
mono=${MONO:-$(fc-match -f '%{file}' 'JetBrainsMono Nerd Font')}
papirus=${PAPIRUS:-/usr/share/icons/Papirus/64x64}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
rm -rf "$out/icons" "$out/intro"
mkdir -p "$out/icons" "$out/intro"
rm -f "$out"/*.png "$out"/*.pf2

# ── Fondo: la M apartada a la derecha, donde nunca queda texto encima ──
base='#03060c'
magick "$repo/samples/sample-01.jpg" -resize '1728x972!' \
  \( -size 1728x972 xc:white \
     \( -size 972x620 gradient:black-white -rotate -90 \) -geometry +0+0 -composite \
     \( -size 1728x90 gradient:black-white \) -gravity north -compose multiply -composite \
     \( -size 1728x90 gradient:white-black \) -gravity south -compose multiply -composite \
  \) -alpha off -compose copy_opacity -composite "PNG32:$tmp/m.png"
magick -size 1920x1080 "xc:$base" "$tmp/m.png" -geometry +330+54 -composite \
  -strip -depth 8 "PNG24:$out/background.png"

# ── Botones: tarjeta negra como la shell y blanca al elegirla, en 9 piezas ──
slices() { # prefijo archivo_40x40
  for y in n c s; do
    for x in w c e; do
      case $y$x in cc) p=c ;; c*) p=$x ;; *c) p=$y ;; *) p=$y$x ;; esac
      case $x in w) ox=0 w=10 ;; c) ox=10 w=20 ;; e) ox=30 w=10 ;; esac
      case $y in n) oy=0 h=10 ;; c) oy=10 h=20 ;; s) oy=30 h=10 ;; esac
      magick "$2" -crop "${w}x${h}+${ox}+${oy}" +repage "PNG32:$out/$1_$p.png"
    done
  done
}
magick -size 40x40 xc:none -fill '#0d0d10f2' -stroke '#ffffff1f' -strokewidth 1 \
  -draw 'roundrectangle 0.5,0.5 38.5,38.5 10,10' "PNG32:$tmp/card.png"
magick -size 40x40 xc:none -fill '#ededed' -draw 'roundrectangle 0,0 39,39 10,10' "PNG32:$tmp/sel.png"
slices item "$tmp/card.png"
slices select "$tmp/sel.png"

# ── Logos oficiales en una ficha oscura (se ven igual elegida o no) ──
ficha() { # nombre logo.png
  magick -size 36x36 xc:none -fill '#1c1c22' -stroke '#ffffff24' -draw 'roundrectangle 0.5,0.5 35,35 9,9' \
    "$2" -gravity center -composite "PNG32:$out/icons/$1.png"
}
svg() { # nombre archivo.svg
  rsvg-convert -a -w 26 -h 26 "$2" -o "$tmp/l.png"
  ficha "$1" "$tmp/l.png"
}
glifo() { # nombre carácter color
  magick -background none -fill "$3" -font "$mono" -pointsize 40 label:"$2" -trim +repage \
    -resize 22x22 "PNG32:$tmp/l.png"
  ficha "$1" "$tmp/l.png"
}
# class de GRUB : logo de Papirus
for par in arch:archlinux artix:artix ubuntu:ubuntu kubuntu:xubuntu xubuntu:xubuntu debian:debian \
  devuan:devuan fedora:fedora rhel:rhel opensuse:opensuse manjaro:manjaro manjarolinux:manjaro \
  endeavouros:endeavouros linuxmint:linux-mint pop:pop-os kali:kali-linux nixos:nixos \
  void:void alpine:alpine zorin:zorin mx:mx solus:solus deepin:deepin parrot:parrot steamos:steamos \
  freebsd:freebsd windows:windows; do
  svg "${par%%:*}" "$papirus/apps/distributor-logo-${par#*:}.svg"
done
svg cachyos /usr/share/icons/cachyos.svg
svg gentoo "$papirus/apps/icon_gentoo_small.svg"
for n in macos macosx osx; do
  glifo $n "$(printf '\357\205\271')" '#ffffff' # la manzana
done
glifo usb "$(printf '\357\212\207')" '#ededed'
glifo os "$(printf '\357\202\240')" '#a0a0a0' # disco
glifo gnu-linux "$(printf '\357\205\274')" '#ffffff' # Tux
glifo snapshots "$(printf '\357\207\232')" '#a0a0a0' # reloj hacia atrás

# ── Entrada: la M-A-C girando y fundido al menú (JPG: GRUB los lee antes) ──
n=0
frame() { # imagen
  magick "$1" -strip -interlace none -sampling-factor 4:2:0 -quality 88 "$out/intro/$(printf '%02d' $n).jpg"
  n=$((n + 1))
}
for i in $(seq 0 3 81) 83; do
  magick -size 1920x1080 xc:'#08080a' "$repo/extras/plymouth/macdots/f$i.png" \
    -gravity center -composite "PNG24:$tmp/f.png"
  frame "$tmp/f.png"
done
for k in 25 50 75 90 100; do
  magick "$tmp/f.png" "$out/background.png" -define compose:args=$k -compose blend -composite "PNG24:$tmp/x.png"
  frame "$tmp/x.png"
done

# ── Fuentes: latín (también polaco y turco), cirílico y flechas ──
for s in 15 22 36; do
  grub-mkfont -n MacDots -s "$s" -r 0x20-0x17f,0x400-0x4ff,0x2026-0x2026,0x2190-0x2193 -o "$out/inter$s.pf2" "$inter"
done
# Chino, japonés y coreano: solo las letras que usan las frases de i18n/grub.jsonl
# (lo que no esté, GRUB lo toma de unicode.pf2). El instalador copia una sola.
cjk=${CJK:-$(fc-match -f '%{file}' 'Noto Sans CJK SC')}
for par in zh:9:2 ja:10:0 ko:11:1; do
  idioma=${par%%:*}
  resto=${par#*:}
  rangos=$(python3 -I -c 'import json, sys
letras = {ord(c) for l in open(sys.argv[1], encoding="utf-8") for c in json.loads(l)[int(sys.argv[2])]}
print(",".join(f"{n:#x}-{n:#x}" for n in sorted(letras) if n > 0x2fff))' "$repo/i18n/grub.jsonl" "${resto%:*}")
  for s in 15 22 36; do
    grub-mkfont -n 'MacDots CJK' -i "${resto#*:}" -s "$s" -r "0x20-0x7e,0x2026-0x2026,0x2190-0x2193,$rangos" \
      -o "$out/cjk-$idioma$s.pf2" "$cjk"
  done
done
# La consola (teclas «e» y «c») usa la última fuente cargada, en orden
# alfabético: tiene que ser monoespaciada.
grub-mkfont -n MacDotsMono -s 18 -r 0x20-0x17f,0x2022-0x2022,0x2190-0x2193,0x2500-0x257f,0x25b2-0x25bc -o "$out/zmono18.pf2" "$mono"
