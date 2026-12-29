#!/usr/bin/env sh
# MacDots · lo llama install.sh al terminar, con sus mismos argumentos.
# El botón de la barra no puede pedir la contraseña: si queda algo que la necesita
# (paquetes, inicio de sesión, GRUB), abre una terminal que solo pide eso.
set -u

dir=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
hecho=$HOME/.local/state/macdots/system-applied

MACDOTS_FRASES_DIR=$dir
if [ -f "$dir/scripts/language.sh" ]; then
  # shellcheck source=scripts/language.sh
  . "$dir/scripts/language.sh"
  leer_idioma
else
  t() { printf '%s\n' "$*"; }
fi
sin_clave=$HOME/.local/state/macdots/no-password

# ¿Cambió algo del sistema desde la última instalación completa?
sistema_cambiado() {
  [ ! -f "$hecho" ] ||
    ! git -C "$dir" diff --quiet "$(cat "$hecho")" HEAD -- \
      packages extras system crates/install i18n/grub.jsonl assets/mac-logo.png 2>/dev/null
}
# ¿Queda algo que necesite la contraseña?
falta() {
  [ -n "$(sed 's/#.*//' "$dir/packages/pacman.txt" | xargs pacman -T 2>/dev/null)" ] ||
    sistema_cambiado
}
case "${1:-}" in
  --falta)
    falta
    exit
    ;;
  --sistema)
    sistema_cambiado
    exit
    ;;
esac

# Se canceló la contraseña: el sistema no quedó al día.
if [ -f "$sin_clave" ]; then
  rm -f "$sin_clave"
  echo "> $(t "Sin contraseña no toqué paquetes ni sistema: vuelve a actualizar cuando quieras.")"
  exit 0
fi

if [ -z "${MACDOTS_GUI:-}" ] || [ -n "${MACDOTS_SISTEMA:-}" ]; then
  # Instalación completa: se apunta hasta qué versión quedó aplicado el sistema.
  for a in "$@"; do
    case "$a" in --si | -y | --yes | --idioma=*) ;; *) exit 0 ;; esac
  done
  mkdir -p "${hecho%/*}" && git -C "$dir" rev-parse HEAD >"$hecho" 2>/dev/null
  exit 0
fi

falta || exit 0

if [ -z "${WAYLAND_DISPLAY:-}" ] || ! command -v kitty >/dev/null 2>&1; then
  echo "> $(t "Falta la parte que pide contraseña: escribe «actualizar» en una terminal.")"
  exit 0
fi
echo "> $(t "Falta la parte que pide contraseña: escríbela en la terminal que se abre.")"
# Suelta y sin salidas compartidas: sobrevive al reinicio de la barra.
env -u MACDOTS_GUI -u MACDOTS_NONINTERACTIVE -u NO_COLOR \
  setsid -f kitty --title MacDots sh -c \
  '"$1/install.sh" --si; echo; printf "%s " "$2"; read -r _' sh "$dir" "$(t "Pulsa Enter para cerrar")" \
  </dev/null >/dev/null 2>&1
