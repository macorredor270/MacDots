#!/usr/bin/env sh
# MacDots · actualizar: baja la última versión y la aplica. Es seguro repetirlo.
set -u

OFICIAL=https://github.com/macorredor270/MacDots.git

g() { git -C "$dir" "$@"; }

# Lleva la copia a la última versión sin perder nada tuyo.
descargar() {
  # npm reescribe este archivo; nunca es un cambio tuyo.
  g checkout -q HEAD -- package-lock.json 2>/dev/null

  if ! g fetch -q origin main 2>/dev/null && ! g fetch -q "$OFICIAL" main 2>/dev/null; then
    echo "> No pude conectar con GitHub: aplico tu copia."
    return
  fi
  nuevo=$(g rev-parse FETCH_HEAD)
  if [ "$(g rev-parse HEAD)" = "$nuevo" ]; then
    echo "> Ya tienes la última versión."
    return
  fi
  if g merge-base --is-ancestor "$nuevo" HEAD; then
    echo "> Tu copia va por delante de GitHub: no hay nada que descargar."
    return
  fi
  if ! g merge-base --is-ancestor HEAD "$nuevo"; then
    echo "> Tu copia tiene commits que no están en GitHub: no la toco."
    echo "  Para quedarte con la de GitHub: git -C \"$dir\" reset --hard FETCH_HEAD"
    return
  fi

  # Archivos tuyos sin seguimiento que ahora trae el proyecto: se apartan.
  apartados=$HOME/.macdots-apartados/$(date +%Y%m%d-%H%M%S)
  g diff --name-only --diff-filter=A HEAD "$nuevo" | while IFS= read -r f; do
    if [ -e "$dir/$f" ] && ! g ls-files --error-unmatch -- "$f" >/dev/null 2>&1; then
      mkdir -p "$apartados/$(dirname -- "$f")" && mv -- "$dir/$f" "$apartados/$f" &&
        echo "> Aparté tu $f en $apartados"
    fi
  done

  guardado=
  if [ -n "$(g status --porcelain --untracked-files=no)" ]; then
    # Con nombre propio: en un equipo recién instalado git no tiene usuario.
    if ! g -c user.name=macdots -c user.email=macdots@localhost stash push -q; then
      echo "> No pude guardar tus cambios: aplico tu copia."
      return
    fi
    guardado=1
  fi
  if g merge -q --ff-only "$nuevo"; then
    echo "> Actualizado a $(g log -1 --format='%h · %s')"
  else
    echo "> No pude actualizar: aplico tu copia."
  fi
  if [ -n "$guardado" ] && ! g stash pop -q >/dev/null 2>&1; then
    # La entrada se conserva cuando no encaja; el árbol vuelve a quedar limpio.
    g reset -q --hard HEAD
    echo "> Tus cambios chocan con la versión nueva: quedan en «git -C \"$dir\" stash list»."
  fi
}

# Todo dentro de funciones: la actualización puede cambiar este mismo archivo.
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
    descargar
  fi
  exec "$dir/instalar.sh" "$@"
}

main "$@"
exit
