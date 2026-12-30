#!/usr/bin/env sh
# macdots (MAC) · lanzador POSIX del instalador.
# Compatible con sh, bash, zsh, fish (vía shebang), dash, TTY pura y shell de emergencia.

set -eu

# Resolver directorio del repositorio sin depender de BASH_SOURCE ni GNU readlink.
# Si se llama a través de un enlace (p. ej. desde ~/.local/bin), seguirlo.
SELF=$0
while [ -L "$SELF" ]; do
  target=$(readlink "$SELF")
  case "$target" in
    /*) SELF=$target ;;
    *) SELF=$(dirname -- "$SELF")/$target ;;
  esac
done
REPO_DIR=$(CDPATH='' cd -- "$(dirname -- "$SELF")" && pwd)
MACDOTS_FRASES_DIR=$REPO_DIR
# shellcheck source=scripts/language.sh
. "$REPO_DIR/scripts/language.sh"
leer_idioma "$@"
# Si la instalada es otra copia más nueva, una vieja no la pisa.
otra=$(readlink -f -- "${HOME:-}/.local/share/macdots" 2>/dev/null || true)
if [ -n "$otra" ] && [ "$otra" != "$(readlink -f -- "$REPO_DIR")" ] && [ -x "$otra/install.sh" ] &&
  [ "${MACDOTS_AQUI:-}" != 1 ] && command -v git >/dev/null 2>&1; then
  mio=$(git -C "$REPO_DIR" rev-parse HEAD 2>/dev/null || true)
  suyo=$(git -C "$otra" rev-parse HEAD 2>/dev/null || true)
  if [ -n "$mio" ] && [ "$mio" != "$suyo" ] && git -C "$otra" merge-base --is-ancestor "$mio" HEAD 2>/dev/null; then
    echo "> $(t "Esta copia es más antigua que la instalada: uso {0} (MACDOTS_AQUI=1 para forzar esta)." "$otra")"
    exec "$otra/install.sh" "$@"
  fi
fi

# Compilar siempre dentro del proyecto, aunque exista CARGO_TARGET_DIR.
CARGO_TARGET_DIR="$REPO_DIR/target"
export CARGO_TARGET_DIR
BIN="$CARGO_TARGET_DIR/release/macdots-install"

# Detectar soporte UTF-8 seguro para TTY pura (TERM=linux) o shells de emergencia.
use_utf8() {
  case "${TERM:-}" in
    linux|dumb|"") return 1 ;;
  esac
  lc="${LC_ALL:-${LC_CTYPE:-${LANG:-}}}"
  case "$lc" in
    *UTF-8*|*utf8*|*utf-8*) return 0 ;;
    *) return 1 ;;
  esac
}

if use_utf8; then
  MARK="▌"
else
  MARK=">"
fi

say() {
  printf '%s %s\n' "$MARK" "$1"
}

err() {
  printf '\n%s: %s\n' "$(t FALLO)" "$1" >&2
  [ -n "${2:-}" ] && printf '  %s\n' "$(t "por qué: {0}" "$2")" >&2
  [ -n "${3:-}" ] && printf '  %s\n    $ %s\n' "$(t "Cómo arreglarlo:")" "$3" >&2
  exit 1
}

# Explicar por qué no se pudo preparar el instalador, según lo que dijo la orden.
diagnose() {
  what=$1
  log=$2
  has() { grep -qiE "$1" "$log" 2>/dev/null; }
  if has 'no space left|os error 28'; then
    err "$what" "$(t "No queda espacio en el disco.")" 'df -h / "$HOME"   &&   sudo pacman -Sc'
  elif has 'unable to lock database'; then
    err "$what" "$(t "Pacman está bloqueado: hay otro gestor de paquetes abierto o uno se cortó a medias.")" \
      "pgrep -a pacman || sudo rm /var/lib/pacman/db.lck"
  elif has 'could not resolve|failed retrieving|network is unreachable|spurious network|timed out|unable to access'; then
    err "$what" "$(t "No hay conexión a internet, o el servidor o espejo no responde.")" "ping -c1 archlinux.org; nmtui"
  elif has 'linker .*not found'; then
    err "$what" "$(t "Falta el compilador o enlazador de C que Rust necesita.")" "sudo pacman -S --needed base-devel"
  elif has 'requires rustc|edition2024|newer version of cargo'; then
    err "$what" "$(t "Tu versión de Rust es demasiado antigua para este proyecto.")" "rustup update stable || sudo pacman -Syu rust"
  elif has 'no default toolchain|could not choose'; then
    err "$what" "$(t "Rustup está instalado pero sin ninguna versión de Rust elegida.")" "rustup default stable"
  elif has 'permission denied|read-only file system'; then
    err "$what" "$(t "No tienes permiso sobre un archivo o carpeta (suele ser algo creado con sudo).")" "sudo chown -R \"\$USER\": \"$REPO_DIR\""
  else
    err "$what" "$(t "No reconozco este error.")" "./install.sh"
  fi
}

# Ejecutar mostrando la salida y, si falla, diagnosticarla.
step() {
  what=$1
  shift
  tmp=$(mktemp -d) || err "$what" "$(t "No queda espacio en el disco.")" "df -h /tmp"
  status=0
  { "$@" 2>&1 || echo "$?" >"$tmp/status"; } | tee "$tmp/log"
  [ -f "$tmp/status" ] && status=1
  if [ "$status" -ne 0 ]; then
    trap 'rm -rf "$tmp"' EXIT
    diagnose "$what" "$tmp/log"
  fi
  rm -rf "$tmp"
}

# Comprobar si el binario falta o es más antiguo que los fuentes del instalador.
needs_build() {
  [ ! -x "$BIN" ] && return 0
  [ -n "$(find "$REPO_DIR/Cargo.toml" "$REPO_DIR/crates/install" "$REPO_DIR/crates/proto/src" -newer "$BIN" -type f -print 2>/dev/null)" ]
}

# Un sistema recién puesto, o sin actualizar en días, tiene una lista de paquetes que el espejo ya
# no guarda (404). Entonces se actualiza entero: solo la lista dejaría una actualización a medias.
instalar_rust() {
  "$@" pacman -S --needed --noconfirm rust base-devel git && return 0
  "$@" pacman -Sy --needed --noconfirm archlinux-keyring || true
  step "$(t "no se pudo instalar Rust")" "$@" pacman -Syu --needed --noconfirm rust base-devel git
}

ensure_cargo() {
  if command -v cargo >/dev/null 2>&1; then
    return 0
  fi
  # Intentar cargar rustup si existe en el HOME del usuario.
  if [ -f "${HOME:-}/.cargo/env" ]; then
    # shellcheck disable=SC1091
    . "${HOME}/.cargo/env"
    if command -v cargo >/dev/null 2>&1; then
      return 0
    fi
  fi
  if command -v pacman >/dev/null 2>&1; then
    say "$(t "Instalando lo necesario para empezar: rust, base-devel y git")"
    if [ "$(id -u)" -eq 0 ]; then
      instalar_rust
    elif command -v sudo >/dev/null 2>&1; then
      instalar_rust sudo
    else
      err "$(t "no se pudo instalar Rust")" "$(t "No se pudieron obtener permisos de administrador (sudo).")" \
        "su -c 'pacman -S --needed rust base-devel git'"
    fi
  else
    err "$(t "Falta un programa necesario.")" "Rust (cargo)" "curl https://sh.rustup.rs -sSf | sh"
  fi
}

preguntar_idioma "$@"

# En una versión publicada se usan sus binarios (SHA-256 comprobado): sin compilar.
if needs_build && ! sh "$REPO_DIR/scripts/fetch-binaries.sh" "$REPO_DIR"; then
  ensure_cargo
  say "$(t "Preparando el instalador: tarda un par de minutos")"
  step "$(t "no se pudo preparar el instalador")" \
    cargo build --release -p macdots-install --manifest-path "$REPO_DIR/Cargo.toml"
fi

[ -x "$BIN" ] || err "$(t "no se pudo preparar el instalador")" "$(t "no encuentro {0}" "$BIN")" "cargo clean && ./install.sh"

export MACDOTS_REPO="$REPO_DIR"

# Botón de actualizar: la interfaz pide la contraseña en su ventana (SUDO_ASKPASS),
# así que si hace falta tocar el sistema se hace todo de una vez.
if [ -n "${MACDOTS_GUI:-}" ] && [ -n "${SUDO_ASKPASS:-}" ] && sh "$REPO_DIR/scripts/finish-install.sh" --falta; then
  MACDOTS_SISTEMA=1
  export MACDOTS_SISTEMA
fi
"$BIN" "$@" || exit $?
sh "$REPO_DIR/scripts/finish-install.sh" "$@"
