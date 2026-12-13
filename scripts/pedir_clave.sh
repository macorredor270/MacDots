#!/usr/bin/env sh
# SUDO_ASKPASS del botón de actualizar: la contraseña se pide dentro de la ventana.
clave=$(ags request -i typetest clave 2>/dev/null) || exit 1
[ -n "$clave" ] && [ "$clave" != "-" ] || exit 1
printf '%s\n' "$clave"
