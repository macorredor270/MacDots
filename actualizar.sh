#!/usr/bin/env sh
# MacDots · actualizar: baja la última versión y la aplica. Es seguro repetirlo.
set -u

# Todo dentro de una función: `git pull` puede cambiar este mismo archivo.
main() {
  self=$0
  while [ -L "$self" ]; do
    target=$(readlink "$self")
    case "$target" in
      /*) self=$target ;;
      *) self=$(dirname -- "$self")/$target ;;
    esac
  done
  dir=$(CDPATH= cd -- "$(dirname -- "$self")" && pwd)

  if [ -e "$dir/.git" ] && command -v git >/dev/null 2>&1; then
    if [ -n "$(git -C "$dir" status --porcelain 2>/dev/null)" ]; then
      echo "> Tienes cambios sin guardar: no descargo nada, aplico tu copia."
    elif ! git -C "$dir" pull --ff-only; then
      echo "> No pude descargar (sin conexión o historial distinto): aplico tu copia."
    fi
  fi
  exec "$dir/instalar.sh" "$@"
}

main "$@"
exit
