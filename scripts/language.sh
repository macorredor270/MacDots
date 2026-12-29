# shellcheck shell=sh
# Idioma de install.sh, update.sh y lo que llaman. Se carga con «.», con la carpeta
# del proyecto en MACDOTS_FRASES_DIR. Las frases están en i18n/install.jsonl, por su
# texto en español y en este orden de columnas.
IDIOMAS="es en pt fr de it ru pl tr zh ja ko"

idioma_conocido() {
  case " $IDIOMAS " in *" ${1:-?} "*) return 0 ;; *) return 1 ;; esac
}

# El de --idioma; si no, el guardado; si no, el del sistema; si no, inglés.
leer_idioma() {
  idioma=
  for a in "$@"; do
    case "$a" in --idioma=*) idioma=${a#--idioma=} ;; esac
  done
  idioma_conocido "$idioma" || idioma=$(cat "${HOME:-}/.config/macdots/language" 2>/dev/null) || idioma=
  if ! idioma_conocido "$idioma"; then
    idioma=${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}
    idioma=${idioma%"${idioma#??}"}
  fi
  idioma_conocido "$idioma" || idioma=en
}

# t FRASE [valor…]: la frase en el idioma elegido, con {0}, {1}… puestos.
t() {
  FRASES="$MACDOTS_FRASES_DIR/i18n/install.jsonl" IDIOMA=$idioma IDIOMAS=$IDIOMAS awk '
    function limpia(s) {
      gsub(/\\"/, "\"", s)
      gsub(/\\\\/, "\\", s)
      return s
    }
    BEGIN {
      consola = ENVIRON["TERM"] == "linux"
      idioma = ENVIRON["IDIOMA"]
      # La consola de texto no tiene letras para estos.
      if (consola && idioma ~ /^(ru|zh|ja|ko)$/) idioma = "en"
      n = split(ENVIRON["IDIOMAS"], lista, " ")
      for (i = 1; i <= n; i++) if (lista[i] == idioma) columna = i
      frase = ARGV[1]
      while (columna > 1 && (getline linea < ENVIRON["FRASES"]) > 0) {
        split(substr(linea, 3, length(linea) - 4), c, /","/)
        if (limpia(c[1]) == ARGV[1]) {
          frase = limpia(c[columna])
          break
        }
      }
      if (consola) {
        m = split("ã a ą a õ o ć c ę e ğ g ı i İ I ł l Ł L ń n ś s ş s Ś S Ş S ź z ż z Ź Z Ż Z À A Á A È E Ó O", letras, " ")
        for (i = 1; i < m; i += 2) gsub(letras[i], letras[i + 1], frase)
        gsub("\342\200\231", "\047", frase)
        gsub("\342\200\234|\342\200\235|\342\200\236", "\"", frase)
      }
      for (i = 2; i < ARGC; i++) {
        hueco = "{" (i - 2) "}"
        while ((p = index(frase, hueco)) > 0)
          frase = substr(frase, 1, p - 1) ARGV[i] substr(frase, p + length(hueco))
      }
      print frase
    }' "$@"
}

# La marca de una línea. El botón de actualizar de la barra lee las españolas.
marca() {
  if [ -n "${MACDOTS_GUI:-}" ]; then printf '%s\n' "$1"; else t "$1"; fi
}

# La primera vez, antes de nada: flechas y Enter. Deja el elegido en `idioma` y guardado.
preguntar_idioma() {
  [ -t 0 ] && [ -t 1 ] && command -v stty >/dev/null 2>&1 || return 0
  [ -z "${MACDOTS_GUI:-}${MACDOTS_NONINTERACTIVE:-}" ] || return 0
  # Con MacDots ya instalado se cambia en Ajustes o con --idioma.
  [ ! -f "$HOME/.local/state/macdots/system-applied" ] &&
    [ ! -f "$HOME/.local/state/dotfiles/applied" ] || return 0
  for a in "$@"; do
    case "$a" in instalar | --instalar | --mantener-kde) ;; *) return 0 ;; esac
  done

  if [ "${TERM:-}" = linux ]; then
    flecha='>'
    nombres="Español English Português Français Deutsch Italiano Russian Polski Türkçe Chinese Japanese Korean"
  else
    flecha='›'
    nombres="Español English Português Français Deutsch Italiano Русский Polski Türkçe 中文 日本語 한국어"
  fi
  if [ -z "${NO_COLOR:-}" ]; then
    fuerte=$(printf '\033[1;97m')
    suave=$(printf '\033[38;5;245m')
    normal=$(printf '\033[0m')
  else
    fuerte='' suave='' normal=''
  fi

  antes=$(stty -g)
  trap 'stty "$antes"; printf "\033[?25h\n"; exit 130' INT TERM
  stty -icanon -echo min 1 time 0
  printf '\033[?25l\n'
  vez=0
  while :; do
    # Encima de lo anterior, sin borrar la pantalla: así no parpadea.
    [ "$vez" = 0 ] || printf '\033[17A'
    vez=1
    printf '\r\033[K  %s%s%s\n\033[K\n' "$fuerte" "$(t "Elige tu idioma")" "$normal"
    i=0
    for nombre in $nombres; do
      i=$((i + 1))
      este=$(echo "$IDIOMAS" | cut -d' ' -f"$i")
      if [ "$este" = "$idioma" ]; then
        puesto=$i
        printf '\033[K  %s%s %s%s\n' "$fuerte" "$flecha" "$nombre" "$normal"
      else
        printf '\033[K    %s%s%s\n' "$suave" "$nombre" "$normal"
      fi
    done
    printf '\033[K\n\033[K  %s%s%s\n\033[K\n' "$suave" "$(t "Flechas para moverte, Enter para seguir")" "$normal"
    case "$(dd bs=8 count=1 2>/dev/null)" in
      '') break ;;
      *'[A' | *OA | k) puesto=$(((puesto + 10) % 12 + 1)) ;;
      *'[B' | *OB | j) puesto=$((puesto % 12 + 1)) ;;
    esac
    idioma=$(echo "$IDIOMAS" | cut -d' ' -f"$puesto")
  done
  stty "$antes"
  trap - INT TERM
  printf '\033[?25h'
  mkdir -p "$HOME/.config/macdots" && printf '%s\n' "$idioma" >"$HOME/.config/macdots/language"
}
