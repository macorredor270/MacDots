# ── Info del sistema al abrir una terminal ──
# En kitty el logo es una imagen anclada a celdas de texto (placeholders unicode): se mueve y reajusta
# junto con el texto, así que no se descoloca al redimensionar ni al hacer scroll.
_ff_img="${XDG_CONFIG_HOME:-$HOME/.config}/fastfetch/logo.png"
_ff_id=7777                      # id de imagen (se codifica en el color de los placeholders: 0,30,97)

# Fichero con las filas de placeholders ($1 = filas, $2 = columnas) -> imprime su ruta
_ff_logo_file() {
  local -a d=(0305 030D 030E 0310 0312 033D 033E 033F 0346 034A 034B 034C 0350 0351 0352 0357 035B 0363 0364 0365 0366 0367 0368 0369 036A 036B 036C 036D 036E 036F 0483 0484)
  local f=${XDG_RUNTIME_DIR:-/tmp}/ff-logo.$$ r c line ph=$'\U10EEEE'
  : > $f
  for (( r=0; r<$1; r++ )); do
    line=$'\e[38;2;0;30;97m'${ph}${(#)$((16#${d[r+1]}))}${(#)$((16#${d[1]}))}
    for (( c=1; c<$2; c++ )); do line+=$ph; done
    print -r -- "$line"$'\e[39m' >> $f
  done
  print -r -- $f
}

_ff_render() {
  command -v fastfetch >/dev/null || return 0     # equipo sin fastfetch: nada que dibujar
  local l c h w f top=1
  local gen=${XDG_CACHE_HOME:-$HOME/.cache}/macdots/terminal   # lo que macd tiñe con el fondo de pantalla
  local -a conf=()
  [[ -r $gen/fastfetch.jsonc ]] && conf=(-c $gen/fastfetch.jsonc)
  typeset -g _ff_size=$(stty size 2>/dev/null)
  read -r l c <<< "$_ff_size"; l=${l:-24}; c=${c:-80}
  (( c < 50 || l < 9 )) && return 0                # ventana demasiado pequeña: no mostrar nada
  if [[ $TERM == xterm-kitty && -r $_ff_img ]]; then
    # 12 filas de alto x 22 cols encajan 1:1 con las 13 líneas de datos (m1ke@cachyos .. Disk)
    h=$(( l - 6 )); (( h > 12 )) && h=12
    w=$(( (h * 11) / 6 ))                          # proporción 1:1 en celdas Kitty (~2x alto que ancho)
    (( c - w - 5 < 46 )) && { w=$(( c - 51 )); h=$(( (w * 6) / 11 )); top=0; }
    (( w > 22 )) && { w=22; h=12; }
    if (( h >= 5 && w >= 8 )); then
      f=$(_ff_logo_file $h $w)
      printf '\e_Ga=d,d=I,i=%d,q=2\e\\' $_ff_id   # liberar la imagen anterior
      local img=${_ff_img:A}
      [[ -r $gen/loop.esc ]] && img=$gen/00.png      # con ola de color
      printf '\e_Ga=T,U=1,f=100,t=f,i=%d,c=%d,r=%d,q=2;%s\e\\' $_ff_id $w $h "$(print -rn -- $img | base64 -w0)"
      [[ -r $gen/loop.esc ]] && print -rn -- "$(<$gen/loop.esc)"
      local -a args=($conf --logo "$f" --logo-type file-raw --logo-width $w --logo-height $h --logo-padding-top $top --logo-padding-left 1 --logo-padding-right 3)
      if   (( h >= 11 && c >= 82 )); then fastfetch $args
      elif (( h >= 7  && c >= 64 )); then fastfetch $args -s title:separator:os:kernel:cpu:gpu:memory:disk
      else                                fastfetch $args -s title:os:cpu:memory
      fi
      rm -f -- $f
      return
    fi
  fi
  # Sin kitty o ventana mínima: logo ASCII de MacDots
  if (( l >= 22 && c >= 90 )); then fastfetch $conf --logo-type file --logo "${XDG_CONFIG_HOME:-$HOME/.config}/fastfetch/logo.txt"
  elif (( l >= 9 )); then fastfetch $conf --logo-type file --logo "${XDG_CONFIG_HOME:-$HOME/.config}/fastfetch/logo.txt" --logo-padding-top 0 -s title:separator:os:cpu:memory:disk
  fi
}
if [[ -o interactive && -z "$_ff_shown" && ! -e ${XDG_CONFIG_HOME:-$HOME/.config}/macdots/no-greeting ]]; then
  typeset -g _ff_shown=1
  unset FASTFETCH_SHOWN
  # Sin esperar a Hyprland: si la ventana cambia antes del primer prompt, se repinta entonces.
  _ff_render   # la línea en blanco posterior la pone starship (add_newline)
  _ff_redraw() {
    print -n '\e[?2026h\e[H\e[2J\e[3J'   # borrar y pintar en un solo fotograma, sin parpadeo
    _ff_render
    print -n '\e[?2026l'
  }
  # Redibujar al cambiar el tamaño SOLO mientras no hayas ejecutado ningún comando
  # (si ya hay salida de comandos en pantalla no se toca nada: el logo se reajusta con el texto).
  typeset -g _ff_h0=$HISTCMD _ff_busy=0
  TRAPWINCH() {
    (( HISTCMD == _ff_h0 && ! _ff_busy )) || return 0
    [[ -o interactive && -w /dev/tty ]] || return 0
    (( ${+_ff_ready} )) || return 0                 # antes del primer prompt lo mira _ff_mark_ready
    _ff_busy=1
    {
      local p q i                                   # esperar a que termine de arrastrarse
      for i in {1..10}; do p=$(stty size 2>/dev/null); sleep 0.04; q=$(stty size 2>/dev/null); [[ $p == $q ]] && break; done
      zle -I 2>/dev/null
      _ff_redraw
    } >/dev/tty 2>&1
    zle && zle reset-prompt
    _ff_busy=0
  }
  _ff_mark_ready() {
    typeset -g _ff_ready=1
    precmd_functions=(${precmd_functions:#_ff_mark_ready})
    [[ $(stty size 2>/dev/null) == $_ff_size ]] || _ff_redraw
  }
  precmd_functions+=(_ff_mark_ready)
fi

# ── Historial ──
HISTFILE=~/.zsh_history; _zcomp=~/.cache/zcompdump
HISTSIZE=50000
SAVEHIST=50000
setopt APPEND_HISTORY SHARE_HISTORY HIST_IGNORE_DUPS HIST_IGNORE_SPACE

# ── Opciones ──
setopt AUTO_CD INTERACTIVE_COMMENTS NO_BEEP
bindkey -e

# ── Completado (+ compatibilidad con completados de bash) ──
fpath=(/usr/share/zsh/site-functions $fpath)
autoload -Uz compinit && compinit -C -d "$_zcomp"
zstyle ':completion:*' menu select
zstyle ':completion:*' matcher-list 'm:{a-z}={A-Za-z}'
autoload -Uz bashcompinit && bashcompinit

# ── Terminal universal (zsh + bash + fish) ──
# Antes de los plugins, para que ellos envuelvan también este Enter.
source ~/.config/macdots/shell-compat.zsh 2>/dev/null
# Ctrl+R busca en el historial; una orden que falta sugiere su paquete.
command -v fzf >/dev/null && source <(fzf --zsh) 2>/dev/null
source /usr/share/doc/pkgfile/command-not-found.zsh 2>/dev/null

# ── Plugins ──
source /usr/share/zsh/plugins/zsh-autosuggestions/zsh-autosuggestions.zsh 2>/dev/null
source /usr/share/zsh/plugins/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh 2>/dev/null

# ── Colores de escritura: monocromo con acento azul acero ──
ZSH_AUTOSUGGEST_HIGHLIGHT_STYLE='fg=#5c6370'
typeset -A ZSH_HIGHLIGHT_STYLES
ZSH_HIGHLIGHT_STYLES[command]='fg=#e6e6e6'
ZSH_HIGHLIGHT_STYLES[builtin]='fg=#e6e6e6'
ZSH_HIGHLIGHT_STYLES[alias]='fg=#e6e6e6'
ZSH_HIGHLIGHT_STYLES[function]='fg=#e6e6e6'
ZSH_HIGHLIGHT_STYLES[precommand]='fg=#e6e6e6,underline'
ZSH_HIGHLIGHT_STYLES[reserved-word]='fg=#5c9ae6'
ZSH_HIGHLIGHT_STYLES[commandseparator]='fg=#5c9ae6'
ZSH_HIGHLIGHT_STYLES[path]='fg=#c9d1d9,underline'
ZSH_HIGHLIGHT_STYLES[globbing]='fg=#5c9ae6'
ZSH_HIGHLIGHT_STYLES[single-hyphen-option]='fg=#9aa5b1'
ZSH_HIGHLIGHT_STYLES[double-hyphen-option]='fg=#9aa5b1'
ZSH_HIGHLIGHT_STYLES[single-quoted-argument]='fg=#a9b8cf'
ZSH_HIGHLIGHT_STYLES[double-quoted-argument]='fg=#a9b8cf'
ZSH_HIGHLIGHT_STYLES[unknown-token]='fg=#e06c75'

# ── Entorno ──
export TERMINAL=kitty
export EDITOR=nano
export PATH="$HOME/.local/bin:$PATH"

# ── Alias ──
# Lista compartida con bash y fish (config/macdots/alias.list).
if [[ -r ~/.config/macdots/alias.list ]]; then
  while IFS='=' read -r _nombre _valor; do
    [[ $_nombre == [[:alnum:]._-]* ]] && alias -- "$_nombre=$_valor"
  done < ~/.config/macdots/alias.list
  unset _nombre _valor
fi

# ── Prompt ──
setopt TRANSIENT_RPROMPT   # quita la pastilla de la hora del prompt de la derecha al ejecutar: así no se descuadra al redimensionar
command -v starship >/dev/null && eval "$(starship init zsh)"

# ── z: saltar a carpetas ya visitadas (z <parte-del-nombre>) ──
command -v zoxide >/dev/null && eval "$(zoxide init zsh --cmd z)"

# ── claude: sin argumentos abre el selector de sesiones (vista previa, ✨ nueva, Ctrl-P solo esta carpeta, Ctrl-A todas); `claude new` abre una nueva.
# Claude Code: full window, near-black background and one tab per session (tmux -L claude).
_claude_look() {
  local kitty=$KITTY_WINDOW_ID
  printf '\e]11;#0a0a0a\a'
  if [[ -n $kitty ]]; then
    kitten @ set-background-opacity --match=id:$kitty 1 2>/dev/null
    kitten @ set-spacing --match=id:$kitty padding=0 2>/dev/null
  fi
  { "$@" } always {
    printf '\e]111\a'
    if [[ -n $kitty ]]; then
      # --toggle con el valor actual vuelve a la opacidad elegida en Ajustes
      kitten @ set-background-opacity --match=id:$kitty --toggle 1 2>/dev/null
      kitten @ set-spacing --match=id:$kitty padding=default 2>/dev/null
    fi
  }
}
claude() {
  # flags, subcommands and pipes: plain Claude Code. Everything else: our Rust screens.
  case $1 in
    -*|accept-program|agents|attach|auth|auto-mode|doctor|gateway|help|import|install|kill|logs|mcp|plugin|plugins|purge|respawn|rm|setup-token|stop|ultrareview|update|upgrade)
      command claude "$@"; return ;;
  esac
  if [[ ! -t 0 || ! -t 1 ]]; then command claude "$@"; return; fi
  [[ $1 == new ]] && shift
  local -a run tm=(tmux -L claude -f "$HOME/.claude/tmux.conf")
  if (( $# )); then run=("$HOME/.local/bin/mac" claude-chat "$*"); else run=("$HOME/.claude/scripts/claude-tab"); fi
  if [[ -n $TMUX ]]; then "${run[@]}"; return; fi
  # every call opens a new tab; alt+s lists the old sessions
  # reattach to tabs left behind by a closed terminal; a second terminal gets its own set
  if [[ $($tm display -p -t '=mac:' '#{session_attached}' 2>/dev/null) == 0 ]]; then
    $tm new-window -t '=mac:' -c "$PWD" "${(j: :)${(@q)run}}"
    _claude_look $tm attach -t '=mac'
  else
    local name=mac
    $tm has-session -t '=mac' 2>/dev/null && name=mac-$$
    _claude_look $tm new-session -s $name -c "$PWD" "${(j: :)${(@q)run}}"
  fi
}

# ── atajos del sistema ──

# Modo bestia (solo si los scripts están en este equipo)
if command -v bestia-on >/dev/null; then
  alias bestia-on='sudo bestia-on' bestia-off='sudo bestia-off' bestia-status='sudo bestia-status'
fi

# Composio CLI
export PATH="$HOME/.local/bin:$PATH"
alias tv='vlc "${XDG_DATA_HOME:-$HOME/.local/share}/iptv/espana.m3u"'
command -v fnm >/dev/null && eval "$(fnm env --use-on-cd --shell zsh)"

# ── Código con colores y formateo (bat, glow, fmt-code) ──
if command -v bat >/dev/null; then
  alias cat='bat --style=plain --paging=never'   # cat con colores (en pipes se comporta como cat normal)
  alias ver='bat'                                 # con números de línea, cabecera y paginador
  export MANPAGER="sh -c 'col -bx | bat -l man -p'"
  export MANROFFOPT="-c"
fi
command -v glow >/dev/null && alias md='glow -p'  # markdown renderizado con colores
# formatear archivos de código en el sitio: formatear a.py b.js c.rs ...  (nano: Alt+F)
formatear() { local f; for f in "$@"; do fmt-code "$f" && print -P "%F{green}✔%f $f"; done; }
# formatear y mostrar con colores
fv() { formatear "$@" && bat "$@"; }
alias codex='command codex -c log_dir="$HOME/.codex/log"'

# opencode
export PATH=$HOME/.opencode/bin:$PATH


# Added by Antigravity CLI installer
export PATH="$HOME/.local/bin:$PATH"
export PATH="$HOME/.local/bin:$PATH"

# kilo
export PATH=$HOME/.kilo/bin:$PATH

# Ajustes y alias propios de cada equipo, fuera del repositorio.
[[ -r "$HOME/.zshrc.local" ]] && source "$HOME/.zshrc.local"
alias zed="zeditor"
export PATH="$PATH:."
alias github-cli="gh"

# --- Free LLM API ---
[ -f "$HOME/.config/freellm/env" ] && source "$HOME/.config/freellm/env"

# Usar Claude Code con OpenRouter (cambia el modelo :free si quieres otro)
claude-or() {
  ANTHROPIC_BASE_URL="https://openrouter.ai/api" \
  ANTHROPIC_AUTH_TOKEN="$OPENROUTER_API_KEY" \
  ANTHROPIC_API_KEY="" \
  claude "$@"
}

# Usar Claude Code con un gateway local tipo Lapwing (rotación automática ante 429)
claude-gw() {
  ANTHROPIC_BASE_URL="http://127.0.0.1:8399" \
  ANTHROPIC_AUTH_TOKEN="local" \
  ANTHROPIC_API_KEY="" \
  claude "$@"
}

# bun completions
[ -s "/home/m1ke/.bun/_bun" ] && source "/home/m1ke/.bun/_bun"

# bun
export BUN_INSTALL="$HOME/.bun"
export PATH="$BUN_INSTALL/bin:$PATH"
