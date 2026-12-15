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
REPO_DIR=$(CDPATH= cd -- "$(dirname -- "$SELF")" && pwd)
# Si la instalada es otra copia más nueva, una vieja no la pisa.
otra=$(readlink -f -- "${HOME:-}/.local/share/macdots" 2>/dev/null || true)
if [ -n "$otra" ] && [ "$otra" != "$(readlink -f -- "$REPO_DIR")" ] && [ -x "$otra/instalar.sh" ] &&
  [ "${MACDOTS_AQUI:-}" != 1 ] && command -v git >/dev/null 2>&1; then
  mio=$(git -C "$REPO_DIR" rev-parse HEAD 2>/dev/null || true)
  suyo=$(git -C "$otra" rev-parse HEAD 2>/dev/null || true)
  if [ -n "$mio" ] && [ "$mio" != "$suyo" ] && git -C "$otra" merge-base --is-ancestor "$mio" HEAD 2>/dev/null; then
    echo "> Esta copia es más antigua que la instalada: uso $otra (MACDOTS_AQUI=1 para forzar esta)."
    exec "$otra/instalar.sh" "$@"
  fi
fi

# Compilar siempre dentro del proyecto, aunque exista CARGO_TARGET_DIR.
CARGO_TARGET_DIR="$REPO_DIR/target"
export CARGO_TARGET_DIR
BIN="$CARGO_TARGET_DIR/release/instalador"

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
  printf '\nFALLO: %s\n' "$1" >&2
  [ -n "${2:-}" ] && printf '  Por qué: %s\n' "$2" >&2
  [ -n "${3:-}" ] && printf '  Cómo arreglarlo:\n    $ %s\n' "$3" >&2
  exit 1
}

# Explicar por qué no se pudo preparar el instalador, según lo que dijo la orden.
diagnose() {
  what=$1
  log=$2
  has() { grep -qiE "$1" "$log" 2>/dev/null; }
  if has 'no space left|os error 28'; then
    err "$what" "no queda espacio en el disco" 'df -h / "$HOME"   &&   sudo pacman -Sc'
  elif has 'unable to lock database'; then
    err "$what" "pacman está bloqueado por otro proceso o por uno que se cortó" \
      "pgrep -a pacman || sudo rm /var/lib/pacman/db.lck"
  elif has 'could not resolve|failed retrieving|network is unreachable|spurious network|timed out|unable to access'; then
    err "$what" "no hay conexión a internet o el servidor no responde" "ping -c1 archlinux.org   (o nmtui para conectar)"
  elif has 'linker .*not found'; then
    err "$what" "falta el compilador de C" "sudo pacman -S --needed base-devel"
  elif has 'requires rustc|edition2024|newer version of cargo'; then
    err "$what" "tu versión de Rust es demasiado antigua" "rustup update stable   (o sudo pacman -Syu rust)"
  elif has 'no default toolchain|could not choose'; then
    err "$what" "rustup no tiene una versión de Rust elegida" "rustup default stable"
  elif has 'permission denied|read-only file system'; then
    err "$what" "no hay permiso para escribir en la carpeta del proyecto" "sudo chown -R \"\$USER\": \"$REPO_DIR\""
  else
    err "$what" "causa no reconocida; el detalle está justo encima" "./instalar.sh   (es seguro repetirlo)"
  fi
}

# Ejecutar mostrando la salida y, si falla, diagnosticarla.
step() {
  what=$1
  shift
  tmp=$(mktemp -d) || err "$what" "no puedo crear archivos temporales (¿disco lleno?)" "df -h /tmp"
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
  [ "$REPO_DIR/Cargo.toml" -nt "$BIN" ] && return 0
  [ "$REPO_DIR/crates/instalador/Cargo.toml" -nt "$BIN" ] && return 0
  for src in "$REPO_DIR"/crates/instalador/src/*.rs; do
    [ -f "$src" ] && [ "$src" -nt "$BIN" ] && return 0
  done
  return 1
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
    say "No se encontró cargo; instalando rust, base-devel y git con pacman..."
    if [ "$(id -u)" -eq 0 ]; then
      step "no se pudo instalar Rust" pacman -S --needed --noconfirm rust base-devel git
    elif command -v sudo >/dev/null 2>&1; then
      step "no se pudo instalar Rust" sudo pacman -S --needed --noconfirm rust base-devel git
    else
      err "falta cargo" "no está instalado Rust y no hay sudo para instalarlo" \
        "su -c 'pacman -S --needed rust base-devel git'"
    fi
  else
    err "falta cargo" "no está instalado Rust" "curl https://sh.rustup.rs -sSf | sh"
  fi
}

# En una versión publicada se usan sus binarios (SHA-256 comprobado): sin compilar.
if needs_build && ! sh "$REPO_DIR/scripts/binarios.sh" "$REPO_DIR"; then
  ensure_cargo
  say "Compilando instalador de macdots (release)..."
  step "no se pudo compilar el instalador" \
    cargo build --release -p instalador --manifest-path "$REPO_DIR/Cargo.toml"
fi

[ -x "$BIN" ] || err "no se pudo preparar el instalador" "no existe $BIN" "cargo clean && ./instalar.sh"

export MIKE_REPO="$REPO_DIR"

# Botón de actualizar: si hace falta tocar el sistema y la barra sabe pedir la
# contraseña en su ventana, se hace todo de una vez.
if [ -n "${MACDOTS_GUI:-}" ] && sh "$REPO_DIR/scripts/completar.sh" --falta &&
  [ "$(ags request -i typetest clave-lista 2>/dev/null)" = si ]; then
  MACDOTS_SISTEMA=1
  SUDO_ASKPASS=$REPO_DIR/scripts/pedir_clave.sh
  export MACDOTS_SISTEMA SUDO_ASKPASS
fi
"$BIN" "$@" || exit $?
sh "$REPO_DIR/scripts/completar.sh" "$@"
