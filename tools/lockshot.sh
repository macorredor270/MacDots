#!/bin/sh
# Capturas de la pantalla de bloqueo a varias resoluciones, sin tocar tu sesión:
# un servidor broadway propio (no es tu Hyprland) y otra instancia de la barra.
#   sh tools/lockshot.sh            → /tmp/lockshot/*.png
#   LOCKSHOT_SIZES="1366x768" sh tools/lockshot.sh
cd "$(dirname "$0")/.." || exit 1
pantalla=:${LOCKSHOT_DISPLAY:-17}
bin=$(mktemp -d)/lockshot
ags bundle --define "SRC=\"$PWD\"" "tools/${LOCKSHOT_ENTRY:-lockshot}.tsx" "$bin" || exit 1
gtk4-broadwayd "$pantalla" >/dev/null 2>&1 &
servidor=$!
trap 'kill $servidor 2>/dev/null; rm -rf "$(dirname "$bin")"' EXIT INT TERM
sleep 1
# Sin WAYLAND_DISPLAY: nada puede acabar en tu pantalla.
env -u WAYLAND_DISPLAY -u DISPLAY GDK_BACKEND=broadway BROADWAY_DISPLAY="$pantalla" \
  GSK_RENDERER=cairo timeout 180 "$bin"
