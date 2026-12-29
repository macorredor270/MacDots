# ── Entorno base (deduplicado y rápido) ──
typeset -U path PATH fpath FPATH
export TERMINAL=kitty
export EDITOR=nano
export BUN_INSTALL="$HOME/.bun"
path=(
  "$HOME/.local/bin"
  "$HOME/.opencode/bin"
  "$HOME/.kilo/bin"
  "$BUN_INSTALL/bin"
  $path
)
fpath=(/usr/share/zsh/site-functions $fpath)

# Detectar TTY Linux / pty básico sin TrueColor ni Nerd Font
_mac_is_tty=0
if [[ $TERM == (linux|vt*|dumb) ]] || [[ -z $COLORTERM && $TERM != (xterm-kitty|xterm-ghostty|alacritty*|wezterm|tmux-256color|screen-256color) ]]; then
  _mac_is_tty=1
  [[ -r ${XDG_CONFIG_HOME:-$HOME/.config}/starship-tty.toml ]] && export STARSHIP_CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}/starship-tty.toml"
fi

# ── Info del sistema al abrir una terminal ──
# En kitty el logo M va anclado a celdas unicode (placeholders): acompaña al texto sin descolocarse.
# En TTY Linux / pty básico usa logo ASCII de 16 colores sin glifos rotos.
_ff_img="${XDG_CONFIG_HOME:-$HOME/.config}/fastfetch/logo.png"
_ff_id=7777                      # id de imagen (codificado en color RGB 0,30,97)
_ff_b64_val=""
_ff_ancho=54                     # columnas que ocupan el logo y su texto

# Genera las filas de placeholders ($1 = filas, $2 = columnas, $3 = fichero destino) sin subshell.
_ff_write_logo_file() {
  local -a d=(0305 030D 030E 0310 0312 033D 033E 033F 0346 034A 034B 034C 0350 0351 0352 0357 035B 0363 0364 0365 0366 0367 0368 0369 036A 036B 036C 036D 036E 036F 0483 0484)
  local r c line ph=$'\U10EEEE'
  : > "$3"
  for (( r=0; r<$1; r++ )); do
    line=$'\e[38;2;0;30;97m'${ph}${(#)$((16#${d[r+1]}))}${(#)$((16#${d[1]}))}
    for (( c=1; c<$2; c++ )); do line+=$ph; done
    (( r )) && print >> "$3"   # sin salto final: fastfetch lo contaría como otra fila
    print -rn -- "$line"$'\e[39m' >> "$3"
  done
}

_ff_render() {
  (( $+commands[fastfetch] )) || return 0
  local l c f
  local cfg=${XDG_CONFIG_HOME:-$HOME/.config}
  # Lo que mide de verdad: zsh se entera tarde si cambia mientras se pinta.
  typeset -g _ff_size=$(stty size 2>/dev/null)
  read -r l c <<< "${_ff_size:-24 80}"
  (( c < 40 || l < 8 )) && return 0

  # 1) Kitty: el logo mide lo mismo que el texto; si no cabe a lo ancho, solo el texto.
  if [[ $TERM == xterm-kitty ]]; then
    printf '\e_Ga=d,d=I,i=%d,q=2\e\\' $_ff_id
    (( l < 14 )) && return 0
    if (( c < _ff_ancho )) || [[ ! -r $_ff_img ]]; then
      fastfetch --logo none
      return
    fi
    f=${XDG_RUNTIME_DIR:-/tmp}/ff-logo.$$
    _ff_write_logo_file 10 20 "$f"
    [[ -n $_ff_b64_val ]] || _ff_b64_val=$(print -rn -- "${_ff_img:A}" | base64 -w0)
    printf '\e_Ga=T,U=1,f=100,t=f,i=%d,c=20,r=10,q=2;%s\e\\' $_ff_id "$_ff_b64_val"
    fastfetch --logo "$f" --logo-type file-raw --logo-width 20 --logo-height 9   # una menos: fastfetch añade la suya
    command rm -f -- "$f"
    return
  fi

  # 2) TTY Linux / pty básico: 100% ASCII + 16 colores ANSI (sin RGB 24-bit ni unicode).
  if (( _mac_is_tty )); then
    local tty_logo="$cfg/fastfetch/logo-tty.txt"
    if (( l >= 11 && c >= 62 )) && [[ -r $tty_logo ]]; then
      fastfetch --config none --logo-type file-raw --logo "$tty_logo" --logo-padding-top 1 --logo-padding-left 1 --logo-padding-right 3 \
        --color-keys cyan --color-title blue --separator " : " \
        -s title:break:os:kernel:shell:cpu:memory:disk:uptime
    else
      fastfetch --config none --logo none --color-keys cyan --color-title blue --separator " : " \
        -s title:break:os:cpu:memory:uptime
    fi
    return
  fi

  # 3) Otras terminales gráficas truecolor (Alacritty, Ghostty, tmux, SSH): logo M en bloques.
  local txt_logo="$cfg/fastfetch/logo.txt"
  if (( l >= 15 && c >= 72 )) && [[ -r $txt_logo ]]; then
    fastfetch --logo-type file-raw --logo "$txt_logo" --logo-padding-top 1 --logo-padding-left 1 --logo-padding-right 3
  elif (( l >= 9 && c >= 58 )) && [[ -r $txt_logo ]]; then
    fastfetch --logo-type file-raw --logo "$txt_logo" --logo-padding-top 0 --logo-padding-left 1 --logo-padding-right 3 \
      -s title:break:os:cpu:memory:disk
  else
    fastfetch --logo none -s title:break:os:cpu:memory:uptime
  fi
}

if [[ -o interactive && -z "$_ff_shown" && ! -e ${XDG_CONFIG_HOME:-$HOME/.config}/macdots/no-greeting ]]; then
  typeset -g _ff_shown=1
  unset FASTFETCH_SHOWN
  _ff_render
  _ff_redraw() {
    print -n '\e[?2026h\e[H\e[2J\e[3J'
    _ff_render
    print -n '\e[?2026l'
  }
  typeset -g _ff_busy=0 _ff_usada=0
  _ff_marca_usada() { _ff_usada=1 }
  preexec_functions+=(_ff_marca_usada)
  # Hasta la primera orden se vuelve a pintar entero. Después no se puede borrar lo que hay
  # en pantalla: si el logo deja de caber, se esconde, y vuelve cuando cabe.
  TRAPWINCH() {
    [[ -o interactive && -w /dev/tty ]] && (( ${+_ff_ready} && ! _ff_busy )) || return 0
    _ff_busy=1
    local ahora
    while ahora=$(stty size </dev/tty 2>/dev/null); [[ -n $ahora && $ahora != $_ff_size ]]; do
      sleep 0.03
      [[ $ahora == "$(stty size </dev/tty)" ]] || continue
      if (( ! _ff_usada )); then
        zle -I 2>/dev/null   # al salir de aquí, zsh vuelve a pintar su línea donde quede el cursor
        _ff_redraw >/dev/tty 2>&1 </dev/tty
      else
        _ff_size=$ahora
        [[ $TERM == xterm-kitty ]] || continue
        if (( ${ahora#* } < _ff_ancho )); then
          printf '\e_Ga=d,d=i,i=%d,q=2\e\\' $_ff_id >/dev/tty
        else
          printf '\e_Ga=p,U=1,i=%d,c=20,r=10,q=2\e\\' $_ff_id >/dev/tty
        fi
      fi
    done
    _ff_busy=0
  }
  _ff_mark_ready() {
    typeset -g _ff_ready=1
    precmd_functions=(${precmd_functions:#_ff_mark_ready})
    [[ "$(stty size 2>/dev/null)" == $_ff_size ]] || _ff_redraw
  }
  precmd_functions+=(_ff_mark_ready)
fi

# ── Historial ──
HISTFILE=~/.zsh_history
_zcomp="${XDG_CACHE_HOME:-$HOME/.cache}/zcompdump"
HISTSIZE=50000
SAVEHIST=50000
setopt APPEND_HISTORY SHARE_HISTORY HIST_IGNORE_DUPS HIST_IGNORE_SPACE

# ── Opciones ──
setopt AUTO_CD INTERACTIVE_COMMENTS NO_BEEP TRANSIENT_RPROMPT
bindkey -e

# ── Completado instantáneo (cacheado) ──
autoload -Uz compinit
if [[ -f $_zcomp ]]; then
  compinit -C -d "$_zcomp"
else
  mkdir -p "${_zcomp:h}"
  compinit -d "$_zcomp"
  zcompile "$_zcomp" 2>/dev/null
fi
zstyle ':completion:*' menu select
zstyle ':completion:*' matcher-list 'm:{a-z}={A-Za-z}'

# ── Terminal universal (zsh + bash + fish) ──
[[ -r ~/.config/macdots/shell-compat.zsh ]] && source ~/.config/macdots/shell-compat.zsh

# ── Init cacheado de herramientas (cero forks de fzf/starship/zoxide/fnm al abrir Kitty) ──
_mac_init_cache="${XDG_CACHE_HOME:-$HOME/.cache}/macdots/zsh-init.zsh"
_mac_need_rebuild=0
if [[ ! -r $_mac_init_cache ]]; then
  _mac_need_rebuild=1
else
  for _bin in fzf starship zoxide; do
    if (( $+commands[$_bin] )) && [[ ${commands[$_bin]} -nt $_mac_init_cache ]]; then
      _mac_need_rebuild=1
      break
    fi
  done
  unset _bin
fi
if (( _mac_need_rebuild )); then
  mkdir -p "${_mac_init_cache:h}"
  {
    (( $+commands[fzf] ))      && fzf --zsh 2>/dev/null
    (( $+commands[starship] )) && starship init zsh 2>/dev/null
    (( $+commands[zoxide] ))   && zoxide init zsh --cmd z 2>/dev/null
  } >| "${_mac_init_cache}.tmp" && command mv -f "${_mac_init_cache}.tmp" "$_mac_init_cache"
  zcompile "$_mac_init_cache" 2>/dev/null
fi
unset _mac_need_rebuild
[[ -r $_mac_init_cache ]] && source "$_mac_init_cache"
unset _mac_init_cache
(( $+commands[fnm] )) && eval "$(fnm env --use-on-cd --shell zsh)"

[[ -r /usr/share/doc/pkgfile/command-not-found.zsh ]] && source /usr/share/doc/pkgfile/command-not-found.zsh

# ── Plugins (asíncronos / límite de longitud para cero lag al pegar) ──
ZSH_AUTOSUGGEST_USE_ASYNC=1
ZSH_AUTOSUGGEST_BUFFER_MAX_SIZE=20
ZSH_AUTOSUGGEST_MANUAL_REBIND=1
ZSH_AUTOSUGGEST_HIGHLIGHT_STYLE='fg=8'
ZSH_HIGHLIGHT_MAXLENGTH=256
[[ -r /usr/share/zsh/plugins/zsh-autosuggestions/zsh-autosuggestions.zsh ]] && source /usr/share/zsh/plugins/zsh-autosuggestions/zsh-autosuggestions.zsh
[[ -r /usr/share/zsh/plugins/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh ]] && source /usr/share/zsh/plugins/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh

# ── Colores de escritura: los de kitty, por su número ──
typeset -A ZSH_HIGHLIGHT_STYLES
for _estilo in command builtin alias function precommand path; do ZSH_HIGHLIGHT_STYLES[$_estilo]='fg=15'; done
for _estilo in single-hyphen-option double-hyphen-option commandseparator reserved-word globbing; do ZSH_HIGHLIGHT_STYLES[$_estilo]='fg=7'; done
for _estilo in single-quoted-argument double-quoted-argument; do ZSH_HIGHLIGHT_STYLES[$_estilo]='fg=2'; done
ZSH_HIGHLIGHT_STYLES[unknown-token]='fg=1'
unset _estilo

# ── Cursor: barra gris de puntas redondas, roja si la última orden falló ──
if [[ $TERM == xterm-kitty ]]; then
  # kitty solo pinta cursores rectos: al final de la línea se esconde el suyo y se enseña una imagen
  # animada (cursor.py) delante de la sugerencia. En medio del texto, la barra normal.
  typeset -g _mac_barra=$'\U10EEEE' _mac_barra_id=7801
  print -rn -- "$(<${${(%):-%N}:A:h}/cursor.apc)"

  _mac_cursor_estado() {
    local salida=$?
    if (( salida && salida != 130 )); then   # 130: Ctrl+C
      _mac_barra_id=7802
      print -n '\e]12;#f0716b\a'
    else
      _mac_barra_id=7801
      print -n '\e]112\a'
    fi
  }
  _mac_cursor_normal() { print -n '\e]112\a' }
  precmd_functions=(_mac_cursor_estado $precmd_functions)
  preexec_functions+=(_mac_cursor_normal)

  _mac_cursor_quita() {
    region_highlight=(${region_highlight:#*memo=mac-cursor})
    POSTDISPLAY=${POSTDISPLAY#$_mac_barra}
  }
  _mac_cursor_pinta() {
    _mac_cursor_quita
    if (( CURSOR == $#BUFFER )); then
      # El color dice a kitty qué imagen va en la celda. Cada tecla la enciende y vuelve a contar.
      local fin=$(( $#BUFFER + $#POSTDISPLAY ))
      region_highlight+=("$#BUFFER $(( $#BUFFER + 1 )) fg=#00${(l:4::0:)$(( [##16] _mac_barra_id ))} memo=mac-cursor")
      # La sugerencia se corre una celda: su última letra también va en gris.
      (( $#POSTDISPLAY )) && region_highlight+=("$fin $(( fin + 1 )) $ZSH_AUTOSUGGEST_HIGHLIGHT_STYLE memo=mac-cursor")
      POSTDISPLAY=$_mac_barra$POSTDISPLAY
      print -n "\e[?25l\e_Ga=a,i=$_mac_barra_id,c=1,s=3,v=12,q=2\e\\" >/dev/tty
    else
      print -n '\e[?25h' >/dev/tty
    fi
  }
  _mac_cursor_termina() { _mac_cursor_quita; POSTDISPLAY=; print -n '\e[?25h' >/dev/tty }
  zle -N _mac_cursor_termina
  # Ctrl+C deja la línea a medias en pantalla: sin la barra.
  TRAPINT() {
    zle && zle _mac_cursor_termina && zle -R
    return $(( 128 + $1 ))
  }
  autoload -Uz add-zle-hook-widget
  add-zle-hook-widget line-init _mac_cursor_pinta
  add-zle-hook-widget line-pre-redraw _mac_cursor_pinta
  add-zle-hook-widget line-finish _mac_cursor_termina
  # Las sugerencias usan el mismo hueco: que nunca tomen la barra por texto.
  if (( $+functions[_zsh_autosuggest_accept] )); then
    for _accion in accept execute partial_accept modify; do
      functions -c _zsh_autosuggest_$_accion _mac_sugerencia_$_accion
      eval "_zsh_autosuggest_$_accion() { _mac_cursor_quita; _mac_sugerencia_$_accion \"\$@\" }"
    done
    unset _accion
    functions -c _zsh_autosuggest_highlight_apply _mac_sugerencia_color
    _zsh_autosuggest_highlight_apply() { _mac_cursor_quita; _mac_sugerencia_color; _mac_cursor_pinta }
  fi
fi

# ── Alias compartidos (config/macdots/alias.list) ──
if [[ -r ~/.config/macdots/alias.list ]]; then
  while IFS='=' read -r _nombre _valor; do
    [[ $_nombre == [[:alnum:]._-]* ]] && alias -- "$_nombre=$_valor"
  done < ~/.config/macdots/alias.list
  unset _nombre _valor
fi

# ── Claude Code: pantalla limpia en Kitty con tmux -L claude ──
_claude_look() {
  local kitty=$KITTY_WINDOW_ID
  printf '\e]11;#0e0e0f\a'
  if [[ -n $kitty ]]; then
    kitten @ set-background-opacity --match=id:$kitty 1 2>/dev/null
    kitten @ set-spacing --match=id:$kitty padding=0 2>/dev/null
  fi
  { "$@" } always {
    printf '\e]111\a'
    if [[ -n $kitty ]]; then
      kitten @ set-background-opacity --match=id:$kitty --toggle 1 2>/dev/null
      kitten @ set-spacing --match=id:$kitty padding=default 2>/dev/null
    fi
  }
}
claude() {
  case $1 in
    -*|accept-program|agents|attach|auth|auto-mode|doctor|gateway|help|import|install|kill|logs|mcp|plugin|plugins|purge|respawn|rm|setup-token|stop|ultrareview|update|upgrade)
      command claude "$@"; return ;;
  esac
  if [[ ! -t 0 || ! -t 1 ]]; then command claude "$@"; return; fi
  [[ $1 == new ]] && shift
  if (( $# )); then _claude_tab "$HOME/.local/bin/mac" claude-chat "$*"; else _claude_tab "$HOME/.local/bin/claude-home"; fi
}
# Todos los agentes: `agents` o `agents codex-acp`
agents() { _claude_tab "$HOME/.local/bin/mac" agents "$@"; }
_claude_tab() {
  local -a run=("$@") tm=(tmux -L claude -f "$HOME/.config/macdots/agents/tmux.conf")
  if [[ -n $TMUX ]] || (( ! $+commands[tmux] )); then "${run[@]}"; return; fi
  if [[ $($tm display -p -t '=mac:' '#{session_attached}' 2>/dev/null) == 0 ]]; then
    $tm new-window -t '=mac:' -c "$PWD" "${(j: :)${(@q)run}}"
    _claude_look $tm attach -t '=mac'
  else
    local name=mac
    $tm has-session -t '=mac' 2>/dev/null && name=mac-$$
    _claude_look $tm new-session -s $name -c "$PWD" "${(j: :)${(@q)run}}"
  fi
}

# ── Atajos del sistema ──
if (( $+commands[bestia-on] )); then
  alias bestia-on='sudo bestia-on' bestia-off='sudo bestia-off' bestia-status='sudo bestia-status'
fi
alias tv='vlc "${XDG_DATA_HOME:-$HOME/.local/share}/iptv/espana.m3u"'

# ── Código con colores y formateo (bat, glow, fmt-code) ──
if (( $+commands[bat] )); then
  alias cat='bat --style=plain --paging=never'
  alias ver='bat'
  export MANPAGER="sh -c 'col -bx | bat -l man -p'"
  export MANROFFOPT="-c"
fi
(( $+commands[glow] )) && alias md='glow -p'
formatear() { local f; for f in "$@"; do fmt-code "$f" && print -P "%F{green}✔%f $f"; done; }
fv() { formatear "$@" && bat "$@"; }
alias codex='command codex -c log_dir="$HOME/.codex/log"'
alias zed="zeditor"
alias github-cli="gh"

# Ajustes y alias propios de cada equipo, fuera del repositorio.
[[ -r "$HOME/.zshrc.local" ]] && source "$HOME/.zshrc.local"

# --- Free LLM API ---
[[ -f "$HOME/.config/freellm/env" ]] && source "$HOME/.config/freellm/env"

claude-or() {
  ANTHROPIC_BASE_URL="https://openrouter.ai/api" \
  ANTHROPIC_AUTH_TOKEN="$OPENROUTER_API_KEY" \
  ANTHROPIC_API_KEY="" \
  claude "$@"
}

claude-gw() {
  ANTHROPIC_BASE_URL="http://127.0.0.1:8399" \
  ANTHROPIC_AUTH_TOKEN="local" \
  ANTHROPIC_API_KEY="" \
  claude "$@"
}

# bun completions
[[ -s "$HOME/.bun/_bun" ]] && source "$HOME/.bun/_bun"
