#!/usr/bin/env sh
# macdots (MAC) · actualizador rápido POSIX (compatible con sh, bash, zsh, fish y TTY).
# Comprueba cambios en el repositorio y aplica/recarga solo lo que haya cambiado.

set -eu

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
exec "$SCRIPT_DIR/install.sh" --actualizar "$@"
