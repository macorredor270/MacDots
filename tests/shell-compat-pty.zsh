#!/usr/bin/env zsh
# Prueba interactiva: una zsh de verdad en un pseudo-terminal, pulsando Enter.
zmodload zsh/zpty
raiz=${0:A:h:h}
zpty prueba zsh -f -i
envia() { zpty -w prueba "$1"; sleep 0.6 }
envia "setopt HIST_IGNORE_SPACE; PS1='> '; HISTSIZE=100; source $raiz/config/macdots/shell-compat.zsh"
envia 'declare -A m; m[x]=hola; echo "resultado-bash ${m[x]} ${!m[@]}"'
envia 'set -gx MAC_PRUEBA valor-de-fish'
envia 'echo "persistida=$MAC_PRUEBA"'
envia 'bash: echo "forzado=${BASH_VERSION:+si}"'
envia 'for x in 1 2; do echo "zsh-normal-$x"; done'
envia 'fc -ln -6'
salida='' trozo=''
while zpty -r -t prueba trozo; do salida+=$trozo; done
zpty -d prueba
integer mal=0
for esperado in 'resultado-bash hola x' 'persistida=valor-de-fish' 'forzado=si' 'zsh-normal-2'; do
  [[ $salida == *$esperado* ]] || { print "MAL falta: $esperado"; (( mal++ )) }
done
# el historial conserva lo escrito, no la conversión
[[ $salida == *'set -gx MAC_PRUEBA valor-de-fish'* ]] || { print 'MAL historial'; (( mal++ )) }
(( mal )) && print -r -- "$salida" | cat -v | tail -30
print "traductor interactivo: $mal fallos"
(( mal == 0 ))
