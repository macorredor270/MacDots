#!/bin/sh
# Genera las imágenes y fuentes del tema de GRUB «macdots» (extras/grub/macdots).
# Necesita ImageMagick, grub-mkfont y la fuente Inter. theme.txt se edita a mano.
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
out=$repo/extras/grub/macdots
inter=${INTER:-$(fc-match -f '%{file}' 'Inter Variable')}
mkdir -p "$out"

# Fondo: la M de cristal, oscurecida por la izquierda para que se lea el menú.
magick "$repo/samples/sample-01.jpg" -resize '1920x1080^' -gravity center -extent 1920x1080 \
  \( -size 1080x1920 'gradient:#00000000-#000000d0' -rotate 90 \) -composite \
  -strip -depth 8 "PNG24:$out/background.png"

# Resalte de la entrada elegida: un rectángulo blanco redondeado en 9 piezas.
tmp=$(mktemp)
magick -size 40x40 xc:none -fill '#ededed' -draw 'roundrectangle 0,0 39,39 10,10' "PNG32:$tmp"
i=0
for y in n c s; do
  j=0
  for x in w c e; do
    case $y$x in cc) p=c ;; c*) p=$x ;; *c) p=$y ;; *) p=$y$x ;; esac
    case $x in w) ox=0 w=10 ;; c) ox=10 w=20 ;; e) ox=30 w=10 ;; esac
    case $y in n) oy=0 h=10 ;; c) oy=10 h=20 ;; s) oy=30 h=10 ;; esac
    magick "$tmp" -crop "${w}x${h}+${ox}+${oy}" +repage "PNG32:$out/select_$p.png"
  done
done
# Mismas piezas transparentes para las demás entradas: así todas quedan alineadas.
for p in nw n ne w c e sw s se; do
  magick "$out/select_$p.png" -alpha transparent "PNG32:$out/item_$p.png"
done
rm -f "$tmp"

# Solo latín y flechas: las fuentes quedan en unas decenas de KB.
for s in 15 22 36; do
  grub-mkfont -n MacDots -s "$s" -r 0x20-0x17f,0x2190-0x2193 -o "$out/inter$s.pf2" "$inter"
done

# La consola (teclas «e» y «c») usa la última fuente cargada, en orden
# alfabético: tiene que ser monoespaciada, con marcos y flechas.
mono=${MONO:-$(fc-match -f '%{file}' 'JetBrainsMono Nerd Font')}
grub-mkfont -n MacDotsMono -s 18 -r 0x20-0x17f,0x2022-0x2022,0x2190-0x2193,0x2500-0x257f,0x25b2-0x25bc -o "$out/zmono18.pf2" "$mono"
