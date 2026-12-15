#!/bin/sh
# Comprueba los tipos de la barra (app.tsx y src/).
# AGS trae su propio código en .ts (/usr/share/ags) y tsc también lo revisa; esos
# errores son de AGS, no de MacDots: se cuentan aparte y no hacen fallar.
#   sh tools/typecheck.sh        (TSC=/ruta/a/tsc para usar otro)
cd "$(dirname "$0")/.." || exit 1
tsc=${TSC:-}
[ -z "$tsc" ] && [ -x node_modules/.bin/tsc ] && tsc=node_modules/.bin/tsc
[ -z "$tsc" ] && tsc=$(command -v tsc)
if [ -z "$tsc" ]; then
  echo "falta TypeScript: ejecuta «npm install» (o TSC=/ruta/a/tsc)" >&2
  exit 2
fi
salida=$("$tsc" --noEmit -p tsconfig.json 2>&1)
propios=$(printf '%s\n' "$salida" | grep -E '^(app\.tsx|env\.d\.ts|src/)[^(]*\([0-9]+,[0-9]+\): error')
ajenos=$(printf '%s\n' "$salida" | grep -c 'error TS')
n=$(printf '%s' "$propios" | grep -c 'error TS')
[ -n "$propios" ] && printf '%s\n' "$propios"
echo "MacDots: $n errores de tipos · AGS del sistema: $((ajenos - n)) (no cuentan)"
[ "$n" -eq 0 ]
