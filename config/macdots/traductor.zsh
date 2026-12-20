# MacDots · terminal universal: escribe en zsh, bash o fish en la misma terminal.
#
# Al pulsar Enter se decide quién ejecuta la línea. Regla de oro: ante la duda,
# zsh. Solo se desvía lo que zsh no puede leer o lo que es claramente de fish.
#   · forzar:    bash: <orden>     fish: <orden>
#   · apagar:    export MAC_SHELL_ROUTE=0
# Siempre ves en pantalla lo que se ejecuta de verdad.

# Deja en `reply` (shell línea) la decisión para la orden $1.
_mac_route() {
  emulate -L zsh
  setopt extended_glob
  local linea=$1
  reply=(zsh "$linea")
  [[ -z ${linea//[[:space:]]/} ]] && return
  (( ${#linea} > 512 )) || [[ $linea == *$'\n'* ]] && return

  if [[ $linea == (#b)[[:space:]]#(bash|fish):[[:space:]]##(*) ]]; then
    reply=($match[1] "$match[2]")
    return
  fi

  # `set -gx X y` de fish: zsh lo acepta sin error y hace otra cosa.
  if [[ $linea == (#b)[[:space:]]#set[[:space:]]##-(gx|xg|x|Ux|xU|U|g)[[:space:]]##([A-Za-z_][A-Za-z0-9_]#)([[:space:]]##*|) ]]; then
    local nombre=$match[2] resto=${match[3]##[[:space:]]##}
    # Solo se traduce una orden sencilla: así la variable queda en ESTA shell.
    if [[ $resto != *[\;\|\&\<\>\`\(\)]* ]]; then
      local -a valores=(${(z)resto})
      local sep=' '
      [[ $nombre == *PATH ]] && sep=':'
      reply=(zsh "export $nombre=\"${(pj.$sep.)valores}\"")
      return
    fi
    reply=(fish "$linea")
    return
  fi

  # `set -e X` borra en fish, pero en zsh activa «salir al primer error».
  if [[ $linea == (#b)[[:space:]]#set[[:space:]]##(-e|--erase)[[:space:]]##([A-Za-z_][A-Za-z0-9_]#)[[:space:]]# ]]; then
    reply=(zsh "unset $match[2]")
    return
  fi

  # Sintaxis que solo existe en fish: `; and`, `; or` y bloques cerrados con `end`.
  # Lo que va entre comillas es texto: no cuenta como marca.
  local codigo=${linea//\'[^\']#\'/Q}
  codigo=${codigo//\"([^\"\\]|\\?)#\"/Q}
  if [[ $codigo == *\;[[:space:]]#(and|or)[[:space:]]##* ]] ||
    { [[ $codigo == (|*[\;$'\n'])[[:space:]]#(for|if|while|function|switch|begin)(|[[:space:]]*) ]] &&
      [[ $codigo == *[\;$'\n'][[:space:]]#end[[:space:]]#(|\;*) ]] }; then
    reply=(fish "$linea")
    return
  fi

  command zsh -f -n -c "$linea" >/dev/null 2>&1 && return
  if command bash -n -c "$linea" >/dev/null 2>&1; then
    reply=(bash "$linea")
  elif (( $+commands[fish] )) && command fish --no-execute -c "$linea" >/dev/null 2>&1; then
    reply=(fish "$linea")
  fi
}

function bash: { command bash -c "$*" }
function fish: {
  if (( $+commands[fish] )); then
    command fish -c "$*"
  else
    print -u2 "fish no está instalado: sudo pacman -S fish"
    return 127
  fi
}

_mac_accept_line() {
  if [[ ${MAC_SHELL_ROUTE:-1} != 0 && $CONTEXT == start ]]; then
    _mac_route "$BUFFER"
    local shell=$reply[1] linea=$reply[2]
    if [[ $shell != zsh ]]; then
      print -sr -- "$BUFFER"            # el historial guarda lo que escribiste
      BUFFER=" ${shell}: ${(qq)linea}"  # el espacio evita guardar la conversión
    elif [[ $linea != $BUFFER ]]; then
      print -sr -- "$BUFFER"
      BUFFER=" $linea"
    fi
  fi
  zle .accept-line
}

if [[ -o zle ]]; then
  zle -N accept-line _mac_accept_line
fi
