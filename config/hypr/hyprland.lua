-- Hyprland (Lua). Migrado desde hyprland.conf.
-- Referencia: https://wiki.hypr.land/Configuring/Start/

local mod = "SUPER"

-- Las herramientas viven en ~/.local/bin: se añade al PATH de la sesión.
local home = os.getenv("HOME") or ""
hl.env("PATH", home .. "/.local/bin:" .. (os.getenv("PATH") or "/usr/local/bin:/usr/bin"))

------------------
---- MONITORES ----
------------------
-- Cada PC tiene sus pantallas en equipo.lua (lo genera el instalador y no va al repo).
-- Si no existe, cualquier pantalla usa su resolución preferida.
local equipo = (os.getenv("XDG_CONFIG_HOME") or (os.getenv("HOME") .. "/.config")) .. "/hypr/equipo.lua"
local f = io.open(equipo, "r")
if f then f:close(); dofile(equipo) end
-- Resolución nativa a su mayor frecuencia ("preferred" deja muchos monitores a 60 Hz).
hl.monitor({ output = "", mode = "highres", position = "auto", scale = "auto" })

-----------------
---- AUTOSTART ----
-----------------
hl.on("hyprland.start", function()
    hl.exec_cmd("dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP")
--     hl.exec_cmd("waybar")
    -- Con libastal-notifd la barra atiende las notificaciones; si no, mako.
    hl.exec_cmd("sh -c '[ -f /usr/lib/girepository-1.0/AstalNotifd-0.1.typelib ] || exec mako'")
    hl.exec_cmd([[sh -c 'c="$HOME/.config/macdots/hypridle.conf"; [ -f "$c" ] && exec hypridle -c "$c"; exec hypridle']])
    hl.exec_cmd("fondo restaurar")   -- último fondo elegido (awww, o swaybg si no está)
    -- Shell MacDots: el proyecto puede estar en cualquier carpeta. Se deduce del
    -- enlace de este archivo o del acceso fijo que crea el instalador.
    hl.exec_cmd([[sh -c 'r=$(readlink -f "$HOME/.config/hypr/hyprland.lua"); r=${r%/config/hypr/hyprland.lua}; [ -f "$r/app.tsx" ] || r=$(readlink -f "$HOME/.local/share/macdots"); if [ -f "$r/app.tsx" ]; then mkdir -p "$HOME/.local/state/typetest"; exec "$r/scripts/macdots-shell" >> "$HOME/.local/state/typetest/shell.log" 2>&1; else notify-send -u critical "MacDots: la barra no arranca" "No encuentro la carpeta del proyecto (¿la moviste o borraste?). Entra en ella y ejecuta ./instalar.sh"; fi']])
    hl.exec_cmd("/usr/lib/polkit-kde-authentication-agent-1")
    hl.exec_cmd("wl-paste --type text --watch cliphist store")
    hl.exec_cmd("wl-paste --type image --watch cliphist store")
end)

--------------------------------
---- ENTORNO (según la GPU) ----
--------------------------------
-- Las variables de NVIDIA solo valen si las pantallas cuelgan de ella. En un portátil
-- híbrido las mueve la gráfica integrada, y forzar NVIDIA deja la pantalla en negro.
local function nvidia_manda()
    local driver = io.open("/proc/driver/nvidia/version", "r")
    if not driver then return false end
    driver:close()
    -- "10": hay pantallas en NVIDIA y ninguna en otra gráfica. "00": nada detectado.
    local p = io.popen([[n=0; o=0; for s in /sys/class/drm/card*-*/status; do
        read -r e < "$s"; [ "$e" = connected ] || continue
        c=${s%/*}; c=${c%%-*}; read -r v < "$c/device/vendor"
        if [ "$v" = 0x10de ]; then n=1; else o=1; fi
      done 2>/dev/null
      if [ "$n$o" = 00 ]; then n=1; grep -qsE '0x(8086|1002)' /sys/class/drm/card*/device/vendor && o=1; fi
      echo "$n$o"]])
    if not p then return false end
    local r = p:read("l")
    p:close()
    return r == "10"
end
local has_nvidia = nvidia_manda()
if has_nvidia then
    hl.env("LIBVA_DRIVER_NAME", "nvidia")
    hl.env("GBM_BACKEND", "nvidia-drm")
    hl.env("__GLX_VENDOR_LIBRARY_NAME", "nvidia")
end
-- Tema oscuro en apps Qt, solo si qt6ct está instalado.
local qt6ct = io.open("/usr/bin/qt6ct", "r")
if qt6ct then qt6ct:close(); hl.env("QT_QPA_PLATFORMTHEME", "qt6ct") end
hl.env("XCURSOR_SIZE", "24")
hl.env("XCURSOR_THEME", "Bibata-Modern-Ice")

---------------------
---- LOOK AND FEEL ----
---------------------
-- Borde activo: acento del fondo (lo escribe extract_palette.py) o blanco Geist.
local activeBorder = { colors = { "rgba(ffffffee)", "rgba(8c8c8cee)" }, angle = 45 }
local accentFile = io.open((os.getenv("HOME") or "") .. "/.cache/typetest_accent", "r")
if accentFile then
    local hex = (accentFile:read("l") or ""):match("^%x%x%x%x%x%x$")
    accentFile:close()
    if hex then activeBorder = "rgb(" .. hex .. ")" end
end

-- Teclado: el del sistema, no uno fijo (con otro idioma no se podría ni desbloquear).
local function teclado()
    local function leer(ruta)
        local f = io.open(ruta, "r")
        if not f then return "" end
        local t = f:read("a") or ""
        f:close()
        return t
    end
    local v = "\n" .. leer("/etc/vconsole.conf")
    local x = leer("/etc/X11/xorg.conf.d/00-keyboard.conf")
    local layout = v:match('\nXKBLAYOUT="?([%w,_-]+)') or x:match('"XkbLayout"%s+"([%w,_-]+)"')
    local variant = v:match('\nXKBVARIANT="?([%w,_-]+)') or x:match('"XkbVariant"%s+"([%w,_-]+)"') or ""
    if not layout then
        -- Solo hay mapa de consola: «de-latin1» es «de», «la-latin1» es «latam».
        local mapa = (v:match('\nKEYMAP="?([%w_-]+)') or "us"):match("^%a+") or "us"
        layout = ({ la = "latam", uk = "gb", jp = "jp", cf = "ca", sg = "ch", sv = "se", dvorak = "us", colemak = "us" })[mapa] or mapa
    end
    return { layout = layout, variant = variant }
end
local kb = teclado()

hl.config({
    general = {
        allow_tearing = true,
        gaps_in  = 4,
        gaps_out = 8,
        border_size = 1,
        resize_on_border = true,
        extend_border_grab_area = 15,
        col = {
            active_border   = activeBorder,
            inactive_border = "rgba(323232aa)",
        },
        layout = "dwindle",
    },

    decoration = {
        rounding = 10,
        active_opacity   = 1.0,
        inactive_opacity = 1.0,
        blur = {
            enabled = true,
            size = 7,
            passes = 2,
            vibrancy = 0.35,
            vibrancy_darkness = 0.25,
            contrast = 1.04,
            brightness = 0.94,
            ignore_opacity = true,
            new_optimizations = true,
        },
        shadow = {
            enabled = true,
            range = 18,
            render_power = 3,
            color = 0x88000000,
        },
    },

    render = {
        direct_scanout = 2,
        new_render_scheduling = true,
    },

    cursor = {
        no_hardware_cursors = has_nvidia and 1 or 2,
    },

    animations = { enabled = true },

    dwindle = { preserve_split = true },

    debug = { vfr = true },   -- Hyprland 0.57 movió misc.vfr a debug.vfr

    misc = {
        disable_hyprland_logo        = true,
        disable_splash_rendering     = true,
        force_default_wallpaper      = 0,
        animate_manual_resizes       = true,
        animate_mouse_windowdragging = true,
        vrr = 2,   -- refresco variable solo a pantalla completa (si el monitor lo tiene)
    },

    input = {
        kb_layout = kb.layout,
        kb_variant = kb.variant,
        follow_mouse = 1,
        touchpad = {
            natural_scroll       = false,
            tap_to_click         = true,
            disable_while_typing = true,
        },
    },
})

-- Panel y pantalla táctil: tres dedos para cambiar de escritorio. Sin táctil no hace nada.
hl.config({ gestures = { workspace_swipe_touch = true } })
hl.gesture({ fingers = 3, direction = "horizontal", action = "workspace" })

-- Animaciones: un solo motor (el compositor, a los Hz del monitor). Curva que
-- arranca de golpe y frena suave; la velocidad va en décimas de segundo.
hl.curve("fluid", { type = "bezier", points = { { 0.16, 1.0 }, { 0.3, 1.0 } } })
hl.curve("snap",  { type = "bezier", points = { { 0.05, 0.9 }, { 0.10, 1.0 } } })
hl.animation({ leaf = "windows",     enabled = true, speed = 2.2, bezier = "fluid", style = "popin 92%" })
hl.animation({ leaf = "windowsIn",   enabled = true, speed = 2.2, bezier = "fluid", style = "popin 92%" })
hl.animation({ leaf = "windowsOut",  enabled = true, speed = 1.4, bezier = "fluid", style = "popin 94%" })
hl.animation({ leaf = "windowsMove", enabled = true, speed = 2.0, bezier = "snap" })
hl.animation({ leaf = "fade",        enabled = true, speed = 1.5, bezier = "fluid" })
hl.animation({ leaf = "workspaces",  enabled = true, speed = 2.2, bezier = "fluid", style = "slide" })
hl.animation({ leaf = "border",      enabled = true, speed = 2.0, bezier = "fluid" })
hl.animation({ leaf = "layersIn",    enabled = true, speed = 1.8, bezier = "fluid", style = "popin 96%" })
hl.animation({ leaf = "layersOut",   enabled = true, speed = 1.0, bezier = "fluid", style = "fade" })

-- El chat de la comunidad flota y centrado.
hl.window_rule({ name = "chat-macdots", match = { title = "^MacDots Chat$" }, float = true, size = { "min(1040, monitor_w-40)", "min(680, monitor_h-88)" }, center = true, opacity = "1.0 override 1.0 override" })

-- Juegos a pantalla completa sin esperar al refresco: menos retraso.
hl.window_rule({ name = "juegos-sin-espera", match = { class = "^(steam_app_.*|gamescope)$" }, immediate = true })

-- Reglas y atajos propios de cada equipo, fuera del repositorio.
local personal = (os.getenv("HOME") or "") .. "/.config/hypr/personal.lua"
local pf = io.open(personal, "r")
if pf then pf:close(); dofile(personal) end

-- Liquid Glass: blur real por namespace (xray en barra, blur real en popovers/fondos/rofi)
hl.layer_rule({ name = "blur-typetest-lock",        match = { namespace = "typetest-lock" },               blur = false })
hl.layer_rule({ name = "blur-tt-bar",               match = { namespace = "^typetest-bar$" },              blur = true, ignore_alpha = 0.2, xray = true })
hl.layer_rule({ name = "blur-tt-pop-calendar",      match = { namespace = "^typetest-popover-calendar$" }, blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-tt-pop-system",        match = { namespace = "^typetest-popover-system$" },   blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-tt-pop-audio",         match = { namespace = "^typetest-popover-audio$" },    blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-tt-pop-media",         match = { namespace = "^typetest-popover-media$" },    blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-tt-pop-workspaces",    match = { namespace = "^typetest-popover-workspaces$" }, blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-tt-fondos",            match = { namespace = "^typetest-fondos$" },           blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-tt-settings",          match = { namespace = "^typetest-settings$" },         blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-tt-taskmanager",       match = { namespace = "^typetest-taskmanager$" },      blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-tt-welcome",           match = { namespace = "^typetest-welcome$" },          blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-tt-updater",           match = { namespace = "^typetest-updater$" },          blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-tt-pop-menu",          match = { namespace = "^typetest-popover-menu$" },     blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-tt-osd",               match = { namespace = "^typetest-osd$" },              blur = true, ignore_alpha = 0.2, xray = false })
hl.layer_rule({ name = "blur-waybar",               match = { namespace = "waybar" },                      blur = false })
hl.layer_rule({ name = "blur-rofi",                 match = { namespace = "^rofi$" },                      blur = true, ignore_alpha = 0.2, dim_around = true })
-------------------
---- ATAJOS ----
-------------------
local function bind(keys, dispatcher, opts) return hl.bind(keys, dispatcher, opts) end
local function run(cmd) return hl.dsp.exec_cmd(cmd) end

-- Aplicaciones
bind(mod .. " + Return",   run("kitty"))
bind("CTRL + ALT + T",     run("kitty"))
bind(mod .. " + E",        run("nautilus"))
bind(mod .. " + D",        run("rofi -show drun"))
bind("ALT + SPACE",        run("rofi -show drun"))
bind(mod .. " + Tab",      run("rofi -show window"))
bind(mod .. " + R",        run("rofi -show run"))

-- Menús y utilidades
-- Lock de la shell TypeTest (ext-session-lock). hyprlock solo como fallback
-- automático si TypeTest no consigue adquirir el bloqueo (watchdog en LockScreen.tsx).
bind(mod .. " + L",            run("ags request -i typetest lock"))
bind(mod .. " + SHIFT + V",    run("rofi-clipboard"))
bind(mod .. " + period",       run("rofi -modi emoji -show emoji"))
bind(mod .. " + W",            run("ags request -i typetest open-wifi"))
bind(mod .. " + B",            run("ags request -i typetest open-bluetooth"))
bind(mod .. " + A",            run("ags request -i typetest open-audio"))
bind(mod .. " + N",            run("ags request -i typetest notifications"))
bind(mod .. " + M",            run("ags request -i typetest chat"))
bind(mod .. " + Escape",       run("ags request -i typetest open-power"))
bind("CTRL + SHIFT + Escape",  run("ags request -i typetest toggle-taskmanager"))

-- Ventanas
bind(mod .. " + Q", hl.dsp.window.close())
bind(mod .. " + F", hl.dsp.window.fullscreen())
bind(mod .. " + V", hl.dsp.window.float({ action = "toggle" }))
bind(mod .. " + P", hl.dsp.window.pseudo())
bind(mod .. " + J", hl.dsp.layout("togglesplit"))

-- Foco y movimiento de ventanas
for key, dir in pairs({ left = "left", right = "right", up = "up", down = "down" }) do
    bind(mod .. " + " .. key,             hl.dsp.focus({ direction = dir }))
    bind(mod .. " + SHIFT + " .. key,     hl.dsp.window.move({ direction = dir }))
end

-- Workspaces 1-10 (la tecla 0 es el 10)
for i = 1, 10 do
    local key = i % 10
    bind(mod .. " + " .. key,         hl.dsp.focus({ workspace = i }))
    bind(mod .. " + SHIFT + " .. key, hl.dsp.window.move({ workspace = i }))
end

-- Cambiar de workspace con Super + rueda del ratón (r = relativo, incluye los vacíos)
bind(mod .. " + mouse_down", hl.dsp.focus({ workspace = "r+1" }))
bind(mod .. " + mouse_up",   hl.dsp.focus({ workspace = "r-1" }))

-- Capturas: guardan en ~/Pictures/Screenshots y copian la imagen al portapapeles (navegadores pegan imagen; kitty pega la ruta)
bind("CTRL + ALT + S",  run("screenshot region"))
bind("CTRL + ALT + K",  run("screenshot full"), { locked = true })
bind("CTRL + ALT + P",  run("screenshot path"))
bind("CTRL + ALT + W",  run("ags request -i typetest toggle-fondos"))
bind(mod .. " + SHIFT + W", run("ags request -i typetest toggle-fondos aleatorio"))
bind(mod .. " + S",           run("screenshot region"))
bind(mod .. " + SHIFT + S",   run("screenshot full"), { locked = true })
bind(mod .. " + SHIFT + R",   run("mac grabar"))   -- empezar / terminar grabación
bind(mod .. " + SHIFT + C",   run("mac color"))    -- cuentagotas
bind(mod .. " + SHIFT + A",   run("mac anotar"))   -- captura con anotaciones

-- Volumen progresivo de 5 en 5 (curva perceptual -36 dB..0 dB, tope 100% limpio)
bind("CTRL + ALT + up",   run("mac vol up"),    { locked = true, repeating = true })
bind("CTRL + ALT + down", run("mac vol down"),  { locked = true, repeating = true })

-- Sesión
bind(mod .. " + SHIFT + E", hl.dsp.exit())

-- Ajustes (Super + ,) y Bienvenida / Ayuda (Super + H)
bind(mod .. " + comma",       run("ags request -i typetest toggle-settings"))
bind(mod .. " + H",           run("ags request -i typetest toggle-help"))

-- Multimedia y portátil (volumen perceptual vía `mac vol`, brillo y controles MPRIS)
bind("XF86AudioRaiseVolume",  run("mac vol up"),    { locked = true, repeating = true })
bind("XF86AudioLowerVolume",  run("mac vol down"),  { locked = true, repeating = true })
bind("XF86AudioMute",         run("mac vol mute"),  { locked = true })
bind("XF86AudioMicMute",      run("ags request -i typetest osd-mic"),                  { locked = true })
bind("XF86AudioPlay",         run("playerctl play-pause"),                             { locked = true })
bind("XF86AudioNext",         run("playerctl next"),                                   { locked = true })
bind("XF86AudioPrev",         run("playerctl previous"),                               { locked = true })
bind("XF86MonBrightnessUp",   run("brightnessctl set 5%+ && ags request -i typetest osd-brightness"), { locked = true, repeating = true })
bind("XF86MonBrightnessDown", run("brightnessctl set 5%- && ags request -i typetest osd-brightness"), { locked = true, repeating = true })
bind("XF86KbdBrightnessUp",   run("brightnessctl -d '*::kbd_backlight' set 10%+"),     { locked = true, repeating = true })
bind("XF86KbdBrightnessDown", run("brightnessctl -d '*::kbd_backlight' set 10%-"),     { locked = true, repeating = true })

-- Ratón: mover y redimensionar con Super + botón
bind(mod .. " + mouse:272", hl.dsp.window.drag(),   { mouse = true })
bind(mod .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })
