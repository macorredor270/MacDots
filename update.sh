#!/usr/bin/env sh
# MacDots · actualizar: baja la última versión y la aplica. Es seguro repetirlo.
set -u

OFICIAL=https://github.com/macorredor270/MacDots.git

# Sin usuario de git (equipo recién instalado) y con los acentos sin escapar.
g() { git -C "$dir" -c core.quotePath=false -c user.name=macdots -c user.email=macdots@localhost "$@"; }

recarga_pausada() {
  [ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ] && command -v hyprctl >/dev/null 2>&1 || return 0
  hyprctl eval 'hl.config({ misc = { disable_autoreload = true } })' >/dev/null 2>&1
  pausada=1
  trap 'recarga_reanudada; exit 130' INT TERM
}

# Recargar vuelve a leer la configuración, que además reactiva la recarga sola.
recarga_reanudada() {
  [ -n "${pausada:-}" ] || return 0
  pausada=
  trap - INT TERM
  hyprctl reload >/dev/null 2>&1
}

# Lleva la copia a la última versión sin perder nada tuyo.
descargar() {
  apartados=$HOME/.macdots-set-aside/$(date +%Y%m%d-%H%M%S)

  # Candado que dejó una actualización cortada: sin esto no se actualizaría nunca.
  find "$dir/.git" -maxdepth 1 -name index.lock -mmin +10 -exec rm -f {} + 2>/dev/null

  if ! g fetch -q origin main 2>/dev/null && ! g fetch -q "$OFICIAL" main 2>/dev/null; then
    echo "> $(t "No pude conectar con GitHub: aplico tu copia.")"
    return
  fi
  nuevo=$(g rev-parse FETCH_HEAD)
  if [ "$(g rev-parse HEAD)" = "$nuevo" ]; then
    echo "> $(t "Ya tienes la última versión.")"
    return
  fi
  if g merge-base --is-ancestor "$nuevo" HEAD; then
    echo "> $(t "Tu copia va por delante de GitHub: no hay nada que descargar.")"
    return
  fi
  # Una copia que no salió de ese repositorio: seguirlo cambiaría el proyecto entero.
  if ! g merge-base HEAD "$nuevo" >/dev/null; then
    echo "> $(t "Tu copia no viene de ese repositorio: la aplico tal cual.")"
    return
  fi
  # Tus commits no se pierden: quedan en una rama y la copia sigue a GitHub.
  if ! g merge-base --is-ancestor HEAD "$nuevo"; then
    rama=respaldo-$(date +%Y%m%d-%H%M%S)
    if ! g branch "$rama" HEAD; then
      echo "> $(t "No pude guardar tus cambios: aplico tu copia.")"
      return
    fi
    echo "> $(t "Tus commits propios quedan en la rama «{0}»." "$rama")"
  fi

  # Archivos tuyos sin seguimiento que ahora trae el proyecto: se apartan.
  g diff --name-only --diff-filter=A HEAD "$nuevo" | while IFS= read -r f; do
    if [ -e "$dir/$f" ] && ! g ls-files --error-unmatch -- "$f" >/dev/null 2>&1; then
      mkdir -p "$apartados/$(dirname -- "$f")" && mv -- "$dir/$f" "$apartados/$f" &&
        echo "> $(t "Aparté tu {0} en {1}" "$f" "$apartados")"
    fi
  done

  # git borra y vuelve a escribir los archivos: si Hyprland recarga justo en
  # medio, deja un error en pantalla. Se pausa y se recarga al final.
  recarga_pausada

  guardado=
  if [ -n "$(g status --porcelain --untracked-files=no)" ]; then
    if g stash push -q 2>/dev/null; then
      guardado=1
    # Un merge a medias no se puede guardar en stash: va a un parche.
    elif mkdir -p "$apartados" && g diff --binary HEAD >"$apartados/my-changes.patch" &&
      g reset -q --hard HEAD; then
      echo "> $(t "Tus cambios quedan en {0}" "$apartados/my-changes.patch")"
    else
      echo "> $(t "No pude guardar tus cambios: aplico tu copia.")"
      return
    fi
  fi
  # --keep avanza (o cambia de línea tras el respaldo) sin pisar nada sin guardar.
  if g reset -q --keep "$nuevo"; then
    echo "> $(t "Actualizado a {0}" "$(g log -1 --format='%h · %s')")"
  else
    echo "> $(t "No pude actualizar: aplico tu copia.")"
  fi
  if [ -n "$guardado" ] && ! g stash pop -q >/dev/null 2>&1; then
    # La entrada se conserva cuando no encaja; el árbol vuelve a quedar limpio.
    g reset -q --hard HEAD
    echo "> $(t "Tus cambios chocan con la versión nueva: quedan en «{0}»." "git -C \"$dir\" stash list")"
  fi
}

# ¿Está MacDots instalado del todo? Ni una instalación a medias ni sistema sin aplicar.
instalado_del_todo() {
  [ ! -f "$HOME/.local/state/macdots/progress" ] &&
    [ -f "$dir/scripts/finish-install.sh" ] && command -v pacman >/dev/null 2>&1 &&
    ! sh "$dir/scripts/finish-install.sh" --sistema
}

# Lo único pendiente: ni se recompila ni se toca el arranque.
solo_paquetes() {
  printf '\n> %s\n' "$(t Paquetes)"
  # La ventana no tiene terminal donde escribir la contraseña.
  if [ -n "${MACDOTS_GUI:-}" ] && [ -n "${SUDO_ASKPASS:-}" ]; then
    set -- sudo -A
  else
    set -- sudo
  fi
  if ! "$@" pacman -Syu --noconfirm; then
    echo "  $(marca FALLO)  $(t "no pude actualizar los paquetes")"
    return 1
  fi
  echo "  $(marca OK)     $(t "paquetes al día")"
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
  dir=$(CDPATH='' cd -- "$(dirname -- "$self")" && pwd)

  MACDOTS_FRASES_DIR=$dir
  if [ -f "$dir/scripts/language.sh" ]; then
    # shellcheck source=scripts/language.sh
    . "$dir/scripts/language.sh"
    leer_idioma "$@"
  else
    t() { printf '%s\n' "$*"; }
    marca() { t "$1"; }
  fi

  if [ -e "$dir/.git" ] && command -v git >/dev/null 2>&1; then
    antes=$(g rev-parse HEAD 2>/dev/null)
    descargar
    # También si la descarga se quedó a medias: exec no dispara ningún trap.
    recarga_reanudada
    # Sin versión nueva ni opciones: solo lo que la ventana anuncia.
    if [ "$#" = 0 ] && [ "$(g rev-parse HEAD 2>/dev/null)" = "$antes" ] && instalado_del_todo; then
      solo_paquetes
      exit
    fi
  fi
  exec "$dir/install.sh" "$@"
}

main "$@"
exit
