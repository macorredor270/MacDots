#!/usr/bin/env sh
# SUDO_ASKPASS de Ajustes → Seguridad: la contraseña se pide dentro de Ajustes.
clave=$(ags request -i typetest clave-seguridad 2>/dev/null) || exit 1
[ -n "$clave" ] && [ "$clave" != "-" ] || exit 1
printf '%s\n' "$clave"
