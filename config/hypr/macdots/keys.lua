local mod = "SUPER"
local bind = hl.bind
local function run(cmd) return hl.dsp.exec_cmd(cmd) end
-- Directo a la interfaz, sin lanzar ningún programa; si no está en marcha, la orden de reserva.
local function shell(name, otherwise)
    return function()
        for _, layer in ipairs(hl.get_layers()) do
            if layer.namespace == "macdots-bar" then
                hl.dispatch(hl.dsp.global("macdots:" .. name))
                return
            end
        end
        if otherwise then hl.exec_cmd(otherwise) end
    end
end

-- Aplicaciones
-- Una sola instancia: las ventanas siguientes abren al instante.
bind(mod .. " + Return",   run("kitty --single-instance"))
bind("CTRL + ALT + T",     run("kitty --single-instance"))
bind(mod .. " + E",        run("nautilus"))
-- Inicio de MacDots; si la interfaz no responde, rofi.
bind(mod .. " + SPACE",    shell("home", "rofi -show drun"))
bind(mod .. " + D",        shell("home", "rofi -show drun"))
bind("ALT + SPACE",        shell("home", "rofi -show drun"))
-- Super sola, al soltarla: el cubo de los escritorios.
bind(mod .. " + SUPER_L",  shell("cube"), { release = true })
bind(mod .. " + Tab",      shell("windows", "rofi -show window"))
bind(mod .. " + R",        run("rofi -show run"))

-- Menús y utilidades
-- Bloqueo de MacDots; si falla, `mac` abre hyprlock.
bind(mod .. " + L",            run("mac shell lock"))
bind(mod .. " + SHIFT + V",    shell("clipboard", "rofi-clipboard"))
bind(mod .. " + period",       run("rofi -modi emoji -show emoji -emoji-format '{emoji}  {name}'"))
bind(mod .. " + W",            run("mac app settings network"))
bind(mod .. " + B",            run("mac app settings network"))
bind(mod .. " + A",            run("mac app settings sound"))
bind(mod .. " + N",            shell("notifications"))
bind(mod .. " + M",            run("mac app chat"))
bind(mod .. " + Escape",       run("mac app settings session"))
bind("CTRL + SHIFT + Escape",  run("mac app tasks"))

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
bind("CTRL + ALT + W",  run("mac app wallpapers"))
bind(mod .. " + SHIFT + W", run("mac shell call wallpapers random"))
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

-- Ajustes (Super + ,) y Ayuda (Super + H)
bind(mod .. " + comma",       run("mac app settings"))
bind(mod .. " + H",           run("mac app help"))

-- Multimedia y portátil (volumen perceptual vía `mac vol`, brillo y controles MPRIS)
bind("XF86AudioRaiseVolume",  run("mac vol up"),    { locked = true, repeating = true })
bind("XF86AudioLowerVolume",  run("mac vol down"),  { locked = true, repeating = true })
bind("XF86AudioMute",         run("mac vol mute"),  { locked = true })
bind("XF86AudioMicMute",      run("mac shell call sound mic"),                  { locked = true })
bind("XF86AudioPlay",         run("playerctl play-pause"),                             { locked = true })
bind("XF86AudioNext",         run("playerctl next"),                                   { locked = true })
bind("XF86AudioPrev",         run("playerctl previous"),                               { locked = true })
bind("XF86MonBrightnessUp",   run("brightnessctl set 5%+ && mac shell call brightness refresh"), { locked = true, repeating = true })
bind("XF86MonBrightnessDown", run("brightnessctl set 5%- && mac shell call brightness refresh"), { locked = true, repeating = true })
bind("XF86KbdBrightnessUp",   run("brightnessctl -d '*::kbd_backlight' set 10%+"),     { locked = true, repeating = true })
bind("XF86KbdBrightnessDown", run("brightnessctl -d '*::kbd_backlight' set 10%-"),     { locked = true, repeating = true })

-- Ratón: mover y redimensionar con Super + botón
bind(mod .. " + mouse:272", hl.dsp.window.drag(),   { mouse = true })
bind(mod .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })
