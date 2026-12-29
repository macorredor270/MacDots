#!/usr/bin/env zsh
# Pruebas del traductor de la terminal: `zsh tests/shell-compat.zsh`
source ${0:A:h:h}/config/macdots/shell-compat.zsh
integer ok=0 mal=0
es() {  # línea, shell esperada, [línea esperada]
  _mac_route "$1"
  if [[ $reply[1] == $2 && ( $# -lt 3 || $reply[2] == "$3" ) ]]; then
    (( ok++ ))
  else
    (( mal++ )); print -r -- "MAL  ${(qq)1} -> $reply[1] ${(qq)reply[2]}  (esperado $2 ${(qq)3})"
  fi
}
# zsh de toda la vida: no se toca
es 'ls -la' zsh
es 'cd /tmp && echo $PWD | wc -c' zsh
es 'for f in *.txt; do echo $f; done' zsh
es 'if [[ -f a ]]; then echo si; fi' zsh
es 'set -e' zsh
es 'set -o pipefail' zsh
es 'set -- a b' zsh
es 'echo end' zsh
es 'echo "for x; end"' zsh
es "echo 'a; or b'" zsh
es 'for i in 1; do echo "; end"; done' zsh
es 'git commit -m "arreglar; and also"' zsh
es 'echo (date)' zsh
es 'echo "sin cerrar' zsh
es '' zsh
# fish claro
es 'for x in a b; echo $x; end' fish
es 'if test -f a; echo si; end' fish
es 'echo a; and echo b' fish
es 'false; or echo b' fish
es 'function hola; echo hi; end' fish
es 'set -gx FOO bar' zsh 'export FOO="bar"'
es 'set -x EDITOR nvim' zsh 'export EDITOR="nvim"'
es 'set -gx PATH $PATH /opt/bin' zsh 'export PATH="$PATH:/opt/bin"'
es 'set -gx FOO (date)' fish
es 'set -e FOO' zsh 'unset FOO'
es 'set --erase FOO' zsh 'unset FOO'
# bash que zsh no entiende
es 'declare -A m; m[x]=1; echo ${!m[@]}' bash
es 'x=abc; echo ${x^^}; echo ${!x*}' bash
# forzado a mano
es 'bash: echo ${BASH_VERSION}' bash 'echo ${BASH_VERSION}'
es 'fish: echo (date)' fish 'echo (date)'

# lo que usan las pestañas de `claude` y `agents` está en el proyecto y se puede ejecutar
repo=${0:A:h:h}
usados=(${(fu)"$(grep -oh 'macdots/agents/[a-z.]*' $repo/config/macdots/agents/tmux.conf $repo/shell/.zshrc)"})
(( $#usados == 4 )) || { (( mal++ )); print "MAL  agentes: $usados" }
for f in $usados; do
  [[ -x $repo/config/$f || ( $f == *.conf && -r $repo/config/$f ) ]] && (( ok++ )) || { (( mal++ )); print "MAL  falta config/$f" }
done

print "traductor: $ok bien, $mal mal"
(( mal == 0 ))
