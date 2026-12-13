#
# ~/.bashrc
#

# If not running interactively, don't do anything
[[ $- != *i* ]] && return

alias ls='ls --color=auto'
alias grep='grep --color=auto'
PS1='[\u@\h \W]\$ '


# Banner minimalista al abrir terminal (sin logo ni specs, config completo
# sigue disponible corriendo `fastfetch` a secas)
[ -f "${XDG_CONFIG_HOME:-$HOME/.config}/fastfetch/minimal.jsonc" ] && fastfetch -c "${XDG_CONFIG_HOME:-$HOME/.config}/fastfetch/minimal.jsonc"
echo

# Starship
export PATH="$HOME/.local/bin:$PATH"

# `claude` sin argumentos abre el buscador interactivo de sesiones anteriores
# (equivalente a `claude --resume`); `claude new` fuerza una sesión nueva de
# cero (ignora --resume); con cualquier otro argumento se comporta como
# siempre (claude doctor, claude plugin ..., claude -p "...", etc.)
claude() {
  if [ "$#" -eq 0 ]; then
    command claude --resume
  elif [ "$1" = "new" ]; then
    shift
    command claude "$@"
  else
    command claude "$@"
  fi
}

# Added by LM Studio CLI (lms)
export PATH="$PATH:$HOME/.lmstudio/bin"
# End of LM Studio CLI section

command -v zoxide >/dev/null && eval "$(zoxide init bash)"
export DXVK_CONFIG_FILE="${XDG_CONFIG_HOME:-$HOME/.config}/dxvk/dxvk.conf"

export PATH="$HOME/src/depot_tools:$PATH"

# Si bash es la shell de inicio de sesión, saltar a zsh. Cuando escribes `bash`
# dentro de otra shell (SHLVL > 1) te quedas en bash.
if [ -t 1 ] && [ "${SHLVL:-1}" -le 1 ] && command -v zsh >/dev/null 2>&1; then
  exec zsh
fi

# Modo bestia (solo si los scripts están en este equipo)
if command -v bestia-on >/dev/null; then
  alias bestia-on='sudo bestia-on' bestia-off='sudo bestia-off' bestia-status='sudo bestia-status'
fi
# Rust (solo si está instalado en este equipo)


# Added by Antigravity CLI installer
export PATH="$HOME/.local/bin:$PATH"

# Mismos alias y mismo prompt que en zsh y fish.
if [ -r "$HOME/.config/macdots/alias.list" ]; then
  while IFS='=' read -r _nombre _valor; do
    case $_nombre in [A-Za-z._]*) alias -- "$_nombre=$_valor" ;; esac
  done <"$HOME/.config/macdots/alias.list"
  unset _nombre _valor
fi
[ -r /usr/share/doc/pkgfile/command-not-found.bash ] && . /usr/share/doc/pkgfile/command-not-found.bash
command -v starship >/dev/null && eval "$(starship init bash)"
