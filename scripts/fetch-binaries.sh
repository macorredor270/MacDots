#!/usr/bin/env sh
# Descarga los binarios ya compilados de la versión actual (si esta copia está
# justo en una versión publicada), comprueba su SHA-256 y que arrancan.
# Sale con 0 si quedan listos en target/release; con otro código, hay que compilar.
#   sh scripts/fetch-binaries.sh REPO_DIR
set -eu

REPO_DIR=${1:?falta la carpeta del proyecto}
DEST="$REPO_DIR/target/release"
MARCA="$DEST/.prebuilt"
MACDOTS_FRASES_DIR=$REPO_DIR
# shellcheck source=scripts/language.sh
. "$REPO_DIR/scripts/language.sh"
leer_idioma
URL_BASE=${MACDOTS_BINARIOS_URL:-"https://github.com/macorredor270/MacDots/releases/download"}

[ "${MACDOTS_COMPILAR:-}" = 1 ] && exit 1
[ "$(uname -m)" = x86_64 ] || exit 1
command -v git >/dev/null 2>&1 && command -v curl >/dev/null 2>&1 || exit 1
command -v sha256sum >/dev/null 2>&1 && command -v tar >/dev/null 2>&1 || exit 1

head=$(git -C "$REPO_DIR" rev-parse HEAD 2>/dev/null) || exit 1
# Ya están los de este commit.
if [ -f "$MARCA" ] && [ "$(cat "$MARCA")" = "$head" ] &&
  [ -x "$DEST/macdots-install" ] && [ -x "$DEST/mac" ] && [ -x "$DEST/macd" ]; then
  exit 0
fi
# Con cambios locales en el código Rust, lo publicado no vale.
git -C "$REPO_DIR" diff --quiet HEAD -- crates Cargo.toml Cargo.lock 2>/dev/null || exit 1
version() { git -C "$REPO_DIR" describe --exact-match --tags --match 'v*' HEAD 2>/dev/null; }
# `git fetch origin main`, el de update.sh, no trae las etiquetas.
tag=$(version) || {
  git -C "$REPO_DIR" fetch -q "${URL_BASE%/releases/download}" 'refs/tags/v*:refs/tags/v*' 2>/dev/null || exit 1
  tag=$(version) || exit 1
}

tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT INT TERM
curl -fsSL --retry 2 --connect-timeout 8 --max-time 120 -o "$tmp/macdots-x86_64.tar.gz" \
  "$URL_BASE/$tag/macdots-x86_64.tar.gz" 2>/dev/null || exit 1
curl -fsSL --retry 2 --connect-timeout 8 --max-time 30 -o "$tmp/SHA256SUMS" \
  "$URL_BASE/$tag/SHA256SUMS" 2>/dev/null || exit 1
(cd "$tmp" && sha256sum -c --status SHA256SUMS) || {
  echo "> $(t "Los binarios de {0} no coinciden con su suma SHA-256: compilo." "$tag")" >&2
  exit 1
}
mkdir -p "$tmp/x"
tar -C "$tmp/x" -xzf "$tmp/macdots-x86_64.tar.gz" macdots-install mac macd || exit 1
# Si este sistema no los puede ejecutar (glibc vieja, por ejemplo), se compila.
"$tmp/x/mac" ayuda >/dev/null 2>&1 || exit 1
"$tmp/x/macdots-install" --help >/dev/null 2>&1 || exit 1

mkdir -p "$DEST"
for b in macdots-install mac macd; do
  install -m 755 "$tmp/x/$b" "$DEST/$b.new" && mv -f "$DEST/$b.new" "$DEST/$b"
done
printf '%s\n' "$head" >"$MARCA"
echo "> $(t "Binarios de {0} descargados y verificados (SHA-256): sin compilar." "$tag")"
