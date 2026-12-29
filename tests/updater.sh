#!/usr/bin/env sh
# Prueba de update.sh: ninguna de estas situaciones puede dejar un equipo sin actualizarse.
# Uso: sh tests/updater.sh   (ACTUALIZAR=ruta prueba otra versión del script)
set -u

raiz=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
script=${ACTUALIZAR:-$raiz/update.sh}
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT

# Equipo recién instalado: sin usuario de git, sin configuración y sin salir a internet.
export HOME="$tmp/casa" XDG_CONFIG_HOME="$tmp/casa/.config" GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0="url.$tmp/sin-red.insteadOf"
export GIT_CONFIG_VALUE_0=https://github.com/macorredor270/MacDots.git
unset GIT_DIR GIT_WORK_TREE GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL EMAIL 2>/dev/null
mkdir -p "$HOME"

autor() { git -c user.name=t -c user.email=t@t -c commit.gpgsign=false "$@"; }
fallos=0
comprobar() { # descripción, orden
  d=$1
  shift
  if "$@" >/dev/null 2>&1; then echo "  ok    $d"; else echo "  FALLA $d"; fallos=$((fallos + 1)); fi
}
contiene() { grep -q -- "$2" "$1"; }

# Prepara un remoto y un equipo atrasado (la carpeta no se llama como el proyecto).
preparar() {
  caso=$tmp/$1
  dev=$caso/dev
  equipo=$caso/OtraCarpeta
  mkdir -p "$caso"
  git init -q -b main "$dev"
  cp "$script" "$dev/update.sh"
  printf '#!/usr/bin/env sh\ntouch "$(dirname -- "$0")/../instalado"\n' >"$dev/install.sh"
  chmod +x "$dev/update.sh" "$dev/install.sh"
  printf 'uno\n' >"$dev/config.txt"
  git -C "$dev" add -A
  autor -C "$dev" commit -qm v1
  git clone -q "$dev" "$equipo"
  printf 'dos\n' >"$dev/config.txt"
  printf 'nuevo\n' >"$dev/añadido.txt"
  printf '# versión nueva del propio actualizador\n' >>"$dev/update.sh"
  git -C "$dev" add -A
  autor -C "$dev" commit -qm v2
}
actualizar() { "$equipo/update.sh" >"$caso/salida" 2>&1; }
al_dia() { [ "$(git -C "$equipo" rev-parse HEAD)" = "$(git -C "$dev" rev-parse HEAD)" ]; }
termina_bien() {
  comprobar "llega a la última versión" al_dia
  comprobar "ejecuta el instalador" test -f "$caso/instalado"
}

echo "cambios locales y archivo suelto que choca"
preparar sucio

printf 'mio\n' >>"$equipo/install.sh"
printf 'mi archivo\n' >"$equipo/añadido.txt"
actualizar
termina_bien
comprobar "conserva mi cambio" contiene "$equipo/install.sh" mio
comprobar "aparta mi archivo" grep -rq "mi archivo" "$HOME/.macdots-set-aside"

echo "un equipo con 1.x, que usa los nombres antiguos"
preparar uno
cp "$raiz/instalar.sh" "$raiz/actualizar.sh" "$dev/"
git -C "$dev" add -A
autor -C "$dev" commit -qm nombres
git -C "$equipo" mv update.sh actualizar.sh
git -C "$equipo" mv install.sh instalar.sh
sed -i 's/install\.sh/instalar.sh/g' "$equipo/actualizar.sh"
autor -C "$equipo" commit -qam 1.x
ln -s "$equipo/actualizar.sh" "$caso/enlace"
"$caso/enlace" >"$caso/salida" 2>&1
termina_bien
rm -f "$caso/instalado"
"$caso/enlace" >"$caso/salida" 2>&1
comprobar "el nombre antiguo sigue actualizando" test -f "$caso/instalado"

echo "mi cambio choca con la versión nueva"
preparar choque
printf 'mi version\n' >"$equipo/config.txt"
actualizar
termina_bien
comprobar "queda guardado en stash" sh -c 'git -C "$1" stash list | grep -q .' _ "$equipo"

echo "commits propios que no están en GitHub"
preparar divergido
printf 'propio\n' >"$equipo/propio.txt"
git -C "$equipo" add propio.txt
autor -C "$equipo" commit -qm propio
actualizar
termina_bien
comprobar "el commit propio queda en una rama" sh -c 'git -C "$1" log --branches="respaldo-*" --format=%s | grep -qx propio' _ "$equipo"

echo "actualización anterior cortada (index.lock viejo)"
preparar candado
touch -d '1 hour ago' "$equipo/.git/index.lock"
actualizar
termina_bien

echo "merge a medias con conflictos"
preparar conflicto
git -C "$equipo" checkout -qb otra
printf 'rama\n' >"$equipo/config.txt"
autor -C "$equipo" commit -qam rama
git -C "$equipo" checkout -q main
printf 'principal\n' >"$equipo/config.txt"
autor -C "$equipo" commit -qam principal
autor -C "$equipo" merge -q otra >/dev/null 2>&1
actualizar
termina_bien
comprobar "guarda el conflicto en un parche" sh -c 'cat "$1"/*/my-changes.patch | grep -q principal' _ "$HOME/.macdots-set-aside"

echo "copia que no salió de ese repositorio"
preparar ajena
rm -rf "$equipo/.git"
git init -q -b main "$equipo"
git -C "$equipo" remote add origin "$dev"
git -C "$equipo" add -A
autor -C "$equipo" commit -qm ajena
actualizar
comprobar "no la cambia por otra" sh -c '[ "$(git -C "$1" log -1 --format=%s)" = ajena ]' _ "$equipo"
comprobar "ejecuta el instalador" test -f "$caso/instalado"

echo "sin conexión"
preparar sinred
git -C "$equipo" remote set-url origin "$caso/no-existe"
actualizar
comprobar "aplica la copia local" test -f "$caso/instalado"
comprobar "lo dice" contiene "$caso/salida" "No pude conectar"

echo "en el idioma elegido"
preparar idioma
mkdir -p "$dev/scripts" "$dev/i18n" "$HOME/.config/macdots"
cp "$raiz/scripts/language.sh" "$dev/scripts/"
cp "$raiz/i18n/install.jsonl" "$dev/i18n/"
git -C "$dev" add -A
autor -C "$dev" commit -qm idiomas
git -C "$equipo" pull -q
git -C "$equipo" remote set-url origin "$caso/no-existe"
echo de >"$HOME/.config/macdots/language"
actualizar
comprobar "habla el guardado" contiene "$caso/salida" "Keine Verbindung zu GitHub"
TERM=linux "$equipo/update.sh" --idioma=pl >"$caso/salida" 2>&1
comprobar "--idioma manda, y la consola va sin letras raras" contiene "$caso/salida" "sie polaczyc z GitHubem"
TERM=linux "$equipo/update.sh" --idioma=ja >"$caso/salida" 2>&1
comprobar "en la consola, el japonés va en inglés" contiene "$caso/salida" "Could not connect to GitHub"
# Las frases de shell con valores, comillas y signos.
frase() { sh -c '. "$1/scripts/language.sh"; idioma=$2; shift 2; t "$@"' _ "$raiz" "$@"; }
MACDOTS_FRASES_DIR=$raiz
export MACDOTS_FRASES_DIR
comprobar "pone los valores tal cual" test "$(frase en "Aparté tu {0} en {1}" 'a\nb & "c"' /x)" = 'Your a\nb & "c" was moved to /x'
comprobar "sin traducción, en español" test "$(frase en "no está en la tabla")" = "no está en la tabla"
rm "$HOME/.config/macdots/language"

echo "lo que el botón no puede hacer sin contraseña"
preparar boton
mkdir -p "$equipo/scripts" "$equipo/packages" "$equipo/src" "$caso/bin"
cp "$raiz/scripts/finish-install.sh" "$equipo/scripts/"
printf 'uno\n' >"$equipo/packages/pacman.txt"
printf '#!/bin/sh\nprintf "%%s" "$FALTAN"\n' >"$caso/bin/pacman"
printf '#!/bin/sh\nshift\nexec "$@"\n' >"$caso/bin/setsid"
printf '#!/bin/sh\necho "${MACDOTS_GUI:-limpio}" >"%s/terminal"\n' "$caso" >"$caso/bin/kitty"
chmod +x "$caso/bin/"*
git -C "$equipo" add -A
autor -C "$equipo" commit -qm base
completar() { # variables..., sin argumentos para el script
  rm -f "$caso/terminal"
  env PATH="$caso/bin:$PATH" WAYLAND_DISPLAY=w FALTAN= "$@" sh "$equipo/scripts/finish-install.sh" >/dev/null 2>&1
}
abre() { test -f "$caso/terminal"; }
no_abre() { ! abre; }
completar MACDOTS_GUI=1
comprobar "sin instalación apuntada, abre terminal" abre
comprobar "la terminal no hereda el modo sin contraseña" grep -qx limpio "$caso/terminal"
env PATH="$caso/bin:$PATH" sh "$equipo/scripts/finish-install.sh" --simular
completar MACDOTS_GUI=1
comprobar "una simulación no cuenta como instalada" abre
env PATH="$caso/bin:$PATH" sh "$equipo/scripts/finish-install.sh" --si
completar MACDOTS_GUI=1
comprobar "todo al día, no molesta" no_abre
completar MACDOTS_GUI=1 FALTAN=algo
comprobar "falta un paquete, abre terminal" abre
printf 'x\n' >"$equipo/src/a"
git -C "$equipo" add -A
autor -C "$equipo" commit -qm barra
completar MACDOTS_GUI=1
comprobar "solo cambió la barra, no molesta" no_abre
printf 'dos\n' >"$equipo/packages/pacman.txt"
autor -C "$equipo" commit -qam paquetes
completar MACDOTS_GUI=1
comprobar "cambió el sistema, abre terminal" abre
completar_falta() { env PATH="$caso/bin:$PATH" FALTAN="${1:-}" sh "$equipo/scripts/finish-install.sh" --falta; }
comprobar "--falta: hay cambios de sistema sin aplicar" completar_falta
env PATH="$caso/bin:$PATH" sh "$equipo/scripts/finish-install.sh" --si
comprobar "--falta: recién instalado, nada" sh -c '! env PATH="$1:$PATH" FALTAN= sh "$2" --falta' _ "$caso/bin" "$equipo/scripts/finish-install.sh"
printf 'tres\n' >"$equipo/packages/pacman.txt"
autor -C "$equipo" commit -qam mas
completar MACDOTS_GUI=1 MACDOTS_SISTEMA=1
comprobar "con contraseña en la ventana no abre terminal" no_abre
completar MACDOTS_GUI=1
comprobar "y deja el sistema apuntado como aplicado" no_abre
mkdir -p "$HOME/.local/state/macdots" && touch "$HOME/.local/state/macdots/no-password"
printf 'cuatro\n' >"$equipo/packages/pacman.txt"
autor -C "$equipo" commit -qam otra
completar MACDOTS_GUI=1 MACDOTS_SISTEMA=1
completar MACDOTS_GUI=1
comprobar "si canceló la contraseña, sigue pendiente" abre
comprobar "install.sh lo llama al terminar" contiene "$raiz/install.sh" 'scripts/finish-install.sh'

echo "sin versión nueva, solo los paquetes"
preparar paquetes
mkdir -p "$dev/scripts" "$caso/bin"
cp "$raiz/scripts/finish-install.sh" "$dev/scripts/"
git -C "$dev" add -A
autor -C "$dev" commit -qm guiones
git -C "$equipo" pull -q
printf '#!/bin/sh\necho "$@" >>"%s/pacman"\n' "$caso" >"$caso/bin/pacman"
printf '#!/bin/sh\n[ "$1" = -A ] && shift\nexec "$@"\n' >"$caso/bin/sudo"
chmod +x "$caso/bin/"*
git -C "$equipo" rev-parse HEAD >"$HOME/.local/state/macdots/system-applied"
rm -f "$HOME/.local/state/macdots/progress"
correr() { # argumentos de update.sh
  rm -f "$caso/instalado" "$caso/pacman"
  env PATH="$caso/bin:$PATH" "$equipo/update.sh" "$@" >"$caso/salida" 2>&1
}
instala() { test -f "$caso/instalado"; }
no_instala() { ! instala; }
correr
comprobar "actualiza los paquetes" contiene "$caso/pacman" -Syu
comprobar "sin ejecutar el instalador" no_instala
correr --si
comprobar "con opciones, el instalador entero" instala
touch "$HOME/.local/state/macdots/progress"
correr
comprobar "con una instalación a medias, el instalador" instala
rm "$HOME/.local/state/macdots/progress"
printf 'tres\n' >"$dev/config.txt"
autor -C "$dev" commit -qam v3
correr
comprobar "con versión nueva, el instalador" instala

echo "los binarios de una versión publicada, después de actualizar"
preparar binarios
mkdir -p "$dev/scripts" "$dev/i18n" "$dev/releases/download/v9.0.0"
cp "$raiz/scripts/fetch-binaries.sh" "$raiz/scripts/language.sh" "$dev/scripts/"
cp "$raiz/i18n/install.jsonl" "$dev/i18n/"
git -C "$dev" add scripts i18n
autor -C "$dev" commit -qm v9
git -C "$dev" tag v9.0.0
(
  cd "$dev/releases/download/v9.0.0" || exit 1
  for b in macdots-install mac macd; do printf '#!/bin/sh\n' >"$b" && chmod +x "$b"; done
  tar -czf macdots-x86_64.tar.gz macdots-install mac macd && sha256sum macdots-x86_64.tar.gz >SHA256SUMS
)
actualizar
comprobar "se descargan sin compilar" \
  env MACDOTS_BINARIOS_URL="file://$dev/releases/download" sh "$equipo/scripts/fetch-binaries.sh" "$equipo"

[ "$fallos" = 0 ] && echo "actualizador: todo bien" && exit 0
echo "actualizador: $fallos comprobaciones fallan"
exit 1
