#!/usr/bin/env sh
# macdots (MAC) · lanzador POSIX del instalador.
# Compatible con sh, bash, zsh, fish (vía shebang), dash, TTY pura y shell de emergencia.

set -eu

# Resolver directorio del repositorio sin depender de BASH_SOURCE ni GNU readlink.
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REPO_DIR="$SCRIPT_DIR"
BIN="$REPO_DIR/target/release/instalador"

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
  printf 'FALLO: %s\n' "$1" >&2
  exit 1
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
      pacman -S --needed --noconfirm rust base-devel git
    elif command -v sudo >/dev/null 2>&1; then
      sudo pacman -S --needed --noconfirm rust base-devel git
    else
      err "Falta cargo y no hay sudo disponible. Instala 'rust base-devel git' manualmente."
    fi
  else
    err "Falta cargo (Rust). Instálalo antes de ejecutar el instalador."
  fi
}

if needs_build; then
  ensure_cargo
  say "Compilando instalador de macdots (release)..."
  cargo build --release -p instalador --manifest-path "$REPO_DIR/Cargo.toml"
fi

[ -x "$BIN" ] || err "No se pudo preparar $BIN"

export MIKE_REPO="$REPO_DIR"
exec "$BIN" "$@"
