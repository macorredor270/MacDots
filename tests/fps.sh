#!/bin/sh
# Each screen has to move at its own rate: not faster, which is thrown away, nor slower.
# Needs a running Hyprland. It adds a virtual screen, far from the real ones, and takes it away.
set -u

dir=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
name=MACDOTS-FPS
failed=0

clean() {
  hyprctl output remove "$name" >/dev/null
  hyprctl reload >/dev/null
}

command -v hyprctl >/dev/null 2>&1 && hyprctl version >/dev/null 2>&1 || {
  echo "fps: Hyprland is not running"
  exit 2
}
hyprctl output create headless "$name" >/dev/null || exit 2
trap clean EXIT
trap 'exit 130' INT TERM

for rate in 40 60 90 120 144; do
  hyprctl eval "hl.monitor({ output = '$name', mode = '1280x800@$rate', position = '20000x0', scale = 1 })" >/dev/null
  sleep 1
  # shellcheck disable=SC2046 # Two numbers: frames drawn and steps of the animation, each second.
  set -- $(env -u QT_QUICK_BACKEND QSG_USE_SIMPLE_ANIMATION_DRIVER=1 FPS_SCREEN="$name" \
    timeout 10 quickshell -p "$dir/fps" 2>&1 | sed -n 's/.*FPS \([0-9]*\) \([0-9]*\).*/\1 \2/p')
  frames=${1:-0}
  steps=${2:-0}
  if [ "$frames" -ge $((rate * 93 / 100)) ] && [ "$steps" -le $((rate * 112 / 100)) ]; then
    mark=ok
  else
    mark=FAILED
    failed=1
  fi
  echo "$rate Hz: $frames frames, $steps steps  $mark"
done
exit "$failed"
