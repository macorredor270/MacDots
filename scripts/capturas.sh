#!/usr/bin/env sh
# Genera las capturas del README en un escritorio aislado (un Hyprland anidado),
# con los fondos de muestra y personas inventadas: nada del equipo sale en ellas.
# Uso: scripts/capturas.sh   (necesita sesión Hyprland, grim, magick, awww, kitty
# y Python con aiohttp y pillow; CAPTURAS_PYTHON elige el intérprete).
set -u

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
py=${CAPTURAS_PYTHON:-python3}
"$py" -c 'import aiohttp, PIL' || { echo "falta aiohttp o pillow en $py"; exit 1; }
rt=${XDG_RUNTIME_DIR:?}
t=$(mktemp -d /tmp/capturas.XXXXXX) || exit 1
h=$t/casa
salida=$repo/docs/assets
mkdir -p "$h/.config/typetest" "$h/.config/macdots" "$h/.cache" "$h/.local/state" "$t/run" "$t/bin" "$t/app" "$salida"
chmod 700 "$t/run"
pausa() { python3 -c "import time;time.sleep($1)"; }
sig=

parar() {
  for f in "$t"/*.pid; do
    [ -f "$f" ] && kill -- -"$(ps -o pgid= "$(cat "$f")" | tr -d ' ')" 2>/dev/null
  done
  [ -n "$sig" ] && hyprctl -i "$sig" eval 'hl.dispatch(hl.dsp.exit())' >/dev/null 2>&1
  pausa 1
  rm -rf "$t"
}
trap parar EXIT INT TERM

# ── Escritorio aislado ───────────────────────────────────────────────
cat >"$t/hypr.lua" <<'EOF'
hl.monitor({ output = "", mode = "1920x1080", position = "auto", scale = 1 })
hl.config({
  general = { gaps_in = 4, gaps_out = 8, border_size = 1 },
  decoration = { rounding = 10, blur = { enabled = true, size = 7, passes = 2, vibrancy = 0.35 } },
  misc = { disable_hyprland_logo = true, disable_splash_rendering = true },
  ecosystem = { no_update_news = true, no_donation_nag = true },
})
for _, ns in ipairs({ "^typetest-bar$", "^typetest-popover-.*", "^typetest-settings$", "^typetest-welcome$",
  "^typetest-updater$", "^typetest-fondos$", "^typetest-notif$", "^typetest-taskmanager$" }) do
  hl.layer_rule({ name = "b" .. ns, match = { namespace = ns }, blur = true, ignore_alpha = 0.2 })
end
hl.window_rule({ name = "chat", match = { title = "^MacDots Chat$" }, float = true, size = { 1180, 760 }, center = true })
hl.window_rule({ name = "term", match = { class = "^kitty$" }, float = true, size = { 900, 560 }, center = true })
EOF
antes=$(ls "$rt/hypr")
env -u HYPRLAND_INSTANCE_SIGNATURE setsid -f sh -c "exec Hyprland -c '$t/hypr.lua' >'$t/hypr.log' 2>&1"
for _ in $(seq 40); do
  nuevo=$(ls "$rt/hypr" | grep -vxF "$antes" | head -1)
  [ -n "$nuevo" ] && [ -S "$rt/hypr/$nuevo/.socket.sock" ] && { sig=$nuevo; break; }
  pausa 0.25
done
[ -n "$sig" ] || { echo "no arrancó el compositor anidado"; exit 1; }
pausa 1.5
hyprctl eval 'hl.dispatch(hl.dsp.window.move({ workspace = 9, follow = false, window = "class:aquamarine" }))' >/dev/null
hyprctl -i "$sig" output create headless >/dev/null
hyprctl -i "$sig" eval 'hl.monitor({ output = "WAYLAND-1", disabled = true })' >/dev/null
wl=$(sed -n 2p "$rt/hypr/$sig/hyprland.lock")
ln -sfn "$rt/hypr" "$t/run/hypr"
ln -sfn "$rt/$wl" "$t/run/wayland-9"
for c in pkill hypridle systemctl notify-send hyprsunset checkupdates; do
  printf '#!/bin/sh\nexit 0\n' >"$t/bin/$c"
  chmod +x "$t/bin/$c"
done
printf '<busconfig><type>session</type><listen>unix:tmpdir=/tmp</listen><policy context="default"><allow send_destination="*" eavesdrop="true"/><allow eavesdrop="true"/><allow own="*"/></policy></busconfig>\n' >"$t/bus.conf"

# Todo lo de dentro corre con un HOME vacío.
dentro() {
  env -i HOME="$h" USER=neo XDG_RUNTIME_DIR="$t/run" XDG_CONFIG_HOME="$h/.config" XDG_CACHE_HOME="$h/.cache" \
    XDG_STATE_HOME="$h/.local/state" WAYLAND_DISPLAY=wayland-9 HYPRLAND_INSTANCE_SIGNATURE="$sig" \
    PATH="$t/bin:/usr/bin" LANG=es_ES.UTF-8 GDK_BACKEND=wayland "$@"
}

dentro setsid -f sh -c "echo \$\$ >'$t/fondo.pid'; exec awww-daemon >'$t/awww.log' 2>&1"
pausa 1
dentro awww img --transition-type none "$repo/samples/sample-01.jpg"
dentro python3 "$repo/scripts/extract_palette.py" "$repo/samples/sample-01.jpg" --apply >/dev/null 2>&1
printf '%s\n' "$repo/samples/sample-01.jpg" >"$h/.cache/fondo_current"

# ── Comunidad de mentira ─────────────────────────────────────────────
cat >"$t/servidor.py" <<EOF
import sys
from pathlib import Path
sys.path.insert(0, "$repo/server")
sys.dont_write_bytecode = True
from aiohttp import web
from comunidad import Comunidad, Limites, crear_app
c = Comunidad(Path("$t/datos"), Limites(novato=0, bits=8, rafaga=20))
web.run_app(crear_app(c), host="127.0.0.1", port=8798, access_log=None, print=None)
EOF
setsid -f sh -c "echo \$\$ >'$t/srv.pid'; exec '$py' '$t/servidor.py' >'$t/srv.log' 2>&1"
pausa 2
echo http://127.0.0.1:8798 >"$h/.config/macdots/comunidad.url"
printf '{"community": true, "nick": "neo", "frase": "sigo al conejo blanco"}\n' >"$h/.config/typetest/settings.json"

# ── La barra ─────────────────────────────────────────────────────────
cp -r "$repo/app.tsx" "$repo/style.css" "$repo/src" "$repo/assets" "$repo/i18n" "$repo/config" "$repo/scripts" \
  "$repo/env.d.ts" "$repo/tsconfig.json" "$repo/package.json" "$repo/@girs" "$repo/actualizar.sh" "$t/app/"
git -C "$repo" rev-parse HEAD >/dev/null && cp -r "$repo/.git" "$t/app/"
# Con la Bienvenida ya vista, no se abre sola encima de las capturas.
mkdir -p "$h/.local/state/macdots" "$t/app/target/release"
git -C "$repo" rev-parse --short HEAD >"$h/.local/state/macdots/welcomed_sha"
[ -x "$repo/target/release/shell-core" ] && ln -s "$repo/target/release/shell-core" "$t/app/target/release/"
ags bundle --define "SRC=\"$t/app\"" "$t/app/app.tsx" "$t/shell" >"$t/bundle.log" 2>&1 || { tail -5 "$t/bundle.log"; exit 1; }
dentro setsid -f dbus-run-session --config-file="$t/bus.conf" -- sh -c \
  "echo \$\$ >'$t/barra.pid'; echo \$DBUS_SESSION_BUS_ADDRESS >'$t/bus'; exec '$t/shell' >'$t/barra.log' 2>&1"
pausa 9
pedir() { env -i PATH=/usr/bin XDG_RUNTIME_DIR="$t/run" DBUS_SESSION_BUS_ADDRESS="$(cat "$t/bus")" timeout 6 ags request -i typetest "$@" >/dev/null 2>&1; }
foto() { # nombre
  pausa 2
  mon=$(hyprctl -i "$sig" monitors | awk '/^Monitor HEADLESS/{print $2; exit}')
  env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim -o "$mon" "$t/$1.png" &&
    magick "$t/$1.png" -resize 1600x -quality 86 "$salida/$1.jpg" && echo "  $1.jpg"
}

# Personas inventadas, conectadas de verdad mientras se hacen las capturas.
cat >"$t/gente.py" <<'EOF'
import hashlib, io, json, sys, threading, time, urllib.request
from PIL import Image, ImageDraw
URL, propia = "http://127.0.0.1:8798", sys.argv[1]
def pedir(metodo, ruta, clave, cuerpo=None, tipo="application/json"):
    datos = json.dumps(cuerpo).encode() if tipo == "application/json" and cuerpo is not None else cuerpo
    r = urllib.request.Request(URL + ruta, datos, {"Authorization": "Bearer " + clave, "Content-Type": tipo}, method=metodo)
    return urllib.request.urlopen(r, timeout=20)
def alta(nombre, frase, c1, c2):
    clave = hashlib.sha256(nombre.encode()).hexdigest()
    reto = json.load(pedir("GET", "/reto", clave))
    n = 0
    while int.from_bytes(hashlib.sha256(f"{reto['reto']}:{n}".encode()).digest(), "big") >> (256 - reto["bits"]):
        n += 1
    pedir("POST", "/registro", clave, {"apodo": nombre, "frase": frase, "reto": reto["reto"], "solucion": str(n)})
    img = Image.new("RGB", (256, 256), c1)
    d = ImageDraw.Draw(img)
    d.ellipse((40, 130, 216, 330), fill=c2)
    d.ellipse((78, 46, 178, 146), fill=c2)
    png = io.BytesIO(); img.save(png, "PNG")
    pedir("PUT", "/avatar", clave, png.getvalue(), "application/octet-stream")
    flujo = pedir("GET", "/eventos", clave)
    threading.Thread(target=lambda: [None for _ in flujo], daemon=True).start()
    return clave
def decir(clave, texto):
    pedir("POST", "/mensajes", clave, {"texto": texto}); time.sleep(0.4)
t = alta("trinity", "despierta", (38, 70, 120), (150, 200, 255))
m = alta("morfeo", "píldora roja", (90, 30, 40), (255, 160, 150))
o = alta("oraculo", "tengo galletas", (30, 90, 60), (150, 240, 190))
decir(t, "¿Alguien ha probado ya el chat nuevo?")
decir(m, "Sí. Se puede poner a pantalla completa con F11")
decir(propia, "Y los archivos se arrastran encima de la ventana")
decir(o, "Os paso el fondo que estoy usando")
foto = io.BytesIO(); Image.open(sys.argv[2]).convert("RGB").resize((960, 540)).save(foto, "JPEG", quality=88)
pedir("POST", "/archivos?nombre=fondo.jpg", o, foto.getvalue(), "application/octet-stream")
time.sleep(0.5)
decir(t, "Muy bueno, me lo quedo")
time.sleep(300)
EOF
clave=$(cat "$h/.local/state/macdots/comunidad/clave" 2>/dev/null)
[ -n "$clave" ] || { echo "la barra no creó su clave"; tail -5 "$t/barra.log"; exit 1; }
setsid -f sh -c "echo \$\$ >'$t/gente.pid'; exec '$py' '$t/gente.py' '$clave' '$repo/samples/sample-02.jpg' >'$t/gente.log' 2>&1"
pausa 7

# ── Capturas ─────────────────────────────────────────────────────────
echo "capturas en $salida:"
dentro setsid -f sh -c "echo \$\$ >'$t/kitty.pid'; exec kitty --config '$repo/config/kitty/kitty.conf' -o background_opacity=0.82 sh -c 'cd \"$repo\"; git log --oneline -9; echo; ls; sleep 300' >'$t/kitty.log' 2>&1"
pausa 2
foto shot-desktop
kill -- -"$(ps -o pgid= "$(cat "$t/kitty.pid")" | tr -d ' ')" 2>/dev/null
rm -f "$t/kitty.pid"

pedir chat open
foto shot-chat
pedir chat
pedir toggle-settings
foto shot-ajustes
pedir toggle-settings
pedir welcome
foto shot-bienvenida
pedir welcome
aviso() { dentro env DBUS_SESSION_BUS_ADDRESS="$(cat "$t/bus")" /usr/bin/notify-send -a "$1" "$2" "$3"; }
aviso Firefox "Descarga completada" "fondo.jpg"
aviso Sistema "Batería cargada" "Ya puedes desconectar el cargador"
pausa 7
pedir notifications
foto shot-avisos
pedir notifications
pedir toggle-fondos
pausa 3
foto shot-fondos
pedir toggle-fondos

# ── Galería completa (docs/CAPTURAS.md) ──────────────────────────────
# CAPTURAS_BIN: carpeta con shell-core e instalador ya compilados.
bin=${CAPTURAS_BIN:-}
if [ -n "$bin" ] && [ -x "$bin/shell-core" ] && [ -x "$bin/instalador" ]; then
salida=$repo/docs/assets/galeria
mkdir -p "$salida"
echo "galería en $salida:"
tec() { dentro wtype "$@"; }
decir() { "$py" - "$1" <<'PY'
import hashlib, json, sys, urllib.request
clave = hashlib.sha256(b"trinity").hexdigest()
r = urllib.request.Request("http://127.0.0.1:8798/mensajes", json.dumps({"texto": sys.argv[1]}).encode(),
    {"Authorization": "Bearer " + clave, "Content-Type": "application/json"}, method="POST")
urllib.request.urlopen(r, timeout=20)
PY
}
apagar() { kill -- -"$(ps -o pgid= "$(cat "$t/barra.pid")" | tr -d ' ')" 2>/dev/null; rm -f "$t/barra.pid"; pausa 1; }
encender() {
  dentro setsid -f dbus-run-session --config-file="$t/bus.conf" -- sh -c \
    "echo \$\$ >'$t/barra.pid'; echo \$DBUS_SESSION_BUS_ADDRESS >'$t/bus'; exec '$t/shell' >>'$t/barra.log' 2>&1"
  pausa 9
}
for p in escritorio barra pantallas audio comunidad acerca; do
  pedir toggle-settings "$p"; foto "ajustes-$p"; pedir toggle-settings
done
# El de sonido y red no: enseña el nombre de la Wi-Fi de casa.
for m in menu clock system workspaces; do
  pedir module "$m"; foto "desplegable-$m"; pedir module "$m"
done
decir "¿Habéis visto el aviso con botones para silenciar?"; foto aviso-chat
pausa 7

# Solo los procesos del escritorio: nada de lo que haya abierto en este equipo.
rm -f "$t/app/target/release/shell-core"
cat >"$t/app/target/release/shell-core" <<EOF2
#!/bin/sh
[ "\$1" = --procs ] || exec "$bin/shell-core" "\$@"
"$bin/shell-core" --procs | python3 -u -c '
import json, sys
vistos = ("Hyprland", "gjs", "kitty", "shell-core", "awww-daemon", "pipewire", "pipewire-pulse", "wireplumber", "Xwayland", "rofi", "systemd")
for linea in sys.stdin:
    d = json.loads(linea)
    d["procs"] = [dict(p, user="neo", cmd=p["name"]) for p in d["procs"] if p["name"] in vistos]
    d["proc_count"] = len(d["procs"])
    print(json.dumps(d), flush=True)
'
EOF2
chmod +x "$t/app/target/release/shell-core"
pedir taskmanager open; pausa 6; foto administrador; pedir taskmanager

printf "PS1='neo@macdots %%~ %%%% '\\n" >"$h/.zshrc"
# Una actualización de mentira (instalador en modo simulación) que pide clave.
cat >"$t/app/actualizar.sh" <<EOF2
#!/bin/sh
echo "> Ya tienes la última versión."
cd "$repo" && "$bin/instalador" --simular
cd "$t/app"
sleep 6
printf '[sudo] contraseña para neo: ' >/dev/tty
read clave </dev/tty
echo "> Listo."
EOF2
pedir updater run; pausa 2; foto actualizador-pasos
pausa 6; foto actualizador-terminal
tec -k Return; pausa 2; foto actualizador-terminado
tec -k Escape; pedir updater; pausa 1

# Lanzador: solo las entradas de MacDots. La barra se reinicia para quitar
# de en medio la ventana del actualizador.
apagar; encender
mkdir -p "$h/.config/rofi" "$h/.local/share/applications" "$h/.local/share/icons/hicolor/scalable/apps"
cp "$repo/config/rofi/config.rasi" "$repo/config/rofi/typetest.rasi" "$h/.config/rofi/"
cp "$repo"/local-share/*.desktop "$h/.local/share/applications/"
cp "$repo"/local-share/icons/*.svg "$h/.local/share/icons/hicolor/scalable/apps/"
dentro env XDG_CACHE_HOME="$h/.cache" python3 -I "$repo/scripts/rofi_fijar.py"
dentro setsid -f sh -c "echo \$\$ >'$t/rofi.pid'; exec rofi -no-lazy-grab -show drun >'$t/rofi.log' 2>&1"
# Filtrando por «macdots» solo salen las de aquí, no lo instalado en el equipo.
pausa 2; tec macdots; foto lanzador
kill "$(cat "$t/rofi.pid")" 2>/dev/null; rm -f "$t/rofi.pid"

# Los doce idiomas, en una sola imagen.
for l in es en pt fr de it ru pl tr zh ja ko; do
  apagar; printf '%s\n' "$l" >"$h/.config/macdots/idioma"; encender
  pedir welcome; pausa 2
  mon=$(hyprctl -i "$sig" monitors | awk '/^Monitor HEADLESS/{print $2; exit}')
  env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim -o "$mon" "$t/idioma-$l.png"
done
(cd "$t" && magick montage -label '%t' -pointsize 34 idioma-{es,en,pt,fr,de,it}.png idioma-{ru,pl,tr,zh,ja,ko}.png \
  -tile 3x -geometry 640x+6+6 -background '#0b0d12' -fill white -quality 86 "$salida/idiomas.jpg" 2>/dev/null) ||
  (cd "$t" && magick montage -label '%t' -pointsize 34 idioma-es.png idioma-en.png idioma-pt.png idioma-fr.png idioma-de.png idioma-it.png \
    idioma-ru.png idioma-pl.png idioma-tr.png idioma-zh.png idioma-ja.png idioma-ko.png \
    -tile 3x -geometry 640x+6+6 -background '#0b0d12' -fill white -quality 86 "$salida/idiomas.jpg")
echo "  idiomas.jpg"
apagar

# Inicio de sesión (modo de prueba de SDDM) y animación de arranque.
if command -v sddm-greeter-qt6 >/dev/null; then
  # El tema tal como lo deja el instalador: con su fondo y su logo al lado.
  mkdir -p "$t/sddm"
  cp "$repo/extras/sddm/macdots/Main.qml" "$repo/extras/sddm/macdots/metadata.desktop" "$t/sddm/"
  cp "$repo/samples/sample-01.jpg" "$t/sddm/background.jpg"
  cp "$repo/assets/mac-logo.png" "$t/sddm/logo.png"
  dentro env QT_QPA_PLATFORM=wayland setsid -f sh -c "echo \$\$ >'$t/sddm.pid'; exec sddm-greeter-qt6 --test-mode --theme '$t/sddm' >'$t/sddm.log' 2>&1"
  pausa 4; foto inicio-de-sesion
  kill "$(cat "$t/sddm.pid")" 2>/dev/null; rm -f "$t/sddm.pid"
fi
(cd "$repo/extras/plymouth/macdots" && magick montage f10.png f35.png f60.png f85.png f107.png -tile 5x -geometry 320x+4+4 \
  -background black -quality 86 "$salida/arranque-animacion.jpg") && echo "  arranque-animacion.jpg"

# Para volver al bloqueo, la barra otra vez en español.
printf 'es\n' >"$h/.config/macdots/idioma"
encender
salida=$repo/docs/assets
fi

# El bloqueo, lo último: con la pantalla bloqueada ya no se puede hacer otra foto.
pedir lock
pausa 2
foto shot-bloqueo
